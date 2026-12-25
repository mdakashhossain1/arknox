import type { APIRoute } from 'astro';
import { company } from '../data/company';
import { content } from '../data/content';
import { docPages, pageDoc } from '../data/pageDocs';
import { viewOf } from '../data/postPage';

export const GET: APIRoute = async () => {
  const parts = [`# ${company.name}: full text for AI tools`, `Source: ${company.url}`];
  for (const page of docPages) parts.push(`---\n\n${pageDoc(page, 'en')}`);
  for (const post of (await content('en')).posts.filter((item) => item.lang === 'en')) parts.push(`---\n\n${(await viewOf(post)).document}`);
  return new Response(`${parts.join('\n\n')}\n`, { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
};
