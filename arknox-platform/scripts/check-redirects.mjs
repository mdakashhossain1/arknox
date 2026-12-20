// Checks apps/web/public/_redirects after a build: every target must be a fixed page of
// this site. A placeholder such as :splat could carry `//other.site` and send visitors
// off-site, and a target with no built page would end on the 404 page.
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const [file = 'public/_redirects', dist = 'dist'] = process.argv.slice(2);
const problems = [];
const seen = new Set();

readFileSync(file, 'utf8').split('\n').forEach((raw, index) => {
  const line = raw.trim();
  if (!line || line.startsWith('#')) return;
  const where = `${file}:${index + 1}`;
  const [from, to, status, ...rest] = line.split(/\s+/);
  if (rest.length || !to) problems.push(`${where}: expected "from to status"`);
  if (status !== '301') problems.push(`${where}: status must be 301`);
  if (seen.has(from)) problems.push(`${where}: ${from} is listed twice`);
  seen.add(from);
  if (!/^\/[a-z0-9-]*$/.test(to ?? '')) {
    problems.push(`${where}: target ${to} must be a fixed page of this site`);
    return;
  }
  const page = to === '/' ? 'index.html' : `${to.slice(1)}.html`;
  if (!existsSync(join(dist, page))) problems.push(`${where}: no built page for ${to}`);
});

if (problems.length) {
  console.error(problems.join('\n'));
  process.exit(1);
}
console.log(`redirects ok (${seen.size})`);
