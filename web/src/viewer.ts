import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js';
import { opaqueCssColor } from './color';
import type { Scene } from './types';

export interface Viewer {
  setScene(scene: Scene): void;
  setWireframe(enabled: boolean): void;
  setGrid(enabled: boolean): void;
  /** Turntable rotation; user orbiting stops it and dispatches `simforge-viewer-spin`. */
  setSpin(enabled: boolean): void;
  fit(): void;
  dispose(): void;
}

const ERROR_EVENT = 'simforge-viewer-error';
const RESTORED_EVENT = 'simforge-viewer-restored';
const SPIN_EVENT = 'simforge-viewer-spin';

/** Image-based light, a key light whose shadows follow the content, a fill light and a shadow-only ground. */
class StageLighting {
  private readonly environment: THREE.Texture;
  private readonly key = new THREE.DirectionalLight(0xfff3e2, 1.9);
  private readonly catcher = new THREE.Mesh(new THREE.PlaneGeometry(1, 1), new THREE.ShadowMaterial({ opacity: 0.28, depthWrite: false }));
  // Key light direction relative to the content.
  private readonly keyDirection = new THREE.Vector3(-0.45, -0.6, 0.9).normalize();

  constructor(renderer: THREE.WebGLRenderer, scene: THREE.Scene) {
    // A procedural room gives metals and glossy paint something to reflect, without any download.
    const pmrem = new THREE.PMREMGenerator(renderer);
    this.environment = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
    pmrem.dispose();
    scene.environment = this.environment;
    scene.environmentIntensity = 0.35;

    const ambient = new THREE.HemisphereLight(0xf5f8ff, 0x6b604f, 0.4);
    ambient.position.set(0, 0, 1);
    const fill = new THREE.DirectionalLight(0xbad8ff, 0.45);
    fill.position.set(5, 4, 3);
    this.key.castShadow = true;
    this.key.shadow.mapSize.set(2048, 2048);
    this.key.shadow.bias = -0.0004;
    // Floating assets still read as resting somewhere.
    this.catcher.receiveShadow = true;
    this.catcher.visible = false;
    scene.add(ambient, fill, this.key, this.key.target, this.catcher);
  }

  /** Aims the key light and sizes its shadow frustum and the shadow ground to the content bounds. */
  fit(bounds: THREE.Box3): void {
    this.catcher.visible = !bounds.isEmpty();
    if (bounds.isEmpty()) return;
    const center = bounds.getCenter(new THREE.Vector3());
    const radius = Math.max(bounds.getSize(new THREE.Vector3()).length() * 0.5, 0.01);
    this.key.target.position.copy(center);
    this.key.position.copy(center).addScaledVector(this.keyDirection, radius * 4);
    const camera = this.key.shadow.camera;
    camera.left = -radius * 1.3;
    camera.right = radius * 1.3;
    camera.top = radius * 1.3;
    camera.bottom = -radius * 1.3;
    camera.near = radius * 0.5;
    camera.far = radius * 8;
    camera.updateProjectionMatrix();
    this.key.shadow.normalBias = radius * 0.004;
    this.catcher.scale.set(radius * 6, radius * 6, 1);
    this.catcher.position.set(center.x, center.y, bounds.min.z - radius * 0.004);
  }

  dispose(): void {
    this.catcher.geometry.dispose();
    this.catcher.material.dispose();
    this.key.shadow.map?.dispose();
    this.environment.dispose();
  }
}

/** Render native SimForge scene data without changing its Z-up coordinate basis. */
export function createViewer(canvas: HTMLCanvasElement): Viewer {
  let context: WebGL2RenderingContext | null;
  try {
    context = canvas.getContext('webgl2', { antialias: true, alpha: true });
  } catch (error) {
    const reason = error instanceof Error ? `: ${error.message}` : '';
    throw new Error(`3D preview requires WebGL 2, which could not be started${reason}`);
  }
  if (!context) {
    throw new Error('3D preview requires WebGL 2. Enable WebGL or use a supported browser, then retry.');
  }

  let renderer: THREE.WebGLRenderer;
  try {
    renderer = new THREE.WebGLRenderer({
      canvas,
      context: context as unknown as WebGLRenderingContext,
      antialias: true,
      alpha: true,
    });
  } catch (error) {
    const reason = error instanceof Error ? `: ${error.message}` : '';
    throw new Error(`3D preview is unavailable because WebGL could not be started${reason}`);
  }

  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(38, 1, 0.01, 1000);
  camera.up.set(0, 0, 1);

  renderer.outputColorSpace = THREE.SRGBColorSpace;
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 0.95;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = THREE.PCFShadowMap;
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));

  const controls = new OrbitControls(camera, canvas);
  controls.enableDamping = false;
  controls.screenSpacePanning = true;
  const previousTouchAction = canvas.style.touchAction;
  canvas.style.touchAction = 'pan-y';
  controls.addEventListener('change', render);
  controls.addEventListener('start', onInteractionStart);

  const lighting = new StageLighting(renderer, scene);

  const content = new THREE.Group();
  scene.add(content);

  let grid: THREE.GridHelper | null = null;
  let spinning = false;
  let gridEnabled = true;
  let wireframe = false;
  let disposed = false;
  let contextLost = false;
  let bounds = new THREE.Box3();

  function notifyError(message: string): void {
    canvas.dispatchEvent(new CustomEvent(ERROR_EVENT, { detail: { message } }));
  }

  function notifyRestored(): void {
    canvas.dispatchEvent(new CustomEvent(RESTORED_EVENT));
  }

  function render(): void {
    if (disposed || contextLost) return;
    try {
      renderer.render(scene, camera);
    } catch (error) {
      const reason = error instanceof Error ? error.message : 'unknown rendering error';
      notifyError(`3D preview stopped: ${reason}`);
    }
  }

  function cssColor(variables: string[], fallback: string): THREE.Color {
    const style = getComputedStyle(canvas);
    const value = variables.map((name) => style.getPropertyValue(name).trim()).find(Boolean) || fallback;
    return new THREE.Color(opaqueCssColor(value));
  }

  function themeColors(): { grid: THREE.Color; gridMajor: THREE.Color } {
    const style = getComputedStyle(canvas);
    const bg =
      style.getPropertyValue('--demo-canvas').trim() ||
      style.getPropertyValue('--demo-bg').trim() ||
      style.getPropertyValue('--lab-canvas').trim() ||
      style.backgroundColor;
    const background = new THREE.Color(opaqueCssColor(bg || '#111827'));
    const isLight = background.getHSL({ h: 0, s: 0, l: 0 }).l > 0.52;
    return {
      grid: cssColor(
        ['--demo-canvas-grid', '--demo-grid', '--lab-canvas-grid'],
        isLight ? '#738096' : '#8190a8',
      ),
      gridMajor: cssColor(['--demo-accent', '--lab-accent'], isLight ? '#53647d' : '#afc3e8'),
    };
  }

  function removeGrid(): void {
    if (!grid) return;
    scene.remove(grid);
    grid.geometry.dispose();
    const materials = Array.isArray(grid.material) ? grid.material : [grid.material];
    for (const material of materials) material.dispose();
    grid = null;
  }

  function rebuildGrid(): void {
    removeGrid();
    if (!gridEnabled || bounds.isEmpty()) return;

    const size = bounds.getSize(new THREE.Vector3());
    const center = bounds.getCenter(new THREE.Vector3());
    const scale = Math.max(size.length(), 0.02);
    const gridSize = Math.max(scale * 3.2, 0.2);
    const colors = themeColors();
    grid = new THREE.GridHelper(gridSize, 24, colors.gridMajor, colors.grid);
    grid.rotation.x = Math.PI / 2;
    grid.position.set(center.x, center.y, bounds.min.z - Math.max(scale * 0.012, 0.002));
    const materials = Array.isArray(grid.material) ? grid.material : [grid.material];
    for (const material of materials) {
      material.transparent = true;
      material.opacity = 0.18;
      material.depthWrite = false;
    }
    scene.add(grid);
  }

  function disposeContent(): void {
    for (const child of [...content.children]) {
      content.remove(child);
      child.traverse((node) => {
        if (!(node instanceof THREE.Mesh)) return;
        node.geometry.dispose();
        const materials = Array.isArray(node.material) ? node.material : [node.material];
        for (const material of materials) material.dispose();
      });
    }
  }

  function fit(): void {
    if (disposed || bounds.isEmpty()) return;
    const center = bounds.getCenter(new THREE.Vector3());
    const size = bounds.getSize(new THREE.Vector3());
    const radius = Math.max(size.length() * 0.5, 0.01);
    const halfFov = THREE.MathUtils.degToRad(camera.fov * 0.5);
    const halfHorizontalFov = Math.atan(Math.tan(halfFov) * camera.aspect);
    const fitFov = Math.min(halfFov, halfHorizontalFov);
    const distance = radius / Math.sin(fitFov);
    const direction = new THREE.Vector3(1, -1.15, 0.92).normalize();

    controls.target.copy(center);
    camera.position.copy(center).addScaledVector(direction, distance);
    camera.near = Math.max(radius / 5000, 0.0001);
    camera.far = Math.max(distance + radius * 8, camera.near * 1000);
    camera.updateProjectionMatrix();
    controls.update();
    render();
  }

  function setScene(data: Scene): void {
    if (disposed) return;
    disposeContent();
    removeGrid();
    bounds = new THREE.Box3();

    for (const object of data.objects) {
      const positions = object.mesh.positions;
      const triangles = object.mesh.triangles;
      if (positions.length === 0 || triangles.length === 0) continue;

      const geometry = new THREE.BufferGeometry();
      const positionValues = new Float32Array(positions.length * 3);
      for (let i = 0; i < positions.length; i += 1) {
        positionValues.set(positions[i], i * 3);
      }
      geometry.setAttribute('position', new THREE.BufferAttribute(positionValues, 3));

      const indexValues = new Uint32Array(triangles.length * 3);
      for (let i = 0; i < triangles.length; i += 1) {
        indexValues.set(triangles[i], i * 3);
      }
      geometry.setIndex(new THREE.BufferAttribute(indexValues, 1));

      if (object.mesh.normals.length === positions.length) {
        const normalValues = new Float32Array(positions.length * 3);
        for (let i = 0; i < object.mesh.normals.length; i += 1) {
          normalValues.set(object.mesh.normals[i], i * 3);
        }
        geometry.setAttribute('normal', new THREE.BufferAttribute(normalValues, 3));
      } else {
        geometry.computeVertexNormals();
      }

      if (object.mesh.uvs.length === positions.length) {
        const uvValues = new Float32Array(positions.length * 2);
        for (let i = 0; i < object.mesh.uvs.length; i += 1) {
          uvValues.set(object.mesh.uvs[i], i * 2);
        }
        geometry.setAttribute('uv', new THREE.BufferAttribute(uvValues, 2));
      }

      geometry.computeBoundingBox();
      geometry.computeBoundingSphere();
      if (geometry.boundingBox) bounds.union(geometry.boundingBox);

      const rgba = object.material?.base_color ?? [0.68, 0.73, 0.82, 1];
      const color = new THREE.Color().setRGB(rgba[0], rgba[1], rgba[2], THREE.LinearSRGBColorSpace);
      const material = new THREE.MeshStandardMaterial({
        color,
        opacity: rgba[3],
        transparent: rgba[3] < 0.999,
        roughness: object.material?.roughness ?? 0.72,
        metalness: object.material?.metallic ?? 0.05,
        wireframe,
        side: THREE.DoubleSide,
      });
      const mesh = new THREE.Mesh(geometry, material);
      mesh.name = object.name;
      mesh.castShadow = true;
      mesh.receiveShadow = true;
      content.add(mesh);
    }

    lighting.fit(bounds);
    rebuildGrid();
    fit();
  }

  function animate(): void {
    controls.update();
  }

  function setSpin(enabled: boolean): void {
    if (disposed || spinning === enabled) return;
    spinning = enabled;
    controls.autoRotate = enabled;
    controls.autoRotateSpeed = 1.2;
    renderer.setAnimationLoop(enabled ? animate : null);
  }

  function onInteractionStart(): void {
    if (!spinning) return;
    setSpin(false);
    canvas.dispatchEvent(new CustomEvent(SPIN_EVENT, { detail: { spinning: false } }));
  }

  function resize(): void {
    if (disposed) return;
    const width = Math.max(canvas.clientWidth, 1);
    const height = Math.max(canvas.clientHeight, 1);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
    renderer.setSize(width, height, false);
    camera.aspect = width / height;
    camera.updateProjectionMatrix();
    render();
  }

  function refreshTheme(): void {
    if (disposed) return;
    rebuildGrid();
    render();
  }

  function onContextLost(event: Event): void {
    event.preventDefault();
    contextLost = true;
    notifyError(
      '3D preview lost its WebGL context. Trying to restore it; select Retry preview if it stays unavailable.',
    );
  }

  function onContextRestored(): void {
    contextLost = false;
    render();
    notifyRestored();
  }

  function onKeyDown(event: KeyboardEvent): void {
    if (event.target !== canvas || event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey) {
      return;
    }

    const orbitStep = event.shiftKey ? Math.PI / 18 : Math.PI / 36;
    switch (event.key) {
      case 'ArrowLeft':
        controls.rotateLeft(orbitStep);
        break;
      case 'ArrowRight':
        controls.rotateLeft(-orbitStep);
        break;
      case 'ArrowUp':
        controls.rotateUp(orbitStep);
        break;
      case 'ArrowDown':
        controls.rotateUp(-orbitStep);
        break;
      case '+':
      case '=':
        controls.dollyIn(0.82);
        break;
      case '-':
      case '_':
        controls.dollyOut(0.82);
        break;
      case 'Home':
        event.preventDefault();
        fit();
        return;
      default:
        return;
    }

    event.preventDefault();
  }

  const resizeObserver = new ResizeObserver(resize);
  resizeObserver.observe(canvas);
  canvas.addEventListener('webglcontextlost', onContextLost);
  canvas.addEventListener('webglcontextrestored', onContextRestored);
  canvas.addEventListener('keydown', onKeyDown);
  window.addEventListener('resize', resize);
  window.addEventListener('demo-theme', refreshTheme);
  document.addEventListener('demo-theme', refreshTheme);
  resize();

  return {
    setScene,
    setWireframe(enabled: boolean): void {
      wireframe = enabled;
      for (const child of content.children) {
        if (!(child instanceof THREE.Mesh)) continue;
        const materials = Array.isArray(child.material) ? child.material : [child.material];
        for (const material of materials) {
          if (material instanceof THREE.MeshStandardMaterial) material.wireframe = enabled;
        }
      }
      render();
    },
    setGrid(enabled: boolean): void {
      if (gridEnabled === enabled) return;
      gridEnabled = enabled;
      rebuildGrid();
      render();
    },
    setSpin,
    fit,
    dispose(): void {
      if (disposed) return;
      setSpin(false);
      disposed = true;
      resizeObserver.disconnect();
      controls.removeEventListener('change', render);
      controls.removeEventListener('start', onInteractionStart);
      controls.dispose();
      canvas.style.touchAction = previousTouchAction;
      canvas.removeEventListener('webglcontextlost', onContextLost);
      canvas.removeEventListener('webglcontextrestored', onContextRestored);
      canvas.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('resize', resize);
      window.removeEventListener('demo-theme', refreshTheme);
      document.removeEventListener('demo-theme', refreshTheme);
      removeGrid();
      disposeContent();
      lighting.dispose();
      renderer.dispose();
    },
  };
}
