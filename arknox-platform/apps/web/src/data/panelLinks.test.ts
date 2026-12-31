import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const source = readFileSync(new URL('./site.ts', import.meta.url), 'utf8');
const panel = /panel: '(https:\/\/[^']+)'/.exec(source)?.[1];

test('the panel origin is one https origin without a trailing slash', () => {
  assert.ok(panel);
  assert.equal(new URL(panel).origin, panel);
});

test('the sign in and sign up routes exist in the panel router', () => {
  const routes = readFileSync(new URL('../../../panel/src/App.tsx', import.meta.url), 'utf8');
  assert.match(routes, /path="\/login"/);
  assert.match(routes, /path="\/register"/);
});

test('every locale has the sign in texts', () => {
  for (const locale of ['en', 'hi', 'ar']) {
    const messages = JSON.parse(readFileSync(new URL(`../../messages/${locale}.json`, import.meta.url), 'utf8'));
    for (const key of ['nav_sign_in', 'nav_get_started', 'footer_client_login']) assert.ok(messages[key], `${locale} ${key}`);
  }
});
