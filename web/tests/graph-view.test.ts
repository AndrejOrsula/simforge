import assert from 'node:assert/strict';
import test from 'node:test';
import { graphDiagram, recipeGraphs } from '../src/graph.ts';
import { renderGraphs } from '../src/graph-view.ts';

/** Just enough of the DOM for the SVG writer: elements with attributes, text and children. */
class FakeElement {
  readonly attributes = new Map<string, string>();
  children: FakeElement[] = [];
  textContent = '';
  readonly namespace: string;
  readonly tag: string;
  constructor(namespace: string, tag: string) {
    this.namespace = namespace;
    this.tag = tag;
  }
  setAttribute(name: string, value: string): void { this.attributes.set(name, value); }
  getAttribute(name: string): string | null { return this.attributes.get(name) ?? null; }
  append(...nodes: FakeElement[]): void { this.children.push(...nodes); }
  replaceChildren(...nodes: FakeElement[]): void { this.children = nodes; }
  all(tag: string): FakeElement[] {
    return this.children.flatMap((child) => [...(child.tag === tag ? [child] : []), ...child.all(tag)]);
  }
}

function withDocument(run: () => void): void {
  const descriptor = Object.getOwnPropertyDescriptor(globalThis, 'document');
  Object.defineProperty(globalThis, 'document', { configurable: true, value: { createElementNS: (namespace: string, tag: string) => new FakeElement(namespace, tag) } });
  try {
    run();
  } finally {
    if (descriptor) Object.defineProperty(globalThis, 'document', descriptor);
    else Reflect.deleteProperty(globalThis, 'document');
  }
}

const recipe = JSON.stringify({ objects: [{ name: 'a_very_long_object_name_that_will_not_fit_in_the_lane_label', geometry: { kind: 'graph', graph: {
  nodes: {
    sphere: { op: 'UvSphere', radius: 1, segments: 32, rings: 16 },
    rugged: { op: 'NoiseDisplace', input: 'sphere', amplitude: 0.123456, frequency: 12.345678, seed: 123456789 },
    mystery: { op: 'Mystery' },
  },
  output: 'rugged',
} } }] });

test('renderer draws one titled node per operation, one path per edge, and marks the output', () => {
  withDocument(() => {
    const container = new FakeElement('html', 'div');
    container.append(new FakeElement('html', 'p'));
    renderGraphs(container as unknown as HTMLElement, recipeGraphs(recipe));
    assert.equal(container.children.length, 1);
    const [root] = container.children;
    assert.equal(root.namespace, 'http://www.w3.org/2000/svg');
    assert.equal(root.getAttribute('aria-hidden'), 'true');
    const { width, height } = graphDiagram(recipeGraphs(recipe));
    assert.equal(root.getAttribute('viewBox'), `-1 -1 ${width + 2} ${height + 2}`, 'a one-unit margin keeps node borders inside the viewport');
    assert.deepEqual([root.getAttribute('width'), root.getAttribute('height')], [String(width + 2), String(height + 2)]);
    assert.deepEqual(root.all('path').map((path) => path.getAttribute('class')), ['graph-edge']);
    const nodes = root.all('g').filter((group) => group.getAttribute('class')?.startsWith('graph-node'));
    assert.deepEqual(nodes.map((node) => node.getAttribute('class')), ['graph-node graph-op-uvsphere', 'graph-node graph-op-mystery', 'graph-node graph-op-noisedisplace is-output']);
    const titles = root.all('title').map((title) => title.textContent);
    assert.deepEqual(titles, ['sphere: UvSphere (radius 1 · 32 segments × 16 rings)', 'mystery: Mystery', 'rugged: NoiseDisplace (relief 0.123 · pattern 12.346 · seed 123456789), graph output']);
    const texts = root.all('text').map((text) => text.textContent);
    assert.equal(texts[0], 'a_very_long_object_name_that_will_not_f…');
    assert.ok(texts.includes('Sphere'), 'the familiar label is visible for UvSphere');
    assert.ok(texts.includes('Surface noise'), 'the familiar label is visible for NoiseDisplace');
    assert.ok(texts.includes('mystery'), 'an operation without a summary shows its node ID');
    assert.ok(texts.includes('relief 0.123 · pattern 12.34…'), 'long summaries are cut to the node width');
  });
});

test('renderer clears the container when there is nothing to draw', () => {
  withDocument(() => {
    const container = new FakeElement('html', 'div');
    container.append(new FakeElement('html', 'p'));
    renderGraphs(container as unknown as HTMLElement, []);
    assert.equal(container.children.length, 0);
  });
});

test('names exactly at the lane label limit are kept whole', () => {
  withDocument(() => {
    const container = new FakeElement('html', 'div');
    const name = 'x'.repeat(40);
    renderGraphs(container as unknown as HTMLElement, recipeGraphs(JSON.stringify({ objects: [{ name, geometry: { kind: 'graph', graph: { nodes: { c: { op: 'Cube', size: [1, 1, 1] } }, output: 'c' } } }] })));
    assert.equal(container.children[0].all('text')[0].textContent, name);
  });
});
