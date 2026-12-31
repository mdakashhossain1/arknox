import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const targets = process.argv.slice(2).length ? process.argv.slice(2) : ['src/components'];
const iconNames = new Set(readdirSync('node_modules/@hugeicons/core-free-icons/dist/esm').filter((f) => f.endsWith('.js')).map((f) => f.slice(0, -3)));

const iconMap = {
  ArrowRight: 'ArrowRight01Icon', ArrowLeft: 'ArrowLeft01Icon', ArrowUp: 'ArrowUp01Icon', ArrowDown: 'ArrowDown01Icon',
  ArrowUpRight: 'ArrowUpRight01Icon', MoveUpRight: 'ArrowUpRight01Icon', ChevronRight: 'ArrowRight01Icon', ChevronLeft: 'ArrowLeft01Icon',
  ChevronDown: 'ArrowDown01Icon', ChevronUp: 'ArrowUp01Icon', Check: 'Tick02Icon', CheckIcon: 'Tick02Icon', Mail: 'Mail01Icon', Phone: 'Call02Icon',
  MapPin: 'Location01Icon', X: 'Cancel01Icon', Menu: 'Menu01Icon', Search: 'Search01Icon', Building: 'Building03Icon', Download: 'Download04Icon',
  LoaderIcon: 'Loading03Icon', Loader2: 'Loading03Icon', Linkedin: 'Linkedin01Icon', Facebook: 'Facebook01Icon', Github: 'GithubIcon', Twitter: 'NewTwitterIcon',
  Medal: 'Medal01Icon', Award: 'Award01Icon', Lock: 'LockPasswordIcon', BarChart3: 'ChartBarLineIcon', Users: 'UserGroupIcon', Globe: 'Globe02Icon',
  Clock: 'Clock01Icon', Calendar: 'Calendar03Icon', ExternalLink: 'LinkSquare01Icon', Star: 'StarIcon', Quote: 'QuoteDownIcon', Shield: 'Shield01Icon',
  ShieldCheck: 'ShieldCheckIcon', Circle: 'CircleIcon', Plus: 'Add01Icon', Minus: 'MinusSignIcon', Zap: 'ZapIcon', Sparkles: 'SparklesIcon',
};
const rtlFlip = new Set(['ArrowRight', 'ArrowLeft', 'ChevronRight', 'ChevronLeft', 'ArrowUpRight', 'MoveUpRight']);

const resolveIcon = (name) => {
  const base = name.replace(/Icon$/, '');
  const candidates = [iconMap[name], iconMap[base], `${base}Icon`, `${base}01Icon`].filter(Boolean);
  return candidates.find((c) => iconNames.has(c));
};

const neutral = 'slate|gray|zinc|neutral|stone';
const hue = 'red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose';
const tone = (n) => (Number(n) <= 200 ? 'tint' : 'accent');
const grey = (n) => (Number(n) <= 200 ? 'surface' : Number(n) <= 300 ? 'line' : Number(n) <= 600 ? 'muted' : Number(n) <= 800 ? 'ink' : 'night');

const classRules = [
  [/(?<![\w-])((?:[\w[\]&>*.()=-]+:)*)bg-(?:muted|accent)(?:\/\d+)?(?![\w-])/g, '$1bg-surface'],
  [/(?<![\w-])text-accent-foreground/g, 'text-ink'],
  [new RegExp(`(?<![\\w-])((?:[\\w[\\]&>*.()=-]+:)*)(bg|border|ring)-(?:${hue})-(\\d+)(?:\\/\\d+)?`, 'g'), (_, v, k, n) => `${v}${k}-${tone(n)}`],
  [new RegExp(`(?<![\\w-])((?:[\\w[\\]&>*.()=-]+:)*)text-(?:${hue})-(\\d+)(?:\\/\\d+)?`, 'g'), (_, v) => `${v}text-accent`],
  [new RegExp(`(?<![\\w-])((?:[\\w[\\]&>*.()=-]+:)*)(bg|border|text)-(?:${neutral})-(\\d+)(?:\\/\\d+)?`, 'g'), (_, v, k, n) => `${v}${k}-${grey(n)}`],
  [/(?<![\w-])((?:[\w[\]&>*.()=-]+:)*)(?:bg-gradient-to-\w+|bg-linear-to-\w+|bg-radial\S*|from-[^\s"'`]+|via-[^\s"'`]+|to-(?!\w+:)[a-z][^\s"'`]*)/g, ''],
  [/(?<![\w-])((?:[\w[\]&>*.()=-]+:)*)(?:backdrop-)?blur(?:-[\w[\].]+)?(?![\w-])/g, ''],
  [/(?<![\w-])((?:[\w[\]&>*.()=-]+:)*)(?:drop-)?shadow(?:-(?:xs|sm|md|lg|xl|2xl|inner|none))?(?![\w-])/g, ''],
  [/(?<![\w-])container(?![\w-])/g, 'wrap'],
  [/(?<![\w-])(-?)ml-/g, '$1ms-'], [/(?<![\w-])(-?)mr-/g, '$1me-'], [/(?<![\w-])pl-/g, 'ps-'], [/(?<![\w-])pr-/g, 'pe-'],
  [/(?<![\w-])(-?)left-/g, '$1start-'], [/(?<![\w-])(-?)right-/g, '$1end-'],
  [/(?<![\w-])text-left(?![\w-])/g, 'text-start'], [/(?<![\w-])text-right(?![\w-])/g, 'text-end'],
  [/(?<![\w-])border-l(?![a-z])/g, 'border-s'], [/(?<![\w-])border-r(?![a-z])/g, 'border-e'],
  [/(?<![\w-])rounded-l(?![a-z])/g, 'rounded-s'], [/(?<![\w-])rounded-r(?![a-z])/g, 'rounded-e'],
  [/(?<![\w-])rounded-tl/g, 'rounded-ss'], [/(?<![\w-])rounded-tr/g, 'rounded-se'], [/(?<![\w-])rounded-bl/g, 'rounded-es'], [/(?<![\w-])rounded-br/g, 'rounded-ee'],
];

const walk = (dir) => readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(join(dir, e.name)) : e.name.endsWith('.tsx') ? [join(dir, e.name)] : []));

const report = [];
for (const file of targets.flatMap((t) => (statSync(t).isDirectory() ? walk(t) : [t]))) {
  if (!existsSync(file)) continue;
  let src = readFileSync(file, 'utf8');
  const original = src;

  src = src.replace(/^["']use client["'];?\r?\n/, '');
  src = src.replace(/from "cn"/g, 'from "@/lib/utils"');
  src = src.replace(/(?:https?:)?\/\/(?:cdn\.shadcnblocks\.com|deifkwefumgah\.cloudfront\.net)[^"'`)\s]*/g, '');

  const used = new Set();
  const missing = [];
  src = src.replace(/import\s*\{([^}]*)\}\s*from\s*"lucide-react";?\r?\n?/g, (_, list) => {
    const names = list.split(',').map((s) => s.trim()).filter(Boolean);
    const lines = [];
    for (const raw of names) {
      const [name, alias] = raw.split(/\s+as\s+/);
      const target = resolveIcon(name);
      if (!target) { missing.push(name); continue; }
      used.add(JSON.stringify([alias ?? name, target, rtlFlip.has(name.replace(/Icon$/, ''))]));
      lines.push(target);
    }
    return '';
  });
  if (used.size) {
    const entries = [...used].map((s) => JSON.parse(s));
    for (const [local, target, flip] of entries) {
      src = src.replace(new RegExp(`<${local}(\\s[^>]*?)?\\s*/>`, 'g'), (_, attrs = '') => {
        let a = attrs;
        if (flip) a = /className="/.test(a) ? a.replace(/className="/, 'className="rtl:-scale-x-100 ') : `${a} className="rtl:-scale-x-100"`;
        return `<HugeiconsIcon icon={${target}}${a} />`;
      });
      src = src.replace(new RegExp(`(?<![\\w<])${local}(?![\\w])(?=\\s*[,}\\]])`, 'g'), `${target}`);
    }
    const targets = [...new Set(entries.map((e) => e[1]))].sort();
    const head = `import { ${targets.join(', ')} } from "@hugeicons/core-free-icons";\nimport { HugeiconsIcon } from "@hugeicons/react";\n`;
    src = head + src;
  }

  src = src.replace(/<([\w.]+\.icon|Icon)(\s[^>]*?)?\s*\/>/g, (_, ref, attrs = '') => `<HugeiconsIcon icon={${ref === 'Icon' ? 'Icon' : ref}}${attrs} />`);
  if (/<HugeiconsIcon/.test(src) && !/import \{ HugeiconsIcon \}/.test(src)) src = `import { HugeiconsIcon } from "@hugeicons/react";\n` + src;
  for (const [pattern, replacement] of classRules) src = src.replace(pattern, replacement);
  src = src.replace(/(className=")\s+/g, '$1');

  if (src !== original) writeFileSync(file, src);
  const issues = [];
  if (missing.length) issues.push(`no Hugeicons match: ${missing.join(', ')}`);
  if (/lucide/.test(src)) issues.push('lucide still referenced');
  if (/\bstyle=\{/.test(src)) issues.push('style attribute');
  if (/use(State|Effect|Ref|Context)\b|onClick|onChange/.test(src)) issues.push('client behaviour');
  if (/@radix-ui|from "radix-ui"/.test(src) && !/Slot/.test(src)) issues.push('radix');
  if (/https?:\/\/(?!arknox)/.test(src)) issues.push('external url');
  if (issues.length) report.push(`${file}: ${issues.join('; ')}`);
}
console.log(report.length ? report.join('\n') : 'clean');
