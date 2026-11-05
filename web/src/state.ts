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
    throw new TypeError('seed must be a decimal unsigned 64-bit integer');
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

export function parseSettings(search: string | URLSearchParams): Settings {
  const params = readSearch(search);
  const presetValue = params.get('preset');
  const preset = presetValue && PRESET_IDS.has(presetValue as PresetId)
    ? (presetValue as PresetId)
    : DEFAULT_SETTINGS.preset;
  const rawSeed = params.get('seed');
  const seed = rawSeed && rawSeed.length <= 20 && /^(0|[1-9][0-9]*)$/.test(rawSeed) && BigInt(rawSeed) <= UINT64_MAX
    ? rawSeed
    : DEFAULT_SETTINGS.seed;
  const rawDetail = params.get('detail');
  const parsedDetail = rawDetail === null ? DEFAULT_SETTINGS.detail : Number(rawDetail);
  const detail = Number.isInteger(parsedDetail) && parsedDetail >= CONTROL_LIMITS.detail.min && parsedDetail <= CONTROL_LIMITS.detail.max
    ? parsedDetail
    : DEFAULT_SETTINGS.detail;
  const rawColor = params.get('color');
  const color = rawColor && /^#[0-9a-fA-F]{6}$/.test(rawColor) ? rawColor.toLowerCase() : DEFAULT_SETTINGS.color;

  const settings: Settings = {
    preset,
    seed,
    detail,
    amplitude: readNumber(params, 'amplitude', DEFAULT_SETTINGS.amplitude, CONTROL_LIMITS.amplitude.min, CONTROL_LIMITS.amplitude.max),
    frequency: readNumber(params, 'frequency', DEFAULT_SETTINGS.frequency, CONTROL_LIMITS.frequency.min, CONTROL_LIMITS.frequency.max),
    scale: readNumber(params, 'scale', DEFAULT_SETTINGS.scale, CONTROL_LIMITS.scale.min, CONTROL_LIMITS.scale.max),
    color,
    roughness: readNumber(params, 'roughness', DEFAULT_SETTINGS.roughness, CONTROL_LIMITS.roughness.min, CONTROL_LIMITS.roughness.max),
  };
  return validateSettings(settings);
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
