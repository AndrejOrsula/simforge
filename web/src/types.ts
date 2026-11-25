import type { AssetReport } from './report.generated.ts';

export const PRESET_IDS = ['rock', 'asteroid', 'boulders', 'rover', 'terrain', 'assembly', 'primitives'] as const;
export type PresetId = (typeof PRESET_IDS)[number];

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

export type { AssetReport, Material, Mesh, MeshObject, MeshQuality, ObjectQualityReport, Scene } from './report.generated.ts';

export interface GenerationResult {
  report: AssetReport;
  glb: Uint8Array<ArrayBuffer>;
}

/** The surface and noise a preset starts from; seed, detail and scale carry over between presets. */
type PresetLook = Pick<Settings, 'color' | 'roughness'> & Partial<Pick<Settings, 'amplitude' | 'frequency'>>;

export interface Preset {
  id: PresetId;
  title: string;
  description: string;
  look: PresetLook;
}

export const CONTROL_LIMITS = {
  seed: { min: '0', max: '18446744073709551615' },
  detail: { min: 1, max: 5 },
  amplitude: { min: 0, max: 0.45 },
  frequency: { min: 0.1, max: 8 },
  scale: { min: 0.25, max: 3 },
  roughness: { min: 0, max: 1 },
} as const;

/** Whether `seed` is a decimal unsigned 64-bit integer without leading zeros. */
export function isUint64Seed(seed: string): boolean {
  return seed.length <= 20 && /^(0|[1-9][0-9]*)$/.test(seed) && BigInt(seed) <= BigInt(CONTROL_LIMITS.seed.max);
}

export {
  MAX_GRAPH_EDGES,
  MAX_GRAPH_NODES,
  MAX_OBJECTS,
  MAX_RECIPE_BYTES,
} from './limits.generated.ts';
