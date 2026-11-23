import { CONTROL_LIMITS, type PresetId, type Settings } from './types.ts';

export const DEFAULT_SETTINGS: Settings = {
  preset: 'rock',
  seed: '0',
  detail: 3,
  amplitude: 0.18,
  frequency: 2.4,
  scale: 1,
  color: '#8b8274',
  roughness: 0.82,
};

const PRESET_IDS = new Set<PresetId>(['rock', 'asteroid', 'boulders', 'rover', 'terrain', 'assembly', 'primitives']);
const UINT64_MAX = BigInt(CONTROL_LIMITS.seed.max);

function boundedNumber(value: number, name: string, min: number, max: number): void {
  if (!Number.isFinite(value) || value < min || value > max) {
    throw new RangeError(`${name} must be finite and between ${min} and ${max}`);
  }
}

export function validateSettings(settings: Settings): Settings {
  if (!settings || !PRESET_IDS.has(settings.preset)) {
    throw new TypeError(`preset must be one of ${[...PRESET_IDS].join(', ')}`);
  }
  if (settings.seed.length > 20 || !/^(0|[1-9][0-9]*)$/.test(settings.seed)) {
    throw new TypeError('Use 1 to 20 digits for the seed, with no leading zeros.');
  }
  if (BigInt(settings.seed) > UINT64_MAX) {
    throw new RangeError(`seed must be between ${CONTROL_LIMITS.seed.min} and ${CONTROL_LIMITS.seed.max}`);
  }
  boundedNumber(settings.detail, 'detail', CONTROL_LIMITS.detail.min, CONTROL_LIMITS.detail.max);
  if (!Number.isInteger(settings.detail)) throw new TypeError('detail must be an integer');
  boundedNumber(settings.amplitude, 'amplitude', CONTROL_LIMITS.amplitude.min, CONTROL_LIMITS.amplitude.max);
  boundedNumber(settings.frequency, 'frequency', CONTROL_LIMITS.frequency.min, CONTROL_LIMITS.frequency.max);
  boundedNumber(settings.scale, 'scale', CONTROL_LIMITS.scale.min, CONTROL_LIMITS.scale.max);
  boundedNumber(settings.roughness, 'roughness', CONTROL_LIMITS.roughness.min, CONTROL_LIMITS.roughness.max);
  if (!/^#[0-9a-fA-F]{6}$/.test(settings.color)) {
    throw new TypeError('color must use #RRGGBB format');
  }
  return { ...settings };
}

function readSearch(search: string | URLSearchParams): URLSearchParams {
  if (search instanceof URLSearchParams) return new URLSearchParams(search);
  return new URLSearchParams(search.startsWith('?') ? search.slice(1) : search);
}

function readNumber(params: URLSearchParams, key: string, fallback: number, min: number, max: number): number {
  const raw = params.get(key);
  if (raw === null || raw.trim() === '') return fallback;
  const value = Number(raw);
  return Number.isFinite(value) && value >= min && value <= max ? value : fallback;
}

function readPreset(params: URLSearchParams): PresetId {
  const value = params.get('preset');
  return value && PRESET_IDS.has(value as PresetId) ? (value as PresetId) : DEFAULT_SETTINGS.preset;
}

function readSeed(params: URLSearchParams): string {
  const raw = params.get('seed');
  const valid = raw && raw.length <= 20 && /^(0|[1-9][0-9]*)$/.test(raw) && BigInt(raw) <= UINT64_MAX;
  return valid ? raw : DEFAULT_SETTINGS.seed;
}

function readDetail(params: URLSearchParams): number {
  const raw = params.get('detail');
  const parsed = raw === null ? DEFAULT_SETTINGS.detail : Number(raw);
  const { min, max } = CONTROL_LIMITS.detail;
  return Number.isInteger(parsed) && parsed >= min && parsed <= max ? parsed : DEFAULT_SETTINGS.detail;
}

function readColor(params: URLSearchParams): string {
  const raw = params.get('color');
  return raw && /^#[0-9a-fA-F]{6}$/.test(raw) ? raw.toLowerCase() : DEFAULT_SETTINGS.color;
}

export function parseSettings(search: string | URLSearchParams): Settings {
  const params = readSearch(search);
  const ranged = (key: 'amplitude' | 'frequency' | 'scale' | 'roughness'): number =>
    readNumber(params, key, DEFAULT_SETTINGS[key], CONTROL_LIMITS[key].min, CONTROL_LIMITS[key].max);
  return validateSettings({
    preset: readPreset(params),
    seed: readSeed(params),
    detail: readDetail(params),
    amplitude: ranged('amplitude'),
    frequency: ranged('frequency'),
    scale: ranged('scale'),
    color: readColor(params),
    roughness: ranged('roughness'),
  });
}

export function settingsQuery(settings: Settings): string {
  const value = validateSettings(settings);
  const params = new URLSearchParams();
  params.set('preset', value.preset);
  params.set('seed', value.seed);
  params.set('detail', String(value.detail));
  params.set('amplitude', String(value.amplitude));
  params.set('frequency', String(value.frequency));
  params.set('scale', String(value.scale));
  params.set('color', value.color.toLowerCase());
  params.set('roughness', String(value.roughness));
  return params.toString();
}
