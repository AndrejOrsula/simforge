export type PresetId = 'rock' | 'terrain' | 'primitives' | 'assembly';

export interface Settings {
  preset: PresetId;
  seed: string;
  detail: number;
  amplitude: number;
  frequency: number;
  scale: number;
  color: string;
  roughness: number;
}

export interface Mesh {
  positions: number[][];
  triangles: number[][];
  normals: number[][];
  uvs: number[][];
}

export interface Material {
  base_color: [number, number, number, number];
  metallic: number;
  roughness: number;
}

export interface SceneObject {
  name: string;
  mesh: Mesh;
  material: Material | null;
}

export interface SceneData {
  objects: SceneObject[];
}

export interface GeometryStats {
  objects: number;
  vertices: number;
  triangles: number;
  bounds: { min: number[]; max: number[] } | null;
}

export interface MeshQuality {
  schema_version: number;
  vertices: number;
  triangles: number;
  unique_edges: number;
  boundary_edges: number;
  nonmanifold_edges: number;
  inconsistent_winding_edges: number;
  connected_components: number;
  isolated_vertices: number;
  degenerate_triangles: number;
  surface_area: number | null;
  signed_volume: number | null;
}

export interface ObjectQuality {
  object_name: string;
  metrics: MeshQuality;
}

export interface GenerationReport {
  schema_version: 1;
  recipe_hash: string;
  seed: string;
  scene: SceneData;
  stats: GeometryStats;
  quality: ObjectQuality[];
}

export interface GenerationResult {
  report: GenerationReport;
  glb: Uint8Array;
}

export interface Preset {
  id: PresetId;
  title: string;
  description: string;
}

export const CONTROL_LIMITS = {
  seed: { min: '0', max: '18446744073709551615' },
  detail: { min: 1, max: 5, step: 1 },
  amplitude: { min: 0, max: 0.45, step: 0.01 },
  frequency: { min: 0.1, max: 8, step: 0.1 },
  scale: { min: 0.25, max: 3, step: 0.05 },
  color: { format: '#RRGGBB' },
  roughness: { min: 0, max: 1, step: 0.01 },
} as const;

export const MAX_RECIPE_BYTES = 256 * 1024;
export const MAX_GRAPH_NODES = 128;
export const MAX_GRAPH_EDGES = 1_024;
export const MAX_GRAPH_DEPTH = 32;
export const MAX_OBJECTS = 16;
export const MAX_VERTICES = 32_000;
export const MAX_TRIANGLES = 64_000;
export const MAX_GLB_BYTES = 16 * 1024 * 1024;
