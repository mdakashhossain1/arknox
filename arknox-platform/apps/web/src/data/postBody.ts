// Turns the markup of a blog post's body into the page, a Markdown twin and the facts search
// engines read. The body is the admin editor's markup (already checked by the API and by
// content.ts); a line made of a [shortcode] becomes a richer block: callouts, tables,
// images, charts, videos, code, checklists, key takeaways, FAQ and a call to action.
import { icons } from '@iconify-json/hugeicons';

export type PostLabels = {
  note: string;
  tip: string;
  warning: string;
  takeaways: string;
  transcript: string;
  watchOnYoutube: string;
  anchor: string;
  chartData: string;
  ctaButton: string;
  copy: string;
  copied: string;
};

export type InlineImage = { src: string; width: number; height: number };

export type RenderOptions = {
  lang: string;
  dir: 'ltr' | 'rtl';
  labels: PostLabels;
  /** Gives a page of this site its address in the page's language. */
  localize: (path: string) => string;
  origin: string;
  image: (pid: string) => InlineImage | undefined;
};

export type Heading = { id: string; text: string; level: 2 | 3 };
export type Video = { id: string; title: string; description: string; transcript: string; uploadDate?: string };
export type Question = { question: string; answer: string };

export type Rendered = {
  html: string;
  markdown: string;
  headings: Heading[];
  questions: Question[];
  videos: Video[];
  images: string[];
  words: number;
};

type Block = { tag: string; html: string };

const entities: Record<string, string> = { amp: '&', lt: '<', gt: '>', quot: '"', '#39': "'", nbsp: ' ' };
const decode = (value: string) => value.replace(/&(amp|lt|gt|quot|#39|nbsp);/g, (_, name: string) => entities[name]);
const escape = (value: string) => value.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
export const textOf = (html: string) => decode(html.replace(/<br>/g, ' ').replace(/<[^>]*>/g, ' ')).replace(/\s+/g, ' ').trim();

const icon = (name: string) => {
  const found = icons.icons[name];
  return found ? `<svg class="size-5" viewBox="0 0 24 24" aria-hidden="true">${found.body}</svg>` : '';
};

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;
const PAGE = /^\/(?!\/)[A-Za-z0-9/_-]*$/;
const VIDEO = /^[A-Za-z0-9_-]{11}$/;

/** The pids of the images a body shows with [image: ...]. */
export const imageIds = (body: string) =>
  [...body.matchAll(/\[image:\s*([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})/g)].map((found) => found[1]);

function split(html: string): Block[] {
  const blocks: Block[] = [];
  let at = 0;
  while (at < html.length) {
    const open = /^<(p|h2|h3|ul|ol|blockquote)>/.exec(html.slice(at));
    if (!open) {
      at++;
      continue;
    }
    const tag = open[1];
    const start = at + open[0].length;
    const tags = new RegExp(`<(/?)${tag}>`, 'g');
    tags.lastIndex = start;
    let depth = 1;
    let close: RegExpExecArray | null = null;
    for (let found = tags.exec(html); found; found = tags.exec(html)) {
      depth += found[1] ? -1 : 1;
      if (!depth) {
        close = found;
        break;
      }
    }
    if (!close) {
      blocks.push({ tag: 'p', html: html.slice(start) });
      break;
    }
    blocks.push({ tag, html: html.slice(start, close.index) });
    at = close.index + close[0].length;
  }
  return blocks;
}

export function slugOf(text: string) {
  const slug = text.toLowerCase().normalize('NFC').replace(/[^\p{L}\p{M}\p{N}]+/gu, '-').replace(/^-+|-+$/g, '');
  return slug.slice(0, 60).replace(/-+$/, '') || 'section';
}

type Link = { href: string; rel?: string; external: boolean; absolute: string };

function resolve(href: string, options: RenderOptions): Link {
  const raw = decode(href);
  if (/^mailto:/i.test(raw)) return { href, external: false, absolute: raw };
  if (/^https?:\/\/(www\.)?arknox\.in(\/|$)/i.test(raw)) {
    const path = raw.replace(/^https?:\/\/(www\.)?[^/]+/i, '') || '/';
    const localized = /^\/(hi|ar)(\/|$)/.test(path) ? path : options.localize(path);
    return { href: escape(localized), external: false, absolute: new URL(localized, options.origin).href };
  }
  const marker = /#(sponsored|nofollow|ugc)$/.exec(raw)?.[1];
  const clean = raw.replace(/#(sponsored|nofollow|ugc)$/, '');
  const rel = marker === 'sponsored' ? 'sponsored nofollow noopener noreferrer' : marker === 'ugc' ? 'ugc nofollow noopener noreferrer' : marker === 'nofollow' ? 'nofollow noopener noreferrer' : 'noopener noreferrer';
  return { href: escape(clean), rel, external: true, absolute: clean };
}

function links(html: string, options: RenderOptions) {
  return html.replace(/<a\s+([^>]*)>/g, (whole, attributes: string) => {
    const href = /href="([^"]*)"/.exec(attributes)?.[1];
    if (href === undefined) return whole;
    const link = resolve(href, options);
    return `<a href="${link.href}"${link.rel ? ` rel="${link.rel}"` : ''}>`;
  });
}

function inlineMarkdown(html: string, options: RenderOptions) {
  const text = html
    .replace(/<br>/g, '  \n')
    .replace(/<\/?(strong)>/g, '**')
    .replace(/<\/?em>/g, '*')
    .replace(/<a\s+[^>]*href="([^"]*)"[^>]*>([\s\S]*?)<\/a>/g, (_, href: string, label: string) => `[${label.replace(/<[^>]*>/g, '')}](${resolve(href, options).absolute})`)
    .replace(/<[^>]*>/g, '');
  return decode(text).trim();
}

const fields = (rest: string) => rest.split(/\s*\|\s*/).map((item) => item.trim());
const tableCells = (line: string) => line.trim().replace(/^\||\|$/g, '').split('|').map((cell) => cell.trim());

const wordsIn = (text: string) => text.split(/\s+/).filter(Boolean).length;

export function renderPost(body: string, options: RenderOptions): Rendered {
  const blocks = split(body);
  const html: string[] = [];
  const markdown: string[] = [];
  const headings: Heading[] = [];
  const questions: Question[] = [];
  const videos: Video[] = [];
  const images: string[] = [];
  const used = new Set<string>();
  const { labels } = options;
  const number = new Intl.NumberFormat(options.lang);
  let words = 0;
  let chartCount = 0;

  const idFor = (text: string) => {
    let id = slugOf(text);
    for (let n = 2; used.has(id); n++) id = `${slugOf(text)}-${n}`;
    used.add(id);
    return id;
  };
  const heading = (level: 2 | 3, inner: string, track: boolean) => {
    const text = textOf(inner);
    const id = idFor(text);
    if (track) headings.push({ id, text, level });
    markdown.push(`${'#'.repeat(level)} ${inlineMarkdown(inner, options)}`);
    return `<h${level} id="${id}">${links(inner, options)}<a class="heading-anchor" href="#${id}" aria-label="${escape(`${labels.anchor}: ${text}`)}">#</a></h${level}>`;
  };
  const shortcode = (block: Block | undefined) => {
    if (!block || block.tag !== 'p') return undefined;
    const found = /^\[(\/?[a-z]+)(?::\s*([\s\S]*?))?\]$/.exec(block.html.trim());
    return found ? { name: found[1], rest: found[2] ?? '' } : undefined;
  };
  const list = (block: Block, className = '') => {
    const open = `<${block.tag}${className ? ` class="${className}"` : ''}>`;
    return `${open}${links(block.html, options)}</${block.tag}>`;
  };

  for (let index = 0; index < blocks.length; index++) {
    const block = blocks[index];
    const code = shortcode(block);
    words += wordsIn(textOf(block.html));

    if (block.tag === 'h2' || block.tag === 'h3') {
      html.push(heading(block.tag === 'h2' ? 2 : 3, block.html, true));
      continue;
    }

    if (block.tag === 'p' && /^\s*\|/.test(textOf(block.html)) && !code) {
      const rows: string[][] = [];
      while (index < blocks.length && blocks[index].tag === 'p' && /^\s*\|/.test(textOf(blocks[index].html))) {
        for (const line of blocks[index].html.split('<br>')) {
          const cells = tableCells(line);
          if (!cells.every((cell) => /^:?-{2,}:?$/.test(cell))) rows.push(cells);
        }
        index++;
      }
      index--;
      const caption = html.at(-1)?.startsWith('<!--caption:') ? html.pop()!.slice(12, -3) : '';
      const captionText = textOf(caption);
      const [head, ...body] = rows;
      const columns = Math.max(...rows.map((row) => row.length));
      const pad = (row: string[]) => Array.from({ length: columns }, (_, column) => row[column] ?? '');
      html.push(
        `<figure class="post-table"><div class="table-scroll" tabindex="0"${captionText ? ` role="region" aria-label="${escape(captionText)}"` : ''}><table>${caption ? `<caption>${links(caption, options)}</caption>` : ''}<thead><tr>${pad(head).map((cell) => `<th scope="col">${links(cell, options)}</th>`).join('')}</tr></thead><tbody>${body.map((row) => `<tr>${pad(row).map((cell, column) => (column === 0 ? `<th scope="row">${links(cell, options)}</th>` : `<td>${links(cell, options)}</td>`)).join('')}</tr>`).join('')}</tbody></table></div></figure>`,
      );
      const line = (row: string[]) => `| ${pad(row).map((cell) => inlineMarkdown(cell, options).replace(/\|/g, '/')).join(' | ')} |`;
      if (captionText) markdown.push(`**${captionText}**`);
      markdown.push([line(head), `| ${pad(head).map(() => '---').join(' | ')} |`, ...body.map(line)].join('\n'));
      words += rows.flat().reduce((sum, cell) => sum + wordsIn(textOf(cell)), 0);
      continue;
    }

    if (block.tag === 'blockquote') {
      html.push(`<blockquote>${links(block.html, options)}</blockquote>`);
      markdown.push(block.html.split(/<\/p>\s*<p>|<br>/).map((part) => `> ${inlineMarkdown(part.replace(/^<p>|<\/p>$/g, ''), options)}`).join('\n>\n'));
      continue;
    }

    if (block.tag === 'ul' || block.tag === 'ol') {
      html.push(list(block));
      const items = [...block.html.matchAll(/<li>([\s\S]*?)<\/li>/g)].map((item) => inlineMarkdown(item[1].replace(/<\/?p>/g, ' '), options));
      markdown.push(items.map((item, number) => `${block.tag === 'ol' ? `${number + 1}.` : '-'} ${item}`).join('\n'));
      continue;
    }

    if (!code) {
      html.push(`<p>${links(block.html, options)}</p>`);
      markdown.push(inlineMarkdown(block.html, options));
      continue;
    }

    const { name, rest } = code;
    if (name.startsWith('/')) continue;
    const next = blocks[index + 1];

    if (name === 'note' || name === 'tip' || name === 'warning') {
      const title = labels[name];
      const symbol = name === 'tip' ? 'idea-01' : name === 'warning' ? 'alert-02' : 'information-circle';
      html.push(`<aside class="callout callout-${name}" role="note"><p class="callout-title">${icon(symbol)}<span>${escape(title)}</span></p><p>${links(rest, options)}</p></aside>`);
      markdown.push(`> **${title}:** ${inlineMarkdown(rest, options)}`);
    } else if (name === 'takeaways' && next && (next.tag === 'ul' || next.tag === 'ol')) {
      const title = rest ? textOf(rest) : labels.takeaways;
      html.push(`<section class="takeaways" aria-labelledby="key-takeaways"><h2 id="key-takeaways">${escape(title)}</h2>${list(next)}</section>`);
      used.add('key-takeaways');
      markdown.push(`## ${title}`);
      markdown.push([...next.html.matchAll(/<li>([\s\S]*?)<\/li>/g)].map((item) => `- ${inlineMarkdown(item[1].replace(/<\/?p>/g, ' '), options)}`).join('\n'));
      words += wordsIn(textOf(next.html));
      index++;
    } else if (name === 'checklist' && next && (next.tag === 'ul' || next.tag === 'ol')) {
      html.push(list({ tag: 'ul', html: next.html }, 'checklist'));
      markdown.push([...next.html.matchAll(/<li>([\s\S]*?)<\/li>/g)].map((item) => `- [ ] ${inlineMarkdown(item[1].replace(/<\/?p>/g, ' '), options)}`).join('\n'));
      words += wordsIn(textOf(next.html));
      index++;
    } else if (name === 'table') {
      html.push(`<!--caption:${rest}-->`);
    } else if (name === 'image') {
      const [pid = '', alt = '', caption = ''] = fields(rest);
      const found = UUID.test(pid) ? options.image(pid) : undefined;
      if (found) {
        images.push(pid);
        html.push(
          `<figure class="post-figure"><img src="${found.src}" width="${found.width}" height="${found.height}" alt="${escape(decode(alt))}" loading="lazy" decoding="async">${caption ? `<figcaption>${links(caption, options)}</figcaption>` : ''}</figure>`,
        );
        markdown.push(`![${decode(alt).replace(/[[\]]/g, '')}](${new URL(found.src, options.origin).href})${caption ? `\n\n*${inlineMarkdown(caption, options)}*` : ''}`);
      }
    } else if (name === 'youtube') {
      const [id = '', title = '', transcript = '', uploadDate = ''] = fields(rest);
      if (VIDEO.test(id) && title) {
        const label = textOf(title);
        const spoken = textOf(transcript);
        videos.push({ id, title: label, description: spoken.slice(0, 300) || label, transcript: spoken, uploadDate: /^\d{4}-\d{2}-\d{2}$/.test(uploadDate) ? uploadDate : undefined });
        const watch = `https://www.youtube.com/watch?v=${id}`;
        html.push(
          `<figure class="post-video"><div class="video-frame"><iframe src="https://www.youtube-nocookie.com/embed/${id}" title="${escape(label)}" loading="lazy" referrerpolicy="strict-origin-when-cross-origin" allow="encrypted-media; picture-in-picture; fullscreen" allowfullscreen></iframe></div><figcaption>${escape(label)} <a href="${watch}" rel="noopener noreferrer">${escape(labels.watchOnYoutube)}</a></figcaption>${spoken ? `<details><summary>${escape(labels.transcript)}</summary><p>${escape(spoken)}</p></details>` : ''}</figure>`,
        );
        markdown.push(`**${label}** (${labels.watchOnYoutube}: ${watch})${spoken ? `\n\n${labels.transcript}: ${spoken}` : ''}`);
        words += wordsIn(spoken);
      }
    } else if (name === 'chart') {
      const [title = '', data = '', unit = ''] = fields(rest);
      const bars = data
        .split(/[;,]/)
        .flatMap((pair) => {
          const found = /^\s*(.+?)\s*=\s*(-?\d+(?:\.\d+)?)\s*$/.exec(decode(pair));
          return found ? [{ label: found[1], value: Number(found[2]) }] : [];
        })
        .slice(0, 12);
      if (title && bars.length) {
        chartCount++;
        const id = `chart-${chartCount}`;
        const max = Math.max(...bars.map((bar) => bar.value), 1);
        const rtl = options.dir === 'rtl';
        const width = 640;
        const row = 52;
        const room = 120;
        const rows = bars
          .map((bar, at) => {
            const length = Math.max(4, (Math.max(bar.value, 0) / max) * (width - room));
            const top = at * row;
            const x = rtl ? width - length : 0;
            const valueX = rtl ? width - length - 8 : length + 8;
            return `<text x="${rtl ? width : 0}" y="${top + 16}" text-anchor="${rtl ? 'end' : 'start'}">${escape(bar.label)}</text><rect class="chart-bar" x="${x}" y="${top + 24}" width="${length}" height="16" rx="8"/><text x="${valueX}" y="${top + 37}" text-anchor="${rtl ? 'end' : 'start'}" class="chart-value">${escape(number.format(bar.value))}${unit ? ` ${escape(unit)}` : ''}</text>`;
          })
          .join('');
        const summary = bars.map((bar) => `${bar.label}: ${number.format(bar.value)}${unit ? ` ${unit}` : ''}`).join('; ');
        html.push(
          `<figure class="post-chart"><figcaption id="${id}-title">${escape(title)}</figcaption><svg viewBox="0 0 ${width} ${bars.length * row}" role="img" aria-labelledby="${id}-title ${id}-desc"><desc id="${id}-desc">${escape(summary)}</desc>${rows}</svg><details open><summary>${escape(labels.chartData)}</summary><table><caption class="sr-only">${escape(title)}</caption><thead><tr><th scope="col">${escape(title)}</th><th scope="col">${escape(unit || '#')}</th></tr></thead><tbody>${bars.map((bar) => `<tr><th scope="row">${escape(bar.label)}</th><td>${escape(number.format(bar.value))}</td></tr>`).join('')}</tbody></table></details></figure>`,
        );
        markdown.push(`**${title}**\n\n| ${title} | ${unit || '#'} |\n| --- | --- |\n${bars.map((bar) => `| ${bar.label} | ${bar.value} |`).join('\n')}`);
      }
    } else if (name === 'code') {
      const lines: string[] = [];
      for (index++; index < blocks.length && shortcode(blocks[index])?.name !== '/code'; index++) {
        lines.push(decode(blocks[index].html.replace(/<br>/g, '\n').replace(/<[^>]*>/g, '')));
      }
      const source = lines.join('\n');
      const language = /^[a-z0-9+#-]{1,20}$/i.test(rest) ? rest : '';
      html.push(`<figure class="post-code"><div class="code-bar" dir="ltr"><span>${escape(language)}</span><button type="button" data-copy data-copied="${escape(labels.copied)}">${escape(labels.copy)}</button></div><pre tabindex="0" dir="ltr"><code${language ? ` class="language-${language}"` : ''}>${escape(source)}</code></pre></figure>`);
      markdown.push(`\`\`\`${language}\n${source}\n\`\`\``);
      words += wordsIn(source);
    } else if (name === 'cta') {
      const [target = '', title = '', text = '', button = ''] = fields(rest);
      if (PAGE.test(target) && title) {
        const label = button || labels.ctaButton;
        const address = options.localize(target);
        html.push(
          `<aside class="post-cta"><p class="cta-title">${escape(textOf(title))}</p>${text ? `<p>${links(text, options)}</p>` : ''}<a class="btn-primary" href="${escape(address)}">${escape(textOf(label))}</a></aside>`,
        );
        markdown.push(`**${textOf(title)}**${text ? ` ${inlineMarkdown(text, options)}` : ''} [${textOf(label)}](${new URL(address, options.origin).href})`);
      }
    } else if (name === 'faq') {
      const items: { question: string; id: string; answer: string[]; md: string[] }[] = [];
      for (index++; index < blocks.length; index++) {
        const current = blocks[index];
        const marker = shortcode(current);
        if (marker?.name === '/faq' || current.tag === 'h2') {
          if (current.tag === 'h2') index--;
          break;
        }
        words += wordsIn(textOf(current.html));
        if (current.tag === 'h3') {
          items.push({ question: textOf(current.html), id: idFor(textOf(current.html)), answer: [], md: [] });
        } else if (items.length) {
          const last = items[items.length - 1];
          last.answer.push(current.tag === 'p' ? `<p>${links(current.html, options)}</p>` : list(current));
          last.md.push(current.tag === 'p' ? inlineMarkdown(current.html, options) : [...current.html.matchAll(/<li>([\s\S]*?)<\/li>/g)].map((item) => `- ${inlineMarkdown(item[1].replace(/<\/?p>/g, ' '), options)}`).join('\n'));
        }
      }
      html.push(`<div class="post-faq">${items.map((item) => `<div class="faq-item"><h3 id="${item.id}">${escape(item.question)}<a class="heading-anchor" href="#${item.id}" aria-label="${escape(`${labels.anchor}: ${item.question}`)}">#</a></h3><div>${item.answer.join('')}</div></div>`).join('')}</div>`);
      for (const item of items) {
        markdown.push(`### ${item.question}`, item.md.join('\n\n'));
        questions.push({ question: item.question, answer: textOf(item.answer.join(' ')) });
      }
    } else {
      html.push(`<p>${links(block.html, options)}</p>`);
      markdown.push(inlineMarkdown(block.html, options));
    }
  }

  return { html: html.filter((part) => !part.startsWith('<!--caption:')).join('\n'), markdown: markdown.join('\n\n'), headings, questions: questions.filter((item) => item.answer), videos, images, words };
}

export const minutesToRead = (words: number) => Math.max(1, Math.round(words / 200));
