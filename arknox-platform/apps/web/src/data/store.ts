// The store catalog, read from the API when the site is built (docs/specs/store.md). With no
// API address, or when the API cannot be reached, the catalog is empty and the store page
// says products are coming, so a build never fails on it. Pictures are copied into the
// build, so the site's content security policy stays `img-src 'self'`.

import { directionOf } from './blog';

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

const api = () => {
  const value = (process.env.ARKNOX_API_URL ?? '').replace(/\/+$/, '');
  return /^https?:\/\//.test(value) ? value : undefined;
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
  return { ...item, images: Array.isArray(item.images) ? item.images.filter(imageOk) : [] };
}

async function read(locale: string, slug?: string): Promise<StoreProduct[]> {
  const base = api();
  if (!base) return [];
  try {
    const path = slug ? `/api/v1/store/products/${slug}` : '/api/v1/store/products';
    const response = await fetch(`${base}${path}?lang=${locale}`, { signal: AbortSignal.timeout(8000) });
    if (!response.ok) return [];
    const body = (await response.json()) as StoreProduct | StoreProduct[];
    return (Array.isArray(body) ? body : [body]).flatMap((item) => clean(item) ?? []);
  } catch {
    return [];
  }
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

/** One product with its description, in `locale`. */
export const product = async (locale: string, slug: string) => (await read(locale, slug))[0];

type Picture = { bytes: ArrayBuffer; type: string; file: string };
const pictures = new Map<string, Promise<Picture | undefined>>();

async function fetchPicture(pid: string): Promise<Picture | undefined> {
  const base = api();
  if (!base) return undefined;
  try {
    const response = await fetch(`${base}/api/v1/store/images/${pid}`, { signal: AbortSignal.timeout(8000) });
    const type = response.headers.get('content-type') ?? '';
    const extension = { 'image/png': 'png', 'image/jpeg': 'jpg' }[type];
    if (!response.ok || !extension) return undefined;
    return { bytes: await response.arrayBuffer(), type, file: `${pid}.${extension}` };
  } catch {
    return undefined;
  }
}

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

/** Where the built copies of a product's pictures are, leaving out any that could not be read. */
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
