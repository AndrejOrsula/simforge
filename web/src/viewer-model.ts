/** Renderer-independent decisions of the 3D preview: GPU buffers, surfaces, framing and keys. */
import type { Material, Mesh } from './types';

type Vec3 = [number, number, number];

export interface MeshBuffers {
  positions: Float32Array;
  indices: Uint32Array;
  /** Null when the mesh does not supply one normal per position; the renderer then computes them. */
  normals: Float32Array | null;
  uvs: Float32Array | null;
}

function flatten(rows: readonly (readonly number[])[], width: number): Float32Array {
  const values = new Float32Array(rows.length * width);
  rows.forEach((row, index) => values.set(row, index * width));
  return values;
}

/** Flat buffers for one mesh, or null when it has nothing to draw. */
export function meshBuffers(mesh: Mesh): MeshBuffers | null {
  const count = mesh.positions.length;
  if (count === 0 || mesh.triangles.length === 0) return null;
  const indices = new Uint32Array(mesh.triangles.length * 3);
  mesh.triangles.forEach((triangle, index) => indices.set(triangle, index * 3));
  return {
    positions: flatten(mesh.positions, 3),
    indices,
    normals: mesh.normals.length === count ? flatten(mesh.normals, 3) : null,
    uvs: mesh.uvs.length === count ? flatten(mesh.uvs, 2) : null,
  };
}

export interface SurfaceParams {
  /** Linear RGB, as the native material stores it. */
  rgb: Vec3;
  opacity: number;
  transparent: boolean;
  roughness: number;
  metalness: number;
}

const NEUTRAL: Material = { base_color: [0.68, 0.73, 0.82, 1], metallic: 0.05, roughness: 0.72 };

/** Standard-material parameters for a native material; objects without one get a neutral surface. */
export function surfaceParams(material: Material | null | undefined): SurfaceParams {
  const { base_color: [r, g, b, a], metallic, roughness } = material ?? NEUTRAL;
  return { rgb: [r, g, b], opacity: a, transparent: a < 0.999, roughness, metalness: metallic };
}

export interface Framing {
  target: Vec3;
  position: Vec3;
  near: number;
  far: number;
}

// Front-right, above: the three-quarter view every preset is designed for.
const VIEW_DIRECTION: Vec3 = (() => {
  const raw: Vec3 = [1, -1.15, 0.92];
  const length = Math.hypot(...raw);
  return raw.map((value) => value / length) as Vec3;
})();

/** Camera placement that fits the bounds' sphere inside the narrower field of view, or null for empty bounds. */
export function frameBounds(min: Vec3, max: Vec3, fovDegrees: number, aspect: number): Framing | null {
  if (min.some((value, axis) => value > max[axis])) return null;
  const target = min.map((value, axis) => (value + max[axis]) / 2) as Vec3;
  const radius = Math.max(Math.hypot(...max.map((value, axis) => value - min[axis])) / 2, 0.01);
  const halfFov = (fovDegrees * Math.PI) / 360;
  const fitFov = Math.min(halfFov, Math.atan(Math.tan(halfFov) * aspect));
  const distance = radius / Math.sin(fitFov);
  const near = Math.max(radius / 5000, 0.0001);
  return {
    target,
    position: target.map((value, axis) => value + VIEW_DIRECTION[axis] * distance) as Vec3,
    near,
    far: Math.max(distance + radius * 8, near * 1000),
  };
}

export type ViewKey =
  | { kind: 'orbit'; left: number; up: number }
  | { kind: 'dolly'; direction: 'in' | 'out'; factor: number }
  | { kind: 'fit' };

export interface KeyPress {
  key: string;
  shiftKey: boolean;
  altKey: boolean;
  ctrlKey: boolean;
  metaKey: boolean;
}

const DOLLY_FACTOR = 0.82;

/** The preview action for a key on the focused canvas; Shift orbits in larger steps, other modifiers are left to the browser. */
export function viewKey(press: KeyPress): ViewKey | null {
  if (press.altKey || press.ctrlKey || press.metaKey) return null;
  const step = press.shiftKey ? Math.PI / 18 : Math.PI / 36;
  const actions: Record<string, ViewKey> = {
    ArrowLeft: { kind: 'orbit', left: step, up: 0 },
    ArrowRight: { kind: 'orbit', left: -step, up: 0 },
    ArrowUp: { kind: 'orbit', left: 0, up: step },
    ArrowDown: { kind: 'orbit', left: 0, up: -step },
    '+': { kind: 'dolly', direction: 'in', factor: DOLLY_FACTOR },
    '=': { kind: 'dolly', direction: 'in', factor: DOLLY_FACTOR },
    '-': { kind: 'dolly', direction: 'out', factor: DOLLY_FACTOR },
    _: { kind: 'dolly', direction: 'out', factor: DOLLY_FACTOR },
    Home: { kind: 'fit' },
  };
  return Object.hasOwn(actions, press.key) ? actions[press.key] : null;
}
