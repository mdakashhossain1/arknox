import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fieldOfCode, formatWait, outcomeOf, retryAfterSeconds } from './outcome.ts';

test('only network errors and server faults lead to WhatsApp', () => {
  assert.equal(outcomeOf(201), 'saved');
  assert.equal(outcomeOf(429), 'limited');
  assert.equal(outcomeOf(400), 'invalid');
  assert.equal(outcomeOf(0), 'failed');
  assert.equal(outcomeOf(503), 'failed');
  assert.equal(outcomeOf(403), 'rejected');
});

test('an error code points at its field', () => {
  assert.equal(fieldOfCode('invalid_phone'), 'phone');
  assert.equal(fieldOfCode('bot_check_failed'), undefined);
  assert.equal(fieldOfCode(undefined), undefined);
});

test('Retry-After is read only when it is a plain number of seconds', () => {
  assert.equal(retryAfterSeconds('3600'), 3600);
  assert.equal(retryAfterSeconds(null), undefined);
  assert.equal(retryAfterSeconds('Wed, 21 Oct 2026 07:28:00 GMT'), undefined);
  assert.equal(retryAfterSeconds('0'), undefined);
});

test('the wait is spelled by Intl in the visitor language', () => {
  assert.equal(formatWait(3600, 'en'), '1 hour');
  assert.equal(formatWait(90, 'en'), '2 minutes');
  assert.equal(formatWait(30, 'en'), '30 seconds');
  assert.notEqual(formatWait(3600, 'ar'), formatWait(3600, 'en'));
});
