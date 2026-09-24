import { MAX_GRAPH_EDGES, MAX_GRAPH_NODES, MAX_OBJECTS, type Preset, type Settings } from './types.ts';
import { validateSettings } from './state.ts';

export { CONTROL_LIMITS, MAX_RECIPE_BYTES } from './types.ts';

export const PRESETS: readonly Preset[] = [
  { id: 'rock', title: 'Weathered rock', description: 'A seeded, displaced stone with a rounded profile.' },
  { id: 'terrain', title: 'Terrain patch', description: 'A gridded surface shaped by native noise displacement.' },
  { id: 'primitives', title: 'Primitive study', description: 'A cube, cylinder, and cone in one small study.' },
  { id: 'assembly', title: 'Signal tower', description: 'Joined and transformed native primitives.' },
];

type JsonObject = Record<string, unknown>;

/** Counts graph edges as native validation does: every input reference, repeated Join inputs included. */
export function graphEdgeCount(nodes: Record<string, JsonObject>): number {
  let edges = 0;
  for (const node of Object.values(nodes)) {
    if (typeof node.input === 'string') edges += 1;
    if (Array.isArray(node.inputs)) edges += node.inputs.length;
  }
  return edges;
}

function graph(nodes: Record<string, JsonObject>, output: string): JsonObject {
  if (Object.keys(nodes).length > MAX_GRAPH_NODES) throw new RangeError('preset exceeds the graph node limit');
  if (graphEdgeCount(nodes) > MAX_GRAPH_EDGES) throw new RangeError('preset exceeds the graph edge limit');
  return { schema_version: 1, nodes, output };
}

function transform(input: string, translation: [number, number, number], rotation_xyz: [number, number, number], scale: number): JsonObject {
  return { op: 'Transform', input, translation, rotation_xyz, scale: [scale, scale, scale] };
}

function graphObject(name: string, nodes: Record<string, JsonObject>, output: string, scale: number, material = 'surface'): JsonObject {
  return {
    name,
    geometry: { kind: 'graph', graph: graph(nodes, output) },
    transform: { translation: [0, 0, 0], rotation_xyz: [0, 0, 0], scale: [scale, scale, scale] },
    material,
  };
}

function sRGBToLinear(channel: number): number {
  const value = channel / 255;
  return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
}

export function buildRecipe(input: Settings): string {
  const settings = validateSettings(input);
  const detail = settings.detail;
  const segments = 8 + detail * 8;
  const red = Number.parseInt(settings.color.slice(1, 3), 16);
  const green = Number.parseInt(settings.color.slice(3, 5), 16);
  const blue = Number.parseInt(settings.color.slice(5, 7), 16);
  const materials = {
    surface: { base_color: [sRGBToLinear(red), sRGBToLinear(green), sRGBToLinear(blue), 1], metallic: 0, roughness: settings.roughness },
  };
  let objects: JsonObject[] = [];

  switch (settings.preset) {
    case 'rock': {
      const sphere: Record<string, JsonObject> = {
        sphere: { op: 'UvSphere', radius: 1, segments, rings: 4 + detail * 4 },
        rugged: { op: 'NoiseDisplace', input: 'sphere', amplitude: settings.amplitude, frequency: settings.frequency, seed: 0 },
      };
      objects = [graphObject('rock', sphere, 'rugged', settings.scale)];
      break;
    }
    case 'terrain': {
      const terrain: Record<string, JsonObject> = {
        grid: { op: 'Grid', size: [4, 4], subdivisions: [8 + detail * 8, 8 + detail * 8] },
        relief: { op: 'NoiseDisplace', input: 'grid', amplitude: settings.amplitude, frequency: settings.frequency, seed: 0 },
      };
      objects = [graphObject('terrain', terrain, 'relief', settings.scale)];
      break;
    }
    case 'primitives':
      objects = [
        graphObject('cube', { cube: { op: 'Cube', size: [1.3, 1.3, 1.3] } }, 'cube', settings.scale),
        {
          ...graphObject('cylinder', { cylinder: { op: 'Cylinder', radius: 0.65, depth: 1.6, segments } }, 'cylinder', settings.scale),
          transform: { translation: [1.8, 0, 0], rotation_xyz: [0, 0, 0], scale: [settings.scale, settings.scale, settings.scale] },
        },
        {
          ...graphObject('cone', { cone: { op: 'Cone', radius: 0.75, depth: 1.6, segments } }, 'cone', settings.scale),
          transform: { translation: [-1.8, 0, 0], rotation_xyz: [0, 0, 0], scale: [settings.scale, settings.scale, settings.scale] },
        },
      ];
      break;
    case 'assembly': {
      const nodes: Record<string, JsonObject> = {
        base: { op: 'Cube', size: [2, 1.2, 0.5] },
        post: { op: 'Cylinder', radius: 0.28, depth: 1.5, segments },
        cap: { op: 'UvSphere', radius: 0.5, segments, rings: 4 + detail * 4 },
        raised_post: transform('post', [0, 0, 0.85], [0, 0, 0], 1),
        raised_cap: transform('cap', [0, 0, 1.7], [0, 0, 0], 1),
        joined: { op: 'Join', inputs: ['base', 'raised_post', 'raised_cap'] },
        placed: transform('joined', [0, 0, 0], [0, 0, 0], settings.scale),
      };
      objects = [graphObject('assembly', nodes, 'placed', 1)];
      break;
    }
  }

  if (objects.length > MAX_OBJECTS) throw new RangeError('preset exceeds the object limit');
  return JSON.stringify({
    schema_version: 1,
    name: `simforge_${settings.preset}`,
    kind: 'model',
    generator: 'native',
    objects,
    materials,
  });
}
