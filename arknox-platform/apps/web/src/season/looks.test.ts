import assert from 'node:assert/strict';
import { test } from 'node:test';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { logoLookFor, lookFor, looks } from './looks.ts';

const on = (month: number, day: number, zone: string) => lookFor(new Date(2027, month - 1, day), zone);

test('winter runs over the new year and ends earlier in India', () => {
  assert.equal(on(11, 30, 'Asia/Kolkata'), undefined);
  assert.equal(on(12, 1, 'Asia/Kolkata'), 'winter');
  assert.equal(on(2, 9, 'Asia/Calcutta'), 'winter');
  assert.equal(on(2, 10, 'Asia/Kolkata'), undefined);
  assert.equal(on(2, 28, 'Europe/London'), 'winter');
  assert.equal(on(1, 15, 'America/Indianapolis'), 'winter');
  assert.equal(on(1, 15, 'America/Kentucky/Louisville'), 'winter');
  assert.equal(on(3, 1, 'America/New_York'), undefined);
});

test('the new year comes before winter, everywhere', () => {
  for (const zone of ['Asia/Kolkata', 'Asia/Dubai', 'Australia/Sydney', 'UTC']) {
    assert.equal(on(12, 31, zone), 'new-year');
    assert.equal(on(1, 2, zone), 'new-year');
  }
  assert.equal(on(1, 3, 'Asia/Kolkata'), 'winter');
});

test('the south has its winter in June, and warm countries have none', () => {
  assert.equal(on(7, 1, 'Australia/Sydney'), 'winter');
  assert.equal(on(12, 25, 'Pacific/Auckland'), undefined);
  assert.equal(on(12, 25, 'Asia/Dubai'), undefined);
  assert.equal(on(7, 1, 'Asia/Kolkata'), undefined);
  assert.equal(on(12, 25, ''), undefined);
});

test('national day shows only in India, on 25 and 26 January and 14 and 15 August', () => {
  assert.equal(on(1, 26, 'Asia/Kolkata'), 'national-day');
  assert.equal(on(8, 15, 'Asia/Calcutta'), 'national-day');
  assert.equal(on(8, 16, 'Asia/Kolkata'), undefined);
  assert.equal(on(1, 26, 'Europe/London'), 'winter');
  assert.equal(on(8, 15, 'Asia/Dubai'), undefined);
  assert.equal(on(8, 15, 'America/New_York'), undefined);
});

test('the dated looks never pick summer, monsoon, autumn, spring, diwali, holi or eid by themselves', () => {
  const picked = new Set<string | undefined>();
  for (const zone of ['Asia/Kolkata', 'Europe/Paris', 'Australia/Sydney', 'Asia/Dubai', 'America/Chicago']) {
    for (let day = 0; day < 366; day++) picked.add(lookFor(new Date(2028, 0, 1 + day), zone));
  }
  assert.deepEqual([...picked].filter(Boolean).sort(), ['national-day', 'new-year', 'winter']);
});

test('the logo look: a forced look wins, else today\'s look', () => {
  assert.equal(logoLookFor('summer', undefined), 'summer');
  assert.equal(logoLookFor('summer', 'winter'), 'summer');
  assert.equal(logoLookFor(null, 'new-year'), 'new-year');
  assert.equal(logoLookFor('spring', 'winter'), 'spring');
  assert.equal(logoLookFor('nonsense', 'winter'), 'winter');
  assert.equal(logoLookFor(null, undefined), undefined);
});

test('every look has a scene, a logo picture in both formats and sizes, and nothing else', () => {
  const root = new URL('../../', import.meta.url);
  const page = readFileSync(new URL('src/components/SeasonLook.astro', root), 'utf8');
  const assets = readdirSync(new URL('src/assets/seasons/', root)).sort();
  const expected = looks.flatMap((look) => [128, 256].flatMap((width) => ['avif', 'webp'].map((type) => `${look}-logo-${width}.${type}`))).sort();
  assert.deepEqual(assets, expected);
  for (const look of looks) {
    assert.match(page, new RegExp(`'?${look}'?: async`), `${look} has no loader`);
    assert.ok(existsSync(new URL(`src/season/${look}.ts`, root)), `${look}.ts is missing`);
  }
});

test('the season code adds no inline style', () => {
  const dir = new URL('./', import.meta.url);
  for (const file of readdirSync(dir).filter((name) => name.endsWith('.ts') && !name.endsWith('.test.ts'))) {
    assert.doesNotMatch(readFileSync(new URL(file, dir), 'utf8'), /\.style\b|setAttribute\('style'|style=/, `${file} sets a style`);
  }
});
