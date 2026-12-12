import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const dir = process.argv[2] ?? 'messages';
const params = (text) => (text.match(/\{\w+\}/g) ?? []).sort().join();
const load = (file) => JSON.parse(readFileSync(join(dir, file), 'utf8'));
const base = load('en.json');
const problems = [];

for (const file of readdirSync(dir).filter((name) => name.endsWith('.json'))) {
  const messages = load(file);
  for (const key of Object.keys(base)) {
    if (!messages[key]) problems.push(`${file}: missing ${key}`);
    else if (params(messages[key]) !== params(base[key])) problems.push(`${file}: placeholders differ in ${key}`);
  }
  for (const key of Object.keys(messages)) {
    if (!(key in base)) problems.push(`${file}: unknown ${key}`);
  }
}

if (problems.length) {
  console.error(problems.join('\n'));
  process.exit(1);
}
