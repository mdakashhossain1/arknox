import type { APIRoute } from 'astro';
import { postPath } from '../data/blog';
import { company, englishServices, monthYear } from '../data/company';
import { documentDate, documentList } from '../data/documents';
import { content } from '../data/content';
import { docPages, docPath, type DocPage } from '../data/pageDocs';
import { site } from '../data/site';
import { localePath } from '../i18n';
import { m } from '../paraglide/messages';
import { baseLocale, locales } from '../paraglide/runtime';

const english = { locale: 'en' } as const;
const pages: Record<DocPage, { path: string; title: string; text: string }> = {
  index: { path: '/', title: 'Home', text: m.home_lead({}, english) },
  about: { path: '/about', title: 'About', text: m.about_lead({}, english) },
  services: { path: '/services', title: 'Services', text: m.services_lead({}, english) },
  contact: { path: '/contact', title: 'Contact', text: `Phone ${site.phone}, email ${site.email}, WhatsApp, office address.` },
  certificate: { path: '/certificate', title: 'Certificates', text: m.certificate_description({}, english) },
  ceo: { path: '/ceo', title: 'Founder', text: m.ceo_description({}, english) },
};

export const GET: APIRoute = async ({ site: origin }) => {
  const url = (path: string) => new URL(path, origin).href;
  const lines = [`# ${company.name}`, '', `> ${m.home_description({}, english)}`, ''];
  lines.push(
    `${company.name} (${company.brand}) builds websites, mobile apps and desktop software for businesses. Contact: ${site.email}, ${site.phone}. Office: ${site.address.join(', ')}.`,
    '',
    `Operating since ${monthYear(company.foundingDate!, 'en')} (see the trademark document below).`,
    '',
    'The website is available in English (https://arknox.in), Hindi (/hi) and Arabic (/ar). English is the authoritative version of legal text.',
    '',
    '## Key pages',
  );
  for (const locale of locales) {
    for (const page of docPages) {
      const item = pages[page];
      lines.push(`- [${item.title}${locale === baseLocale ? '' : ` (${locale})`}](${url(localePath(docPath(page), locale))}): ${locale === baseLocale ? item.text : item.title}`);
    }
  }
  lines.push('', '## Verifiable documents (redacted copies, with the official place to check each)');
  for (const item of documentList) {
    lines.push(`- [${item.english.title}](${url(item.file)})${item.number ? `: number ${item.number}` : ''}, ${item.date.label({}, english)} ${documentDate(item.date.iso, 'en')}${item.validUntil ? `, valid until ${documentDate(item.validUntil, 'en')}` : ''}, issuer ${item.english.issuer}. Verify: ${item.verify}`);
  }
  lines.push('', '## Services');
  for (const service of englishServices()) lines.push(`- ${service.name}: ${service.text}`);
  lines.push('', '## Blog');
  for (const locale of locales) {
    for (const post of (await content(locale)).posts.filter((item) => item.lang === locale)) {
      lines.push(`- [${post.title}](${url(`${localePath(postPath(post.slug), locale)}.md`)}): ${post.excerpt || post.title} (${locale}, ${post.publishedAt.slice(0, 10)})`);
    }
  }
  lines.push(
    '',
    '## Machine-readable',
    `- [Sitemap](${url('/sitemap.xml')})`,
    `- [Blog RSS](${url('/blog/rss.xml')})`,
    `- [Blog JSON Feed](${url('/blog/feed.json')})`,
    `- [Full text of the key pages and every English post](${url('/llms-full.txt')})`,
    '',
  );
  return new Response(lines.join('\n'), { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
};
