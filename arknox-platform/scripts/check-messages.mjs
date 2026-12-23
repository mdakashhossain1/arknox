import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const dir = process.argv[2] ?? 'messages';
const load = (file) => JSON.parse(readFileSync(join(dir, file), 'utf8'));

/** Variable names a pattern reads: `{name}` or `{name: function options}`. */
const placeholders = (text) => [...text.matchAll(/\{(\w+)(?::[^}]*)?\}/g)].map((match) => match[1]);

/**
 * The inputs a message takes. A plain message is a string; a message with variants (plurals)
 * is an array of `{declarations, selectors, match}`, whose inputs are its `input` declarations
 * and whatever its patterns read that is not declared `local`.
 */
function params(message) {
  if (typeof message === 'string') return [...new Set(placeholders(message))].sort().join();
  const names = new Set();
  for (const part of message) {
    const locals = new Set();
    for (const declaration of part.declarations ?? []) {
      const input = declaration.match(/^input (\w+)/);
      const local = declaration.match(/^local (\w+)/);
      if (input) names.add(input[1]);
      if (local) locals.add(local[1]);
    }
    for (const text of Object.values(part.match ?? {})) {
      for (const name of placeholders(text)) if (!locals.has(name)) names.add(name);
    }
  }
  return [...names].sort().join();
}

/** Problems with the variants of one message: each plural form the language has must be there. */
function variantProblems(file, key, message) {
  if (typeof message === 'string') return [];
  const locale = file.replace(/\.json$/, '');
  const problems = [];
  for (const part of message) {
    const plurals = (part.declarations ?? []).flatMap((declaration) => {
      const found = declaration.match(/^local (\w+) = \w+: plural/);
      return found ? [found[1]] : [];
    });
    for (const selector of plurals) {
      const keys = Object.keys(part.match ?? {});
      const has = (category) => keys.some((matched) => matched.split(/,\s*/).includes(`${selector}=${category}`));
      for (const category of new Intl.PluralRules(locale).resolvedOptions().pluralCategories) {
        if (!has(category)) problems.push(`${file}: ${key} has no "${category}" form`);
      }
    }
  }
  return problems;
}

const base = load('en.json');
const problems = [];

for (const file of readdirSync(dir).filter((name) => name.endsWith('.json'))) {
  const messages = load(file);
  for (const key of Object.keys(base)) {
    if (!messages[key]) problems.push(`${file}: missing ${key}`);
    else if (params(messages[key]) !== params(base[key])) problems.push(`${file}: placeholders differ in ${key}`);
    else problems.push(...variantProblems(file, key, messages[key]));
  }
  for (const key of Object.keys(messages)) {
    if (!(key in base)) problems.push(`${file}: unknown ${key}`);
  }
}

if (problems.length) {
  console.error(problems.join('\n'));
  process.exit(1);
}
