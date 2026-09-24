import assert from 'node:assert/strict';
import test from 'node:test';
import * as THREE from 'three';
import { opaqueCssColor } from '../src/color.ts';

test('drops alpha from the minified production grid tokens', () => {
  assert.equal(opaqueCssColor('#bccdbf21'), '#bccdbf');
  assert.equal(opaqueCssColor(' #C6DECF1F '), '#C6DECF');
  assert.equal(opaqueCssColor('#abcd'), '#abc');
});

test('keeps opaque hex, named and unsupported colours unchanged', () => {
  for (const value of ['#5369c1', '#fff', 'steelblue', 'hsl(120, 50%, 50%)', '#12345', 'rgb(1, 2)', 'rgb(1 2 3 / 0.5 / 1)', 'rgb(1, 2, 3 / 0.5)', 'rgb(none 2 3)']) {
    assert.equal(opaqueCssColor(value), value.trim(), value);
  }
});

test('converts comma and space rgb syntax to opaque hex', () => {
  assert.equal(opaqueCssColor('rgba(188, 205, 191, 0.13)'), '#bccdbf');
  assert.equal(opaqueCssColor('rgb(198 222 207 / 12%)'), '#c6decf');
  assert.equal(opaqueCssColor('rgb(198 222 207)'), '#c6decf');
  assert.equal(opaqueCssColor('rgb(100%, 0%, 50%)'), '#ff0080');
  assert.equal(opaqueCssColor('RGBA(300, 0.4, 10.5, 1)'), '#ff000b');
});

function captureWarnings(action: () => void): unknown[][] {
  const warnings: unknown[][] = [];
  const original = console.warn;
  console.warn = (...args: unknown[]) => warnings.push(args);
  try {
    action();
  } finally {
    console.warn = original;
  }
  return warnings;
}

test('three.js rejects the raw minified grid token that the viewer receives', () => {
  const warnings = captureWarnings(() => new THREE.Color('#bccdbf21'));
  assert.equal(warnings.length, 1);
  assert.match(String(warnings[0][0]), /Invalid hex color #bccdbf21/);
});

test('three.js parses normalized theme colours without warnings', () => {
  const warnings = captureWarnings(() => {
    const grid = new THREE.Color(opaqueCssColor('#bccdbf21'));
    assert.equal(grid.getHexString(), 'bccdbf');
    assert.equal(new THREE.Color(opaqueCssColor('rgba(198, 222, 207, 0.12)')).getHexString(), 'c6decf');
    assert.equal(new THREE.Color(opaqueCssColor('#5369c1')).getHexString(), '5369c1');
  });
  assert.deepEqual(warnings, []);
});
