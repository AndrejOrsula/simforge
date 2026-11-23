import { DIAGRAM, graphDiagram, operationLabel, type DiagramNode, type RecipeGraph } from './graph.ts';

const SVG = 'http://www.w3.org/2000/svg';

function svg<K extends keyof SVGElementTagNameMap>(tag: K, attributes: Record<string, string | number>, text?: string): SVGElementTagNameMap[K] {
  const element = document.createElementNS(SVG, tag);
  for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, String(value));
  if (text !== undefined) element.textContent = text;
  return element;
}

function fit(text: string, limit: number): string {
  return text.length > limit ? `${text.slice(0, limit - 1)}…` : text;
}

function nodeElement(node: DiagramNode): SVGGElement {
  const group = svg('g', { class: `graph-node graph-op-${node.op.toLowerCase()}${node.output ? ' is-output' : ''}`, transform: `translate(${node.x} ${node.y})` });
  group.append(
    svg('title', {}, `${node.id}: ${node.op}${node.detail ? ` (${node.detail})` : ''}${node.output ? ', graph output' : ''}`),
    svg('rect', { width: DIAGRAM.nodeWidth, height: DIAGRAM.nodeHeight, rx: 8 }),
    svg('circle', { class: 'graph-node-dot', cx: 12, cy: 15, r: 3.5 }),
    svg('text', { class: 'graph-node-op', x: 21, y: 18 }, fit(operationLabel(node.op), 18)),
    svg('text', { class: 'graph-node-detail', x: 10, y: 33 }, fit(node.detail || node.id, 29)),
  );
  return group;
}

/** Draws each object's graph as a left-to-right lane of operation nodes. */
export function renderGraphs(container: HTMLElement, graphs: readonly RecipeGraph[]): void {
  container.replaceChildren();
  if (!graphs.length) return;
  const diagram = graphDiagram(graphs);
  const root = svg('svg', { class: 'graph-svg', 'aria-hidden': 'true', focusable: 'false', viewBox: `-1 -1 ${diagram.width + 2} ${diagram.height + 2}`, width: diagram.width + 2, height: diagram.height + 2 });
  for (const lane of diagram.lanes) {
    const group = svg('g', { class: 'graph-lane', transform: `translate(0 ${lane.top})` });
    group.append(svg('text', { class: 'graph-lane-label', y: 13 }, fit(lane.object, 40)));
    group.append(...lane.edges.map((d) => svg('path', { class: 'graph-edge', d })));
    group.append(...lane.nodes.map(nodeElement));
    root.append(group);
  }
  container.append(root);
}
