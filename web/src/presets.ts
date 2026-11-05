import { MAX_GRAPH_EDGES, MAX_GRAPH_NODES, MAX_OBJECTS, type Preset, type PresetId, type Settings } from './types.ts';
import { validateSettings } from './state.ts';

export { CONTROL_LIMITS, MAX_RECIPE_BYTES } from './types.ts';

export const PRESETS: readonly Preset[] = [
  {
    id: 'rock',
    title: 'Weathered rock',
    description: 'A seeded, displaced stone with a rounded profile.',
    look: { color: '#8b8274', roughness: 0.82, amplitude: 0.18, frequency: 2.4 },
  },
  {
    id: 'asteroid',
    title: 'Asteroid',
    description: 'Three octaves of seeded noise on a stretched, tumbling body.',
    look: { color: '#6f6a64', roughness: 0.9, amplitude: 0.3, frequency: 1.8 },
  },
  {
    id: 'boulders',
    title: 'Boulder field',
    description: 'Eight seeded boulders, each its own object, on rough ground.',
    look: { color: '#6d655c', roughness: 0.88, amplitude: 0.2, frequency: 2.2 },
  },
  {
    id: 'rover',
    title: 'Planetary rover',
    description: 'A six-wheeled rover with arm and mast in five materials.',
    look: { color: '#dcd6c8', roughness: 0.45, amplitude: 0.16, frequency: 1.4 },
  },
  {
    id: 'terrain',
    title: 'Terrain patch',
    description: 'A gridded surface shaped by native noise displacement.',
    look: { color: '#a08f78', roughness: 0.92, amplitude: 0.3, frequency: 1.4 },
  },
  {
    id: 'assembly',
    title: 'Signal tower',
    description: 'Joined and transformed native primitives.',
    look: { color: '#8f9bab', roughness: 0.4 },
  },
  {
    id: 'primitives',
    title: 'Primitive study',
    description: 'A cube, cylinder, and cone in one small study.',
    look: { color: '#b3a48c', roughness: 0.55 },
  },
];

/** Switches to a preset's look; seed, detail and scale carry over. */
export function selectPreset(settings: Settings, preset: PresetId): Settings {
  const entry = PRESETS.find(({ id }) => id === preset);
  if (!entry) throw new TypeError(`unknown preset ${String(preset)}`);
  return validateSettings({ ...settings, ...entry.look, preset });
}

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

type Vec3 = [number, number, number];

function place(input: string, translation: Vec3, rotation_xyz: Vec3 = [0, 0, 0], scale: Vec3 = [1, 1, 1]): JsonObject {
  return { op: 'Transform', input, translation, rotation_xyz, scale };
}

/** Copies of `input` at each position, joined into `${prefix}s`. */
function copies(prefix: string, input: string, positions: readonly Vec3[]): Record<string, JsonObject> {
  const nodes: Record<string, JsonObject> = {};
  positions.forEach((position, index) => { nodes[`${prefix}_${index + 1}`] = place(input, position); });
  nodes[`${prefix}s`] = { op: 'Join', inputs: Object.keys(nodes) };
  return nodes;
}

function noiseGround(settings: Settings, size: number, relief: number, frequency: number): Record<string, JsonObject> {
  const cells = 10 + settings.detail * 6;
  return {
    plane: { op: 'Grid', size: [size, size], subdivisions: [cells, cells] },
    ground: { op: 'NoiseDisplace', input: 'plane', amplitude: settings.amplitude * relief, frequency: settings.frequency * frequency, seed: 0 },
  };
}

function hexToLinear(hex: string): [number, number, number, number] {
  const channel = (offset: number): number => sRGBToLinear(Number.parseInt(hex.slice(offset, offset + 2), 16));
  return [channel(1), channel(3), channel(5), 1];
}

function asteroid(settings: Settings): JsonObject[] {
  const nodes: Record<string, JsonObject> = {
    body: { op: 'UvSphere', radius: 1, segments: 12 + settings.detail * 12, rings: 6 + settings.detail * 6 },
    lumps: { op: 'NoiseDisplace', input: 'body', amplitude: settings.amplitude * 1.6, frequency: settings.frequency * 0.5, seed: 1 },
    pits: { op: 'NoiseDisplace', input: 'lumps', amplitude: settings.amplitude * 0.5, frequency: settings.frequency * 2.2, seed: 2 },
    grit: { op: 'NoiseDisplace', input: 'pits', amplitude: settings.amplitude * 0.15, frequency: settings.frequency * 6, seed: 3 },
    tumble: place('grit', [0, 0, 0], [0.35, 0.2, 0.6], [1.4, 1, 0.82]),
  };
  return [graphObject('asteroid', nodes, 'tumble', settings.scale)];
}

// x, y, radius, vertical squash, heading of each boulder in the field.
const BOULDERS: readonly [number, number, number, number, number][] = [
  [-0.4, 0.3, 0.95, 0.72, 0.8], [1.7, 0.6, 0.7, 0.8, 2], [-1.6, -1.2, 0.55, 0.75, 0.3], [0.6, 2, 0.5, 0.78, 1.7],
  [-2, 1.5, 0.42, 0.65, 2.6], [0.9, -1.7, 0.38, 0.7, 1.1], [-1, -2.3, 0.3, 0.6, 2.2], [2.3, -0.9, 0.28, 0.7, 0.5],
];

function boulders(settings: Settings): JsonObject[] {
  const rocks = BOULDERS.map(([x, y, radius, squash, heading], index) => graphObject(`boulder_${index + 1}`, {
    stone: { op: 'UvSphere', radius: 1, segments: 10 + settings.detail * 6, rings: 6 + settings.detail * 4 },
    rugged: { op: 'NoiseDisplace', input: 'stone', amplitude: settings.amplitude, frequency: settings.frequency, seed: index + 1 },
    placed: place('rugged', [x, y, radius * squash * 0.35], [0, 0, heading], [radius * 1.15, radius, radius * squash]),
  }, 'placed', settings.scale));
  return [graphObject('ground', noiseGround(settings, 6, 0.5, 0.35), 'ground', settings.scale, 'regolith'), ...rocks];
}

const WHEELS: readonly Vec3[] = [[-0.62, -0.62, 0.27], [0, -0.62, 0.27], [0.62, -0.62, 0.27], [-0.62, 0.62, 0.27], [0, 0.62, 0.27], [0.62, 0.62, 0.27]];

function rover(settings: Settings): JsonObject[] {
  const segments = 8 + settings.detail * 8;
  const quarter = Math.PI / 2;
  const part = (name: string, nodes: Record<string, JsonObject>, output: string, material: string): JsonObject =>
    graphObject(name, nodes, output, settings.scale, material);
  return [
    part('ground', noiseGround(settings, 3.6, 0.3, 0.5), 'ground', 'regolith'),
    part('chassis', {
      deck: place('box', [0, 0, 0.72]),
      box: { op: 'Cube', size: [1.5, 0.95, 0.32] },
      nose: { op: 'Cube', size: [0.35, 0.7, 0.2] },
      front: place('nose', [0.88, 0, 0.66]),
      electronics: { op: 'Cube', size: [0.5, 0.5, 0.22] },
      bay: place('electronics', [-0.45, 0, 0.99]),
      body: { op: 'Join', inputs: ['deck', 'front', 'bay'] },
    }, 'body', 'surface'),
    part('wheels', {
      tire: { op: 'Cylinder', radius: 0.27, depth: 0.2, segments },
      rolling: place('tire', [0, 0, 0], [quarter, 0, 0]),
      ...copies('wheel', 'rolling', WHEELS),
    }, 'wheels', 'tire'),
    part('hubs', {
      axle: { op: 'Cylinder', radius: 0.1, depth: 0.24, segments },
      turned: place('axle', [0, 0, 0], [quarter, 0, 0]),
      ...copies('hub', 'turned', WHEELS),
    }, 'hubs', 'metal'),
    part('suspension', {
      rocker: { op: 'Cube', size: [1.36, 0.06, 0.07] },
      ...copies('bogie', 'rocker', [[0, -0.62, 0.5], [0, 0.62, 0.5]]),
      mast: { op: 'Cylinder', radius: 0.045, depth: 0.75, segments },
      raised_mast: place('mast', [0.45, 0.25, 1.25]),
      head: { op: 'Cube', size: [0.16, 0.36, 0.14] },
      raised_head: place('head', [0.47, 0.25, 1.68]),
      shoulder: { op: 'UvSphere', radius: 0.055, segments, rings: 4 + settings.detail * 2 },
      shoulder_joint: place('shoulder', [0.92, 0.32, 0.73]),
      elbow_joint: place('shoulder', [1.316, 0.32, 1.035]),
      boom: { op: 'Cylinder', radius: 0.035, depth: 0.5, segments },
      upper_arm: place('boom', [1.12, 0.32, 0.88], [0, 0.9, 0]),
      forearm: place('boom', [1.468, 0.32, 0.869], [0, 2.4, 0], [1, 1, 0.9]),
      tool: { op: 'Cone', radius: 0.075, depth: 0.14, segments },
      scoop: place('tool', [1.62, 0.32, 0.63], [Math.PI, 0, 0]),
      frame: { op: 'Join', inputs: ['bogies', 'raised_mast', 'raised_head', 'shoulder_joint', 'elbow_joint', 'upper_arm', 'forearm', 'scoop'] },
    }, 'frame', 'metal'),
    part('solar_panel', {
      sheet: { op: 'Cube', size: [1.25, 1.05, 0.025] },
      tilted: place('sheet', [-0.15, 0, 1.16], [0, -0.08, 0]),
    }, 'tilted', 'panel'),
  ];
}

const SCENE_MATERIALS = {
  regolith: { base_color: hexToLinear('#9a6142'), metallic: 0, roughness: 0.95 },
  tire: { base_color: hexToLinear('#2b2b2e'), metallic: 0, roughness: 0.85 },
  metal: { base_color: hexToLinear('#b8bcc4'), metallic: 0.85, roughness: 0.32 },
  panel: { base_color: hexToLinear('#1f3d73'), metallic: 0.5, roughness: 0.22 },
};

function sRGBToLinear(channel: number): number {
  const value = channel / 255;
  return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
}

export function buildRecipe(input: Settings): string {
  const settings = validateSettings(input);
  const detail = settings.detail;
  const segments = 8 + detail * 8;
  const surface = { base_color: hexToLinear(settings.color), metallic: 0, roughness: settings.roughness };
  let materials: Record<string, JsonObject> = { surface };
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
    case 'asteroid':
      objects = asteroid(settings);
      break;
    case 'boulders':
      objects = boulders(settings);
      materials = { surface, regolith: SCENE_MATERIALS.regolith };
      break;
    case 'rover':
      objects = rover(settings);
      materials = { surface, ...SCENE_MATERIALS };
      break;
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
