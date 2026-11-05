import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js';
import { opaqueCssColor } from './color';
import type { MeshObject, Scene } from './types';
import { frameBounds, meshBuffers, surfaceParams, viewKey } from './viewer-model';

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
    this.key.shadow.normalBias = radius * 0.02;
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

function materialsOf(object: THREE.Mesh | THREE.LineSegments): THREE.Material[] {
  return Array.isArray(object.material) ? object.material : [object.material];
}

/** One lit, shadowed mesh for a native scene object, or null when it has nothing to draw. */
function buildMesh(object: MeshObject, wireframe: boolean): THREE.Mesh | null {
  const buffers = meshBuffers(object.mesh);
  if (!buffers) return null;
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute('position', new THREE.BufferAttribute(buffers.positions, 3));
  geometry.setIndex(new THREE.BufferAttribute(buffers.indices, 1));
  if (buffers.normals) geometry.setAttribute('normal', new THREE.BufferAttribute(buffers.normals, 3));
  else geometry.computeVertexNormals();
  if (buffers.uvs) geometry.setAttribute('uv', new THREE.BufferAttribute(buffers.uvs, 2));
  geometry.computeBoundingBox();
  geometry.computeBoundingSphere();

  const surface = surfaceParams(object.material);
  const material = new THREE.MeshStandardMaterial({
    color: new THREE.Color().setRGB(...surface.rgb, THREE.LinearSRGBColorSpace),
    opacity: surface.opacity,
    transparent: surface.transparent,
    roughness: surface.roughness,
    metalness: surface.metalness,
    wireframe,
    side: THREE.DoubleSide,
  });
  const mesh = new THREE.Mesh(geometry, material);
  mesh.name = object.name;
  mesh.castShadow = true;
  mesh.receiveShadow = true;
  return mesh;
}

/** Replaces the group's meshes with the scene's and returns their combined bounds. */
function fillContent(group: THREE.Group, data: Scene, wireframe: boolean): THREE.Box3 {
  clearContent(group);
  const bounds = new THREE.Box3();
  for (const object of data.objects) {
    const mesh = buildMesh(object, wireframe);
    if (!mesh) continue;
    if (mesh.geometry.boundingBox) bounds.union(mesh.geometry.boundingBox);
    group.add(mesh);
  }
  return bounds;
}

function clearContent(group: THREE.Group): void {
  for (const child of [...group.children]) {
    group.remove(child);
    if (!(child instanceof THREE.Mesh)) continue;
    child.geometry.dispose();
    for (const material of materialsOf(child)) material.dispose();
  }
}

/** Points a camera at the bounds and returns its target, or null when there is nothing to frame. */
function aimCamera(camera: THREE.PerspectiveCamera, bounds: THREE.Box3): THREE.Vector3 | null {
  const framing = frameBounds(bounds.min.toArray(), bounds.max.toArray(), camera.fov, camera.aspect);
  if (!framing) return null;
  camera.position.set(...framing.position);
  camera.near = framing.near;
  camera.far = framing.far;
  camera.lookAt(...framing.target);
  camera.updateProjectionMatrix();
  return new THREE.Vector3(...framing.target);
}

/** The faint ground grid under the content, coloured from the page theme. */
class GroundGrid {
  enabled = true;
  private grid: THREE.GridHelper | null = null;
  private readonly scene: THREE.Scene;
  private readonly canvas: HTMLCanvasElement;

  constructor(scene: THREE.Scene, canvas: HTMLCanvasElement) {
    this.scene = scene;
    this.canvas = canvas;
  }

  private cssColor(variables: string[], fallback: string): THREE.Color {
    const style = getComputedStyle(this.canvas);
    const value = variables.map((name) => style.getPropertyValue(name).trim()).find(Boolean) || fallback;
    return new THREE.Color(opaqueCssColor(value));
  }

  private themeColors(): { grid: THREE.Color; gridMajor: THREE.Color } {
    const style = getComputedStyle(this.canvas);
    const bg =
      style.getPropertyValue('--demo-canvas').trim() ||
      style.getPropertyValue('--demo-bg').trim() ||
      style.getPropertyValue('--lab-canvas').trim() ||
      style.backgroundColor;
    const background = new THREE.Color(opaqueCssColor(bg || '#111827'));
    const isLight = background.getHSL({ h: 0, s: 0, l: 0 }).l > 0.52;
    return {
      grid: this.cssColor(['--demo-canvas-grid', '--demo-grid', '--lab-canvas-grid'], isLight ? '#738096' : '#8190a8'),
      gridMajor: this.cssColor(['--demo-accent', '--lab-accent'], isLight ? '#53647d' : '#afc3e8'),
    };
  }

  remove(): void {
    if (!this.grid) return;
    this.scene.remove(this.grid);
    this.grid.geometry.dispose();
    for (const material of materialsOf(this.grid)) material.dispose();
    this.grid = null;
  }

  /** Rebuilds the grid under the bounds with current theme colours; nothing when disabled or empty. */
  rebuild(bounds: THREE.Box3): void {
    this.remove();
    if (!this.enabled || bounds.isEmpty()) return;
    const size = bounds.getSize(new THREE.Vector3());
    const center = bounds.getCenter(new THREE.Vector3());
    const scale = Math.max(size.length(), 0.02);
    const colors = this.themeColors();
    const grid = new THREE.GridHelper(Math.max(scale * 3.2, 0.2), 24, colors.gridMajor, colors.grid);
    grid.rotation.x = Math.PI / 2;
    grid.position.set(center.x, center.y, bounds.min.z - Math.max(scale * 0.012, 0.002));
    for (const material of materialsOf(grid)) {
      material.transparent = true;
      material.opacity = 0.18;
      material.depthWrite = false;
    }
    this.grid = grid;
    this.scene.add(grid);
  }
}

function startRenderer(canvas: HTMLCanvasElement): THREE.WebGLRenderer {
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
    renderer = new THREE.WebGLRenderer({ canvas, context: context as unknown as WebGLRenderingContext, antialias: true, alpha: true });
  } catch (error) {
    const reason = error instanceof Error ? `: ${error.message}` : '';
    throw new Error(`3D preview is unavailable because WebGL could not be started${reason}`);
  }
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 0.95;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = THREE.PCFShadowMap;
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
  return renderer;
}

/** Owns the renderer, camera, controls and content of one preview canvas. */
class Preview implements Viewer {
  private readonly canvas: HTMLCanvasElement;
  private readonly renderer: THREE.WebGLRenderer;
  private readonly scene = new THREE.Scene();
  private readonly camera = new THREE.PerspectiveCamera(38, 1, 0.01, 1000);
  private readonly controls: OrbitControls;
  private readonly lighting: StageLighting;
  private readonly ground: GroundGrid;
  private readonly content = new THREE.Group();
  private readonly resizeObserver: ResizeObserver;
  private readonly previousTouchAction: string;
  private bounds = new THREE.Box3();
  private spinning = false;
  private wireframe = false;
  private disposed = false;
  private contextLost = false;

  // Listeners keep stable identities so dispose can remove them.
  private readonly onRender = (): void => this.render();
  private readonly onResize = (): void => this.resize();
  private readonly onTheme = (): void => this.refreshTheme();
  private readonly onInteractionStart = (): void => this.stopSpinForUser();
  private readonly onContextLost = (event: Event): void => this.loseContext(event);
  private readonly onContextRestored = (): void => this.restoreContext();
  private readonly onKeyDown = (event: KeyboardEvent): void => this.handleKey(event);
  private readonly onFrame = (): void => {
    this.controls.update();
  };

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    this.renderer = startRenderer(canvas);
    this.camera.up.set(0, 0, 1);
    this.controls = new OrbitControls(this.camera, canvas);
    this.controls.enableDamping = false;
    this.controls.screenSpacePanning = true;
    this.previousTouchAction = canvas.style.touchAction;
    canvas.style.touchAction = 'pan-y';
    this.controls.addEventListener('change', this.onRender);
    this.controls.addEventListener('start', this.onInteractionStart);
    this.lighting = new StageLighting(this.renderer, this.scene);
    this.scene.add(this.content);
    this.ground = new GroundGrid(this.scene, canvas);

    this.resizeObserver = new ResizeObserver(this.onResize);
    this.resizeObserver.observe(canvas);
    canvas.addEventListener('webglcontextlost', this.onContextLost);
    canvas.addEventListener('webglcontextrestored', this.onContextRestored);
    canvas.addEventListener('keydown', this.onKeyDown);
    window.addEventListener('resize', this.onResize);
    window.addEventListener('demo-theme', this.onTheme);
    document.addEventListener('demo-theme', this.onTheme);
    this.resize();
  }

  private render(): void {
    if (this.disposed || this.contextLost) return;
    try {
      this.renderer.render(this.scene, this.camera);
    } catch (error) {
      const reason = error instanceof Error ? error.message : 'unknown rendering error';
      this.notifyError(`3D preview stopped: ${reason}`);
    }
  }

  private notifyError(message: string): void {
    this.canvas.dispatchEvent(new CustomEvent(ERROR_EVENT, { detail: { message } }));
  }

  fit(): void {
    if (this.disposed) return;
    const target = aimCamera(this.camera, this.bounds);
    if (!target) return;
    this.controls.target.copy(target);
    this.controls.update();
    this.render();
  }

  setScene(data: Scene): void {
    if (this.disposed) return;
    this.bounds = fillContent(this.content, data, this.wireframe);
    this.lighting.fit(this.bounds);
    this.ground.rebuild(this.bounds);
    this.fit();
  }

  setWireframe(enabled: boolean): void {
    this.wireframe = enabled;
    for (const child of this.content.children) {
      if (!(child instanceof THREE.Mesh)) continue;
      for (const material of materialsOf(child)) {
        if (material instanceof THREE.MeshStandardMaterial) material.wireframe = enabled;
      }
    }
    this.render();
  }

  setGrid(enabled: boolean): void {
    if (this.ground.enabled === enabled) return;
    this.ground.enabled = enabled;
    this.ground.rebuild(this.bounds);
    this.render();
  }

  setSpin(enabled: boolean): void {
    if (this.disposed || this.spinning === enabled) return;
    this.spinning = enabled;
    this.controls.autoRotate = enabled;
    this.controls.autoRotateSpeed = 1.2;
    this.renderer.setAnimationLoop(enabled ? this.onFrame : null);
  }

  private stopSpinForUser(): void {
    if (!this.spinning) return;
    this.setSpin(false);
    this.canvas.dispatchEvent(new CustomEvent(SPIN_EVENT, { detail: { spinning: false } }));
  }

  private resize(): void {
    if (this.disposed) return;
    const width = Math.max(this.canvas.clientWidth, 1);
    const height = Math.max(this.canvas.clientHeight, 1);
    this.renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
    this.renderer.setSize(width, height, false);
    this.camera.aspect = width / height;
    this.camera.updateProjectionMatrix();
    this.render();
  }

  private refreshTheme(): void {
    if (this.disposed) return;
    this.ground.rebuild(this.bounds);
    this.render();
  }

  private loseContext(event: Event): void {
    event.preventDefault();
    this.contextLost = true;
    this.notifyError('3D preview lost its WebGL context. Trying to restore it; select Retry preview if it stays unavailable.');
  }

  private restoreContext(): void {
    this.contextLost = false;
    this.render();
    this.canvas.dispatchEvent(new CustomEvent(RESTORED_EVENT));
  }

  private handleKey(event: KeyboardEvent): void {
    if (event.target !== this.canvas || event.defaultPrevented) return;
    const action = viewKey(event);
    if (!action) return;
    event.preventDefault();
    if (action.kind === 'fit') this.fit();
    else if (action.kind === 'orbit') {
      this.controls.rotateLeft(action.left);
      this.controls.rotateUp(action.up);
    } else if (action.direction === 'in') this.controls.dollyIn(action.factor);
    else this.controls.dollyOut(action.factor);
  }

  dispose(): void {
    if (this.disposed) return;
    this.setSpin(false);
    this.disposed = true;
    this.resizeObserver.disconnect();
    this.controls.removeEventListener('change', this.onRender);
    this.controls.removeEventListener('start', this.onInteractionStart);
    this.controls.dispose();
    this.canvas.style.touchAction = this.previousTouchAction;
    this.canvas.removeEventListener('webglcontextlost', this.onContextLost);
    this.canvas.removeEventListener('webglcontextrestored', this.onContextRestored);
    this.canvas.removeEventListener('keydown', this.onKeyDown);
    window.removeEventListener('resize', this.onResize);
    window.removeEventListener('demo-theme', this.onTheme);
    document.removeEventListener('demo-theme', this.onTheme);
    this.ground.remove();
    clearContent(this.content);
    this.lighting.dispose();
    this.renderer.dispose();
  }
}

/** Render native SimForge scene data without changing its Z-up coordinate basis. */
export function createViewer(canvas: HTMLCanvasElement): Viewer {
  return new Preview(canvas);
}

export interface Thumbnailer {
  /** Draws a scene with the preview's lighting and framing and returns it as a PNG data URL. */
  render(scene: Scene): string;
  dispose(): void;
}

class ThumbnailStage implements Thumbnailer {
  private readonly canvas = document.createElement('canvas');
  private readonly renderer: THREE.WebGLRenderer;
  private readonly scene = new THREE.Scene();
  private readonly camera: THREE.PerspectiveCamera;
  private readonly lighting: StageLighting;
  private readonly content = new THREE.Group();

  constructor(width: number, height: number) {
    this.renderer = startRenderer(this.canvas);
    this.renderer.setSize(width, height, false);
    this.camera = new THREE.PerspectiveCamera(38, width / height, 0.01, 1000);
    this.camera.up.set(0, 0, 1);
    this.lighting = new StageLighting(this.renderer, this.scene);
    this.scene.add(this.content);
  }

  render(data: Scene): string {
    const bounds = fillContent(this.content, data, false);
    this.lighting.fit(bounds);
    aimCamera(this.camera, bounds);
    this.renderer.render(this.scene, this.camera);
    return this.canvas.toDataURL('image/png');
  }

  dispose(): void {
    clearContent(this.content);
    this.lighting.dispose();
    this.renderer.dispose();
  }
}

/** An offscreen renderer for small previews; throws like createViewer when WebGL 2 is unavailable. */
export function createThumbnailer(width: number, height: number): Thumbnailer {
  return new ThumbnailStage(width, height);
}
