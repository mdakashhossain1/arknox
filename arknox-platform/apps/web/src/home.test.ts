import assert from 'node:assert/strict';
import { readdirSync, readFileSync, existsSync } from 'node:fs';
import { test } from 'node:test';

const dist = new URL('../dist/', import.meta.url);

test('built home pages carry no style attribute (CSP style-src self)', { skip: !existsSync(dist) }, () => {
  const pages = readdirSync(dist).filter((f) => /^(index|[a-z]{2}(-[A-Za-z]+)?)\.html$/.test(f));
  assert.ok(pages.length > 0);
  for (const f of pages) {
    const html = readFileSync(new URL(f, dist), 'utf8');
    assert.doesNotMatch(html, /\sstyle\s*=/i, `${f} has a style attribute`);
    assert.doesNotMatch(html, /<style[\s>]/i, `${f} has an inline <style>`);
  }
});
