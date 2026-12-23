import type { APIRoute } from 'astro';
import { catalog } from '../data/store';
import { localePath } from '../i18n';
import { locales } from '../paraglide/runtime';

// The store's pages, in every language: only products on sale are listed. Kept apart from
// sitemap.xml so the main sitemap can name it (see docs/specs/store.md).
export const GET: APIRoute = async ({ site }) => {
  const url = (path: string) => new URL(path, site).href;
  const alternates = (path: string) =>
    locales.map((locale) => `<xhtml:link rel="alternate" hreflang="${locale}" href="${url(localePath(path, locale))}"/>`).join('') +
    `<xhtml:link rel="alternate" hreflang="x-default" href="${url(path)}"/>`;
  const products = await catalog('en');
  const paths = ['/store', ...products.map((item) => `/store/${item.slug}`)];
  const lastmod = new Map(products.map((item) => [`/store/${item.slug}`, item.updatedAt.slice(0, 10)]));
  const urls = paths
    .flatMap((path) =>
      locales.map((locale) => {
        const modified = lastmod.get(path);
        return `<url><loc>${url(localePath(path, locale))}</loc>${modified ? `<lastmod>${modified}</lastmod>` : ''}${alternates(path)}</url>`;
      }),
    )
    .join('');
  return new Response(
    `<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">${urls}</urlset>`,
    { headers: { 'Content-Type': 'application/xml' } },
  );
};
