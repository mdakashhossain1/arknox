import type { APIRoute } from 'astro';
import { categoryPath, postPath } from '../data/blog';
import { content } from '../data/content';
import { localePath } from '../i18n';
import { baseLocale, locales } from '../paraglide/runtime';

const translated = ['/', '/about', '/services', '/contact', '/portfolio', '/certificate', '/faq', '/ceo'];
const englishOnly = ['/terms', '/privacy', '/project-terms', '/refund-cancellation-policy', '/return', '/shipping', '/assets/certificates/ARKNOX_QMS_iso.pdf'];

const xml = (value: string) => value.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

// Only published content is listed: the API gives the website nothing else. A post or
// portfolio item is listed in each language it is written in; its other language pages
// point their canonical at the English one.
export const GET: APIRoute = async ({ site }) => {
  const url = (path: string) => xml(new URL(path, site).href);
  const alternate = (hreflang: string, path: string) => `<xhtml:link rel="alternate" hreflang="${hreflang}" href="${url(path)}"/>`;
  const entry = (path: string, languages: readonly string[], lastmod?: string) =>
    locales
      .filter((locale) => languages.includes(locale))
      .map((locale) => {
        const others = languages.length > 1 ? locales.filter((item) => languages.includes(item)).map((item) => alternate(item, localePath(path, item))).join('') + alternate('x-default', localePath(path, baseLocale)) : '';
        return `<url><loc>${url(localePath(path, locale))}</loc>${lastmod ? `<lastmod>${lastmod}</lastmod>` : ''}${others}</url>`;
      })
      .join('');
  const { posts, portfolio, categories, testimonials } = await content(baseLocale);
  const pages = [...translated, ...(posts.length ? ['/blog'] : []), ...(testimonials.length ? ['/testimonials'] : [])];
  const urls = [
    ...pages.map((path) => entry(path, locales)),
    ...categories.map((category) => entry(categoryPath(category.slug), locales)),
    ...posts.map((post) => entry(postPath(post.slug), post.languages, post.updatedAt.slice(0, 10))),
    ...portfolio.map((item) => entry(`/portfolio/${item.slug}`, item.languages, item.updatedAt.slice(0, 10))),
    ...englishOnly.map((path) => `<url><loc>${url(path)}</loc></url>`),
  ].join('');
  return new Response(`<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">${urls}</urlset>`, {
    headers: { 'Content-Type': 'application/xml' },
  });
};
