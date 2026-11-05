import type { AssetReport } from './report.generated.ts';

export type PresetId = 'rock' | 'asteroid' | 'boulders' | 'rover' | 'terrain' | 'assembly' | 'primitives';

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

// Report types come from the Rust types that serialize them (`crates/simforge_web`), which generates this module.
export type { AssetReport, Material, Mesh, MeshObject, MeshQuality, ObjectQualityReport, Scene } from './report.generated.ts';

export interface GenerationResult {
  report: AssetReport;
  glb: Uint8Array;
}

/** The surface and noise a preset starts from; seed, detail and scale carry over between presets. */
export type PresetLook = Pick<Settings, 'color' | 'roughness'> & Partial<Pick<Settings, 'amplitude' | 'frequency'>>;

export interface Preset {
  id: PresetId;
  title: string;
  description: string;
  look: PresetLook;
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

// Demo limits come from the Rust adapter (`crates/simforge_web`), which generates this module.
export {
  MAX_GLB_BYTES,
  MAX_GRAPH_DEPTH,
  MAX_GRAPH_EDGES,
  MAX_GRAPH_NODES,
  MAX_OBJECTS,
  MAX_RECIPE_BYTES,
  MAX_TRIANGLES,
  MAX_VERTICES,
} from './limits.generated.ts';
