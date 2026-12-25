import assert from 'node:assert/strict';
import { test } from 'node:test';
import { logoLooks } from './looks.ts';
import { logoStyle, logoVariants } from './logoVariants.ts';

test('every logo look has a drawing and every drawing is a look', () => {
  assert.deepEqual(Object.keys(logoVariants).sort(), [...logoLooks].sort());
});

test('each variant stays under 3 KB', () => {
  for (const [name, variant] of Object.entries(logoVariants)) {
    assert.ok(Buffer.byteLength(Object.values(variant).join('')) < 3072, name);
  }
});

test('a variant is still unless <html data-motion="on">', () => {
  for (const look of logoLooks) {
    const { css } = logoVariants[look];
    assert.ok(!css.includes('animation'), `${look}: static rules never animate`);
    const rules = logoStyle(look).split('@keyframes')[0];
    const gate = rules.indexOf(":root[data-motion='on']");
    assert.ok(gate > 0, look);
    assert.ok(!rules.slice(0, gate).includes('animation'), `${look}: animation outside the motion gate`);
  }
});

test('a drawing is decoration only: no text, no links, no scripts', () => {
  for (const { svg } of Object.values(logoVariants)) assert.doesNotMatch(svg, /<(text|a|script|image|title)\b/);
});
