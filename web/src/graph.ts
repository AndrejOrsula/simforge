/** Layered layout of SimForge graph v1 recipes for the browser's recipe diagram. */

export interface GraphLayoutNode {
  id: string;
  op: string;
  detail: string;
  column: number;
  row: number;
  output: boolean;
}

export interface GraphLayoutEdge {
  from: string;
  to: string;
}

export interface GraphLayout {
  nodes: GraphLayoutNode[];
  edges: GraphLayoutEdge[];
  columns: number;
  rows: number;
}

export interface RecipeGraph {
  object: string;
  layout: GraphLayout;
}

type JsonObject = Record<string, unknown>;

function isObject(value: unknown): value is JsonObject {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function inputsOf(node: JsonObject): string[] {
  const inputs: string[] = [];
  if (typeof node.input === 'string') inputs.push(node.input);
  if (Array.isArray(node.inputs)) inputs.push(...node.inputs.filter((value): value is string => typeof value === 'string'));
  return inputs;
}

function number(value: unknown): string {
  return typeof value === 'number' && Number.isFinite(value) ? String(Number(value.toFixed(3))) : '?';
}

function vector(value: unknown): number[] {
  return Array.isArray(value) ? value.map((item) => (typeof item === 'number' ? item : Number.NaN)) : [];
}

function describeTransform(node: JsonObject): string {
  const parts: string[] = [];
  const translation = vector(node.translation);
  if (translation.some((value) => value !== 0)) parts.push(`move ${translation.map(number).join(', ')}`);
  if (vector(node.rotation_xyz).some((value) => value !== 0)) parts.push('turn');
  const scale = vector(node.scale);
  if (scale.some((value) => value !== 1)) {
    const distinct = [...new Set(scale)];
    parts.push(`scale ${(distinct.length === 1 ? distinct : scale).map(number).join('×')}`);
  }
  return parts.join(' · ') || 'unchanged';
}

function sizes(value: unknown, separator: string): string {
  return vector(value).map(number).join(separator);
}

function describePrism(node: JsonObject): string {
  return `radius ${number(node.radius)} · height ${number(node.depth)} · ${number(node.segments)} sides`;
}

const DESCRIBERS: Readonly<Record<string, (node: JsonObject) => string>> = {
  Cube: (node) => sizes(node.size, ' × '),
  Grid: (node) => `${sizes(node.size, ' × ')} · ${sizes(node.subdivisions, ' × ')} cells`,
  UvSphere: (node) => `radius ${number(node.radius)} · ${number(node.segments)} segments × ${number(node.rings)} rings`,
  Cylinder: describePrism,
  Cone: describePrism,
  Transform: describeTransform,
  Join: (node) => `joins ${inputsOf(node).length} shapes`,
  NoiseDisplace: (node) => `relief ${number(node.amplitude)} · pattern ${number(node.frequency)} · seed ${number(node.seed)}`,
};

const OPERATION_LABELS = new Map([
  ['UvSphere', 'Sphere'],
  ['Join', 'Join shapes'],
  ['NoiseDisplace', 'Surface noise'],
]);

/** Friendly diagram labels; the recipe operation ID remains in its text alternative. */
export function operationLabel(operation: string): string {
  return OPERATION_LABELS.get(operation) ?? operation;
}

/** A short, human summary of the parameters that shape one operation's output. */
export function describeOperation(node: JsonObject): string {
  const describe = typeof node.op === 'string' && Object.hasOwn(DESCRIBERS, node.op) ? DESCRIBERS[node.op] : undefined;
  return describe ? describe(node) : '';
}

function columnsOf(nodes: JsonObject): Map<string, number> | null {
  const columns = new Map<string, number>();
  const visiting = new Set<string>();
  const visit = (id: string): number | null => {
    const known = columns.get(id);
    if (known !== undefined) return known;
    const node = nodes[id];
    if (!isObject(node) || typeof node.op !== 'string' || visiting.has(id)) return null;
    visiting.add(id);
    let column = 0;
    for (const input of inputsOf(node)) {
      const inputColumn = visit(input);
      if (inputColumn === null) return null;
      column = Math.max(column, inputColumn + 1);
    }
    visiting.delete(id);
    columns.set(id, column);
    return column;
  };
  for (const id of Object.keys(nodes)) {
    if (visit(id) === null) return null;
  }
  return columns;
}

/**
 * Lays a graph out left to right: every node sits one column after its deepest input,
 * and rows keep the recipe's node order within a column. Returns null for any graph
 * native validation would reject structurally (missing nodes or references, cycles).
 */
export function layoutGraph(graph: unknown): GraphLayout | null {
  if (!isObject(graph) || !isObject(graph.nodes) || typeof graph.output !== 'string') return null;
  const nodes = graph.nodes;
  if (!(graph.output in nodes)) return null;
  const columns = columnsOf(nodes);
  if (!columns || columns.size === 0) return null;

  const ids = Object.keys(nodes).sort((left, right) => columns.get(left)! - columns.get(right)!);
  const rowsUsed: number[] = [];
  const layoutNodes = ids.map((id) => {
    const node = nodes[id] as JsonObject;
    const column = columns.get(id)!;
    const row = rowsUsed[column] ?? 0;
    rowsUsed[column] = row + 1;
    return { id, op: node.op as string, detail: describeOperation(node), column, row, output: id === graph.output };
  });
  const edges = ids.flatMap((id) => inputsOf(nodes[id] as JsonObject).map((from) => ({ from, to: id })));
  return { nodes: layoutNodes, edges, columns: rowsUsed.length, rows: Math.max(...rowsUsed) };
}

function parseObjects(recipe: string): unknown[] {
  try {
    const value: unknown = JSON.parse(recipe);
    return isObject(value) && Array.isArray(value.objects) ? value.objects : [];
  } catch {
    return [];
  }
}

function objectGraph(object: unknown): RecipeGraph | null {
  if (!isObject(object) || !isObject(object.geometry) || object.geometry.kind !== 'graph') return null;
  const layout = layoutGraph(object.geometry.graph);
  return layout && { object: typeof object.name === 'string' ? object.name : 'object', layout };
}

/** Graphs of a recipe's graph objects, in object order; anything unparseable is skipped. */
export function recipeGraphs(recipe: string): RecipeGraph[] {
  return parseObjects(recipe).map(objectGraph).filter((graph): graph is RecipeGraph => graph !== null);
}

/** Names each step in plain language and keeps its operation ID for recipe debugging. */
export function describeGraphs(graphs: readonly RecipeGraph[]): string {
  return graphs.map(({ object, layout }) => {
    const steps = layout.nodes.map((node) => {
      const label = operationLabel(node.op);
      const operationId = label === node.op ? '' : ' (' + node.op + ')';
      const finalStep = node.output ? ' (final step)' : '';
      return label + operationId + finalStep;
    });
    return `${object}: ${steps.join(', then ')}`;
  }).join('. ');
}

export const DIAGRAM = { nodeWidth: 172, nodeHeight: 42, columnGap: 46, rowGap: 10, laneLabel: 22, laneGap: 16 } as const;

export interface DiagramNode extends GraphLayoutNode {
  x: number;
  y: number;
}

export interface DiagramLane {
  object: string;
  top: number;
  nodes: DiagramNode[];
  /** SVG path data, one cubic curve per edge, from the input's right side to the consumer's left side. */
  edges: string[];
}

export interface Diagram {
  width: number;
  height: number;
  lanes: DiagramLane[];
}

function diagramLane(object: string, layout: GraphLayout, top: number): DiagramLane {
  const { nodeWidth, nodeHeight, columnGap, rowGap, laneLabel } = DIAGRAM;
  const nodes = layout.nodes.map((node) => ({
    ...node,
    x: node.column * (nodeWidth + columnGap),
    y: laneLabel + node.row * (nodeHeight + rowGap),
  }));
  const at = new Map(nodes.map((node) => [node.id, node]));
  const edges = layout.edges.map(({ from, to }) => {
    const source = at.get(from)!;
    const target = at.get(to)!;
    const startX = source.x + nodeWidth;
    const startY = source.y + nodeHeight / 2;
    const endY = target.y + nodeHeight / 2;
    const bend = (target.x - startX) / 2;
    return `M${startX} ${startY} C${startX + bend} ${startY} ${target.x - bend} ${endY} ${target.x} ${endY}`;
  });
  return { object, top, nodes, edges };
}

/** Pixel geometry for stacked graph lanes: one lane per object, columns left to right. */
export function graphDiagram(graphs: readonly RecipeGraph[]): Diagram {
  const { nodeWidth, nodeHeight, columnGap, rowGap, laneLabel, laneGap } = DIAGRAM;
  const lanes: DiagramLane[] = [];
  let top = 0;
  for (const { object, layout } of graphs) {
    lanes.push(diagramLane(object, layout, top));
    top += laneLabel + layout.rows * (nodeHeight + rowGap) - rowGap + laneGap;
  }
  const columns = Math.max(0, ...graphs.map(({ layout }) => layout.columns));
  return { width: Math.max(0, columns * (nodeWidth + columnGap) - columnGap), height: Math.max(0, top - laneGap), lanes };
}

/** Visible summary and text alternative for the drawn graphs. */
export function graphCaption(graphs: readonly RecipeGraph[]): { summary: string; label: string } {
  if (!graphs.length) return { summary: 'No build steps to show.', label: 'No build steps available.' };
  const operations = graphs.reduce((total, { layout }) => total + layout.nodes.length, 0);
  const plural = (count: number, noun: string): string => `${count} ${noun}${count === 1 ? '' : 's'}`;
  return {
    summary: `${plural(graphs.length, 'part')} · ${plural(operations, 'step')}. Final steps highlighted.`,
    label: `Build steps. ${describeGraphs(graphs)}.`,
  };
}
