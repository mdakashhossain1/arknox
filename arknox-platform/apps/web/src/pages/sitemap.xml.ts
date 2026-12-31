import type { APIRoute } from 'astro';
import { capabilityReady } from '../data/capability';
import { categoryPath, postPath } from '../data/blog';
import { content, inlineImage } from '../data/content';
import { imageIds } from '../data/postBody';
import { landingLive, landingPages } from '../data/landing';
import { seriesIn, seriesPath } from '../data/series';
import { localePath } from '../i18n';
import { baseLocale, locales } from '../paraglide/runtime';

const translated = ['/', '/about', '/services', '/contact', '/portfolio', '/certificate', '/leadership', '/enterprise-and-government', '/faq', '/payment-billing-terms', '/acceptable-use', '/cookies', '/data-deletion'];
const englishOnly = ['/terms', '/privacy', '/project-terms', '/refund-cancellation-policy', '/return', '/shipping', '/assets/certificates/ARKNOX_QMS_iso.pdf'];

const xml = (value: string) => value.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

// Only published content is listed: the API gives the website nothing else. A post or
// portfolio item is listed in each language it is written in; its other language pages
// point their canonical at the English one.
export const GET: APIRoute = async ({ site }) => {
  const url = (path: string) => xml(new URL(path, site).href);
  const alternate = (hreflang: string, path: string) => `<xhtml:link rel="alternate" hreflang="${hreflang}" href="${url(path)}"/>`;
  const entry = (path: string, languages: readonly string[], lastmod?: string, pictures: string[] = []) =>
    locales
      .filter((locale) => languages.includes(locale))
      .map((locale) => {
        const others = languages.length > 1 ? locales.filter((item) => languages.includes(item)).map((item) => alternate(item, localePath(path, item))).join('') + alternate('x-default', localePath(path, baseLocale)) : '';
        return `<url><loc>${url(localePath(path, locale))}</loc>${lastmod ? `<lastmod>${lastmod}</lastmod>` : ''}${others}${pictures.map((src) => `<image:image><image:loc>${url(src)}</image:loc></image:image>`).join('')}</url>`;
      })
      .join('');
  const { posts, portfolio, categories } = await content(baseLocale);
  const pages = [...translated, ...(capabilityReady ? ['/capability-statement'] : []), ...(landingLive ? landingPages : []), ...(posts.length ? ['/blog'] : [])];
  const postPictures = async (post: (typeof posts)[number]) => [
    ...(post.cover ? [post.cover.src] : []),
    ...(await Promise.all(imageIds(post.body).map(inlineImage))).flatMap((found) => (found ? [found.src] : [])),
  ];
  const postEntries = await Promise.all(posts.map(async (post) => entry(postPath(post.slug), post.languages, post.updatedAt.slice(0, 10), await postPictures(post))));
  const urls = [
    ...pages.map((path) => entry(path, locales)),
    ...categories.map((category) => entry(categoryPath(category.slug), locales)),
    ...seriesIn(posts).map((series) => entry(seriesPath(series.slug), locales.filter((locale) => series.parts.every((part) => part.languages.includes(locale))))),
    ...postEntries,
    ...portfolio.map((item) => entry(`/portfolio/${item.slug}`, item.languages, item.updatedAt.slice(0, 10), item.images.map((found) => found.src))),
    ...englishOnly.map((path) => `<url><loc>${url(path)}</loc></url>`),
  ].join('');
  return new Response(`<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">${urls}</urlset>`, {
    headers: { 'Content-Type': 'application/xml' },
  });
};
