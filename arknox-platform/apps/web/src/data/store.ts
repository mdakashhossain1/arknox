// The store catalog, read from the API when the site is built (docs/specs/store.md, api.ts).
// With no API address the catalog is empty and the store page says products are coming.
// Pictures are copied into the build, so the site's content security policy stays
// `img-src 'self'`.

import { fromApi, listFromApi } from './api';
import { directionOf } from './blog';
import { editorHtml } from './content';

export type StoreProduct = {
  pid: string;
  slug: string;
  title: string;
  summary: string;
  description?: string;
  currency: string;
  price: number;
  gross: number;
  category?: { slug: string; name: string };
  images: string[];
  files: number;
  downloadLimit: number;
  downloadDays: number;
  updatedAt: string;
};

/** Where Buy goes: the panel puts the product in the cart. Missing, Buy is not shown. */
export const panelUrl = (() => {
  const value = (process.env.ARKNOX_PANEL_URL ?? '').replace(/\/+$/, '');
  return /^https?:\/\/[^\s<>"'`]+$/.test(value) ? value : undefined;
})();

const slugOk = (slug: unknown): slug is string => typeof slug === 'string' && /^[a-z0-9]+(-[a-z0-9]+)*$/.test(slug);
const imageOk = (path: unknown): path is string =>
  typeof path === 'string' && /^\/api\/v1\/store\/images\/[0-9a-f-]{36}$/.test(path);

function clean(item: StoreProduct): StoreProduct | undefined {
  if (!slugOk(item.slug) || typeof item.title !== 'string' || !Number.isInteger(item.gross)) return undefined;
  return {
    ...item,
    description: typeof item.description === 'string' ? editorHtml(item.description) : undefined,
    images: Array.isArray(item.images) ? item.images.filter(imageOk) : [],
  };
}

async function read(locale: string): Promise<StoreProduct[]> {
  const items = (await listFromApi(`/api/v1/store/products?lang=${locale}`)) as StoreProduct[];
  return items.flatMap((item) => clean(item) ?? []);
}

const catalogs = new Map<string, Promise<StoreProduct[]>>();

/** Products on sale in `locale`, read once per build and language. */
export const catalog = (locale: string) => {
  let found = catalogs.get(locale);
  if (!found) {
    found = read(locale);
    catalogs.set(locale, found);
  }
  return found;
};

/** One product with its description, in `locale`; undefined when it is gone. */
export const product = (locale: string, slug: string) =>
  fromApi(`/api/v1/store/products/${slug}?lang=${locale}`, async (response) => clean((await response.json()) as StoreProduct));

type Picture = { bytes: ArrayBuffer; type: string; file: string };
const pictures = new Map<string, Promise<Picture | undefined>>();

const fetchPicture = (pid: string) =>
  fromApi(`/api/v1/store/images/${pid}`, async (response): Promise<Picture | undefined> => {
    const type = response.headers.get('content-type') ?? '';
    const extension = { 'image/png': 'png', 'image/jpeg': 'jpg' }[type];
    return extension ? { bytes: await response.arrayBuffer(), type, file: `${pid}.${extension}` } : undefined;
  });

/** A product picture, read once per build: its bytes and the file name it is built under. */
export function picture(apiPath: string) {
  const pid = apiPath.split('/').at(-1)!;
  let found = pictures.get(pid);
  if (!found) {
    found = fetchPicture(pid);
    pictures.set(pid, found);
  }
  return found;
}

/** Where the built copies of a product's pictures are, leaving out any that are gone. */
export async function picturePaths(apiPaths: string[]) {
  const found = await Promise.all(apiPaths.map(picture));
  return found.flatMap((item) => (item ? [`/store/images/${item.file}`] : []));
}

/**
 * Money as the visitor's language writes it. In Arabic the currency's own sign or code is
 * isolated, so `US$` keeps its order beside the digits (the caller isolates the whole amount).
 */
export const money = (minor: number, currency: string, locale: string) => {
  const digits = new Intl.NumberFormat('en', { style: 'currency', currency }).resolvedOptions().maximumFractionDigits ?? 2;
  const format = new Intl.NumberFormat(locale, { style: 'currency', currency, trailingZeroDisplay: 'stripIfInteger' });
  const value = minor / 10 ** digits;
  if (directionOf(locale) !== 'rtl') return format.format(value);
  return format
    .formatToParts(value)
    .map((part) => (part.type === 'currency' ? `\u2068${part.value}\u2069` : part.value))
    .join('');
};
