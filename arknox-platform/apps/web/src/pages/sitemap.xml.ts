import type { APIRoute } from 'astro';

const paths = [
  '/', '/about', '/services', '/contact', '/portfolio', '/certificate', '/faq', '/ceo',
  '/terms', '/privacy', '/project-terms', '/refund-cancellation-policy', '/return', '/shipping',
  '/assets/certificates/ARKNOX_QMS_iso.pdf',
];

export const GET: APIRoute = ({ site }) => {
  const urls = paths.map((path) => `<url><loc>${new URL(path, site).href}</loc></url>`).join('');
  return new Response(`<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">${urls}</urlset>`, {
    headers: { 'Content-Type': 'application/xml' },
  });
};
