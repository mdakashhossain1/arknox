import type { APIRoute } from 'astro';
import { localePath } from '../i18n';
import { locales } from '../paraglide/runtime';

const translated = ['/', '/about', '/services', '/contact', '/portfolio', '/certificate', '/faq', '/ceo'];
const englishOnly = ['/terms', '/privacy', '/project-terms', '/refund-cancellation-policy', '/return', '/shipping', '/assets/certificates/ARKNOX_QMS_iso.pdf'];

export const GET: APIRoute = ({ site }) => {
  const url = (path: string) => new URL(path, site).href;
  const alternate = (hreflang: string, path: string) => `<xhtml:link rel="alternate" hreflang="${hreflang}" href="${url(path)}"/>`;
  const alternates = (path: string) =>
    locales.map((locale) => alternate(locale, localePath(path, locale))).join('') + alternate('x-default', path);
  const urls = [
    ...translated.flatMap((path) => locales.map((locale) => `<url><loc>${url(localePath(path, locale))}</loc>${alternates(path)}</url>`)),
    ...englishOnly.map((path) => `<url><loc>${url(path)}</loc></url>`),
  ].join('');
  return new Response(`<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">${urls}</urlset>`, {
    headers: { 'Content-Type': 'application/xml' },
  });
};
