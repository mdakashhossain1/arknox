// Website content written in the admin (blog, FAQ, testimonials, portfolio, banners), read
// from the Arknox API once per build (see api.ts). With no API address every list is empty
// and the pages show the text kept in this repository. Everything read is checked again
// here: only expected fields, safe links and editor markup reach a page.
import { fromApi, listFromApi } from './api';
import { imageIds, type InlineImage } from './postBody';
import { locales } from '../paraglide/runtime';

export type Locale = (typeof locales)[number];

export type Image = { src: string; pid: string; type: 'image/png' | 'image/jpeg' };

export type Category = { slug: string; lang: Locale; name: string };

export type Post = {
  slug: string;
  lang: Locale;
  languages: Locale[];
  title: string;
  excerpt: string;
  body: string;
  seoTitle: string;
  seoDescription: string;
  category?: Category;
  tags: string[];
  author: string;
  publishedAt: string;
  updatedAt: string;
  cover?: Image;
};

export type CategoryCount = Category & { posts: number };
export type Faq = { lang: Locale; question: string; answer: string };
export type FaqGroup = { lang: Locale; name: string; items: Faq[] };
export type Testimonial = { lang: Locale; name: string; role: string; quote: string; rating?: number; photo?: Image };
export type PortfolioItem = {
  slug: string;
  lang: Locale;
  languages: Locale[];
  title: string;
  description: string;
  client: string;
  link?: string;
  tags: string[];
  images: Image[];
  updatedAt: string;
};
export type Banner = { lang: Locale; title: string; text: string; linkLabel: string; link?: string; image?: Image; startsAt?: string; endsAt?: string };

export type Content = {
  posts: Post[];
  categories: CategoryCount[];
  faq: FaqGroup[];
  testimonials: Testimonial[];
  portfolio: PortfolioItem[];
  banners: Banner[];
};

const empty = (): Content => ({ posts: [], categories: [], faq: [], testimonials: [], portfolio: [], banners: [] });

const read = (path: string) => listFromApi(`/api/v1/content${path}`);

// Checks of what the API sent.
const text = (value: unknown, max = 100_000) => (typeof value === 'string' ? value.slice(0, max) : '');
const isLocale = (value: unknown): value is Locale => typeof value === 'string' && (locales as readonly string[]).includes(value);
const lang = (value: unknown): Locale => (isLocale(value) ? value : 'en');
const slug = (value: unknown) => (typeof value === 'string' && /^[a-z0-9]+(-[a-z0-9]+)*$/.test(value) && value.length <= 80 ? value : undefined);
const list = (value: unknown): unknown[] => (Array.isArray(value) ? value : []);
const record = (value: unknown): Record<string, unknown> => (value && typeof value === 'object' ? (value as Record<string, unknown>) : {});
const strings = (value: unknown) => list(value).flatMap((item) => (typeof item === 'string' && item.length <= 40 ? [item] : []));
const time = (value: unknown) => (typeof value === 'string' && !Number.isNaN(Date.parse(value)) ? value : undefined);

/** An https address with a host and nothing that could break out of an attribute. */
export const safeLink = (value: unknown) =>
  typeof value === 'string' && /^https:\/\/[^\s<>"'`\\/]+\.[^\s<>"'`\\]+$/.test(value) && value.length <= 300 ? value : undefined;
/** A page of this site, such as /contact, or an https address. */
const pageOrLink = (value: unknown) =>
  typeof value === 'string' && /^\/(?!\/)[A-Za-z0-9/_-]*$/.test(value) && value.length <= 300 ? value : safeLink(value);

const images = new Map<string, Image>();
// Pictures shown inside a post's text; their type and size are known once downloaded.
const inline = new Set<string>();
const sizes = new Map<string, { width: number; height: number }>();

function image(value: unknown): Image | undefined {
  const item = record(value);
  const pid = typeof item.pid === 'string' && /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/.test(item.pid) ? item.pid : undefined;
  const type = item.contentType === 'image/png' || item.contentType === 'image/jpeg' ? item.contentType : undefined;
  if (!pid || !type) return undefined;
  const found: Image = { pid, type, src: `/media/${pid}.${type === 'image/png' ? 'png' : 'jpg'}` };
  images.set(pid, found);
  return found;
}

const allowedTags = new Set(['p', 'br', 'h2', 'h3', 'strong', 'em', 'u', 'ul', 'ol', 'li', 'blockquote', 'a']);

/**
 * The API stores only the editor's own markup. This checks it again: any other tag or
 * attribute, a tag that never closes, or a link that is not http(s) or mailto, and the body
 * is shown as plain text.
 */
export function editorHtml(html: string): string {
  const escape = (value: string) => value.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  const tags = html.match(/<[^>]*>/g) ?? [];
  const closed = !html.replace(/<[^>]*>/g, '').includes('<');
  const fine = closed && tags.every((tag) => {
    const match = /^<\/?([a-z0-9]+)((?:\s+[a-z]+="[^"<>]*")*)\s*\/?>$/.exec(tag);
    if (!match || !allowedTags.has(match[1])) return false;
    const attributes = [...match[2].matchAll(/([a-z]+)="([^"]*)"/g)];
    if (match[1] !== 'a') return attributes.length === 0;
    return attributes.every(([, name, value]) =>
      name === 'href' ? /^(https?:\/\/|mailto:)[^\s"'<>`]+$/i.test(value.replace(/&amp;/g, '&')) : name === 'rel',
    );
  });
  if (fine) return html;
  const plain = html.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ').trim();
  return `<p>${escape(plain)}</p>`;
}

/** Words of a body for the search index and descriptions. */
export const plainText = (html: string) =>
  html
    .replace(/<[^>]*>/g, ' ')
    .replace(/&nbsp;/g, ' ')
    .replace(/&amp;/g, '&')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
    .replace(/\s+/g, ' ')
    .trim();

function category(value: unknown): Category | undefined {
  const item = record(value);
  const found = slug(item.slug);
  const name = text(item.name, 100);
  return found && name ? { slug: found, lang: lang(item.lang), name } : undefined;
}

function post(value: unknown): Post | undefined {
  const item = record(value);
  const found = slug(item.slug);
  const title = text(item.title, 150);
  const publishedAt = time(item.publishedAt);
  if (!found || !title || !publishedAt) return undefined;
  const languages = list(item.languages).filter(isLocale);
  const body = editorHtml(text(item.body));
  for (const pid of imageIds(body)) inline.add(pid);
  return {
    slug: found,
    lang: lang(item.lang),
    languages: languages.length ? languages : ['en'],
    title,
    excerpt: text(item.excerpt, 300),
    body,
    seoTitle: text(item.seoTitle, 70),
    seoDescription: text(item.seoDescription, 160),
    category: category(item.category),
    tags: strings(item.tags),
    author: text(item.author, 100),
    publishedAt,
    updatedAt: time(item.updatedAt) ?? publishedAt,
    cover: image(item.cover),
  };
}

async function posts(locale: Locale): Promise<Post[]> {
  const found: Post[] = [];
  for (let page = 1; page <= 40; page++) {
    let pages = 1;
    const items = await listFromApi(`/api/v1/content/posts?lang=${locale}&full=true&perPage=50&page=${page}`, (body) => {
      const answer = record(body);
      if (typeof answer.pages === 'number') pages = answer.pages;
      return answer.items;
    });
    found.push(...items.flatMap((item) => post(item) ?? []));
    if (page >= pages) break;
  }
  return found;
}

async function load(locale: Locale): Promise<Content> {
  const [postList, categories, faq, testimonials, portfolio, banners] = await Promise.all([
    posts(locale),
    read(`/categories?lang=${locale}`),
    read(`/faq?lang=${locale}`),
    read(`/testimonials?lang=${locale}`),
    read(`/portfolio?lang=${locale}`),
    read(`/banners?lang=${locale}`),
  ]);
  return {
    posts: postList,
    categories: categories.flatMap((value) => {
      const found = category(value);
      const posts = record(value).posts;
      return found && typeof posts === 'number' && posts > 0 ? [{ ...found, posts }] : [];
    }),
    faq: faq.flatMap((value) => {
      const group = record(value);
      const items = list(group.items).flatMap((value) => {
        const item = record(value);
        const question = text(item.question, 300);
        const answer = text(item.answer, 3000);
        return question && answer ? [{ lang: lang(item.lang), question, answer }] : [];
      });
      const name = text(group.name, 100);
      return name && items.length ? [{ lang: lang(group.lang), name, items }] : [];
    }),
    testimonials: testimonials.flatMap((value) => {
      const item = record(value);
      const name = text(item.name, 100);
      const quote = text(item.quote, 1000);
      const rating = typeof item.rating === 'number' && Number.isInteger(item.rating) && item.rating >= 1 && item.rating <= 5 ? item.rating : undefined;
      return name && quote ? [{ lang: lang(item.lang), name, role: text(item.role, 100), quote, rating, photo: image(item.photo) }] : [];
    }),
    portfolio: portfolio.flatMap((value) => {
      const item = record(value);
      const found = slug(item.slug);
      const title = text(item.title, 150);
      const pictures = list(item.images).flatMap((value) => image(value) ?? []);
      if (!found || !title || !pictures.length) return [];
      const languages = list(item.languages).filter(isLocale);
      return [{
        slug: found,
        lang: lang(item.lang),
        languages: languages.length ? languages : ['en'],
        title,
        description: text(item.description, 2000),
        client: text(item.client, 100),
        link: safeLink(item.link),
        tags: strings(item.tags),
        images: pictures,
        updatedAt: time(item.updatedAt) ?? new Date(0).toISOString(),
      }];
    }),
    banners: banners.flatMap((value) => {
      const item = record(value);
      const title = text(item.title, 100);
      return title
        ? [{ lang: lang(item.lang), title, text: text(item.text, 300), linkLabel: text(item.linkLabel, 40), link: pageOrLink(item.link), image: image(item.image), startsAt: time(item.startsAt), endsAt: time(item.endsAt) }]
        : [];
    }),
  };
}

let everything: Promise<Map<Locale, Content>> | undefined;

async function loadAll(): Promise<Map<Locale, Content>> {
  const all = new Map<Locale, Content>();
  for (const locale of locales) all.set(locale, await load(locale));
  await downloadImages();
  // An item whose image is gone is shown without it.
  const kept = (found?: Image) => (found && bytes.has(found.pid) ? found : undefined);
  for (const content of all.values()) {
    for (const item of content.posts) item.cover = kept(item.cover);
    for (const item of content.testimonials) item.photo = kept(item.photo);
    for (const item of content.banners) item.image = kept(item.image);
    content.portfolio = content.portfolio
      .map((item) => ({ ...item, images: item.images.filter((found) => kept(found)) }))
      .filter((item) => item.images.length);
  }
  return all;
}

/** The website content in `locale`, read once per build. */
export async function content(locale: string): Promise<Content> {
  everything ??= loadAll();
  return (await everything).get(isLocale(locale) ? locale : 'en') ?? empty();
}

// Images are copied into the built site under /media/, so pages never load them from the API.
const bytes = new Map<string, ArrayBuffer>();

/** Width and height of a PNG or JPEG, read from its first bytes. */
export function sizeOf(data: ArrayBuffer): { width: number; height: number } | undefined {
  const bytes = new Uint8Array(data);
  const view = new DataView(data);
  if (bytes.length > 24 && bytes[0] === 0x89 && bytes[1] === 0x50) return { width: view.getUint32(16), height: view.getUint32(20) };
  if (bytes[0] !== 0xff || bytes[1] !== 0xd8) return undefined;
  for (let at = 2; at + 9 < bytes.length; ) {
    if (bytes[at] !== 0xff) return undefined;
    const marker = bytes[at + 1];
    if (marker >= 0xc0 && marker <= 0xcf && ![0xc4, 0xc8, 0xcc].includes(marker)) return { height: view.getUint16(at + 5), width: view.getUint16(at + 7) };
    at += 2 + view.getUint16(at + 2);
  }
  return undefined;
}

async function downloadImages() {
  for (const pid of inline) if (!images.has(pid)) images.set(pid, { pid, type: 'image/jpeg', src: `/media/${pid}.jpg` });
  const queue = [...images.values()];
  const worker = async () => {
    for (let next = queue.shift(); next; next = queue.shift()) {
      const picture = next;
      const data = await fromApi(`/api/v1/content/images/${picture.pid}`, async (response) => {
        const type = response.headers.get('content-type');
        if (inline.has(picture.pid) && (type === 'image/png' || type === 'image/jpeg')) {
          picture.type = type;
          picture.src = `/media/${picture.pid}.${type === 'image/png' ? 'png' : 'jpg'}`;
        }
        return type === picture.type ? response.arrayBuffer() : undefined;
      });
      if (data) {
        bytes.set(picture.pid, data);
        const size = sizeOf(data);
        if (size) sizes.set(picture.pid, size);
      }
    }
  };
  await Promise.all(Array.from({ length: 4 }, worker));
}

/** A picture shown inside a post's text, once it is downloaded. */
export async function inlineImage(pid: string): Promise<InlineImage | undefined> {
  everything ??= loadAll();
  await everything;
  const found = images.get(pid);
  const size = sizes.get(pid);
  return found && size && bytes.has(pid) && inline.has(pid) ? { src: found.src, ...size } : undefined;
}

/** Every image the pages use, with its bytes, for /media/. */
export async function mediaFiles(): Promise<{ file: string; type: string; data: ArrayBuffer }[]> {
  everything ??= loadAll();
  await everything;
  return [...images.values()].flatMap((found) => {
    const data = bytes.get(found.pid);
    return data ? [{ file: found.src.slice('/media/'.length), type: found.type, data }] : [];
  });
}
