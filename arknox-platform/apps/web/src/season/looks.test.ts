import assert from 'node:assert/strict';
import { test } from 'node:test';
import { logoLookFor, lookFor } from './looks.ts';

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

test('the logo look: a forced look wins, summer only when asked, else today\'s look', () => {
  assert.equal(logoLookFor('summer', undefined), 'summer');
  assert.equal(logoLookFor('summer', 'winter'), 'summer');
  assert.equal(logoLookFor(null, 'new-year'), 'new-year');
  assert.equal(logoLookFor('spring', 'winter'), 'winter');
  assert.equal(logoLookFor(null, undefined), undefined);
});
