import { createHash } from 'node:crypto';
import { readFileSync, readdirSync, statSync, writeFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';

const dist = process.argv[2] ?? 'dist';
const walk = (dir) => readdirSync(dir).flatMap((name) => {
  const path = join(dir, name);
  return statSync(path).isDirectory() ? walk(path) : path.endsWith('.html') ? [path] : [];
});

const file = (body, ext) => {
  const name = `_astro/inline.${createHash('sha256').update(body).digest('hex').slice(0, 8)}.${ext}`;
  if (!existsSync(join(dist, name))) writeFileSync(join(dist, name), body);
  return `/${name}`;
};

let moved = 0;
for (const path of walk(dist)) {
  const html = readFileSync(path, 'utf8')
    .replace(/<script(?![^>]*\bsrc=)(?![^>]*type="application\/(?:ld\+)?json")([^>]*)>([\s\S]*?)<\/script>/g, (_, attrs, body) => {
      moved += 1;
      return `<script${attrs} src="${file(body, 'js')}"></script>`;
    })
    .replace(/<style>([\s\S]*?)<\/style>/g, (_, body) => {
      moved += 1;
      return `<link rel="stylesheet" href="${file(body, 'css')}">`;
    });
  writeFileSync(path, html);
}
console.log(`externalized ${moved} inline blocks`);
