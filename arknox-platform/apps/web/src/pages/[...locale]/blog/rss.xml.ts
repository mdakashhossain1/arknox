import type { APIRoute, GetStaticPaths } from 'astro';
import { postPath } from '../../../data/blog';
import { content } from '../../../data/content';
import { viewOf } from '../../../data/postPage';
import { localeParams, localePath } from '../../../i18n';
import { m } from '../../../paraglide/messages';
import { baseLocale } from '../../../paraglide/runtime';

export const getStaticPaths = (() => localeParams().map(({ locale, param }) => ({ params: { locale: param }, props: { locale } }))) satisfies GetStaticPaths;

const xml = (value: string) =>
  value.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&apos;');

/** The blog's newest 30 posts written in this language (in English: all of them). */
export const GET: APIRoute = async ({ props, site }) => {
  const locale = props.locale as string;
  const options = { locale: locale as 'en' };
  const posts = (await content(locale)).posts.filter((post) => post.lang === locale).slice(0, 30);
  const url = (path: string) => new URL(path, site).href;
  const views = await Promise.all(posts.map(viewOf));
  const items = posts
    .map((post, index) => {
      const link = url(localePath(postPath(post.slug), locale));
      return `<item><title>${xml(post.title)}</title><link>${xml(link)}</link><guid isPermaLink="true">${xml(link)}</guid><pubDate>${new Date(post.publishedAt).toUTCString()}</pubDate>${post.excerpt ? `<description>${xml(post.excerpt)}</description>` : ''}${post.category ? `<category>${xml(post.category.name)}</category>` : ''}<dc:creator>${xml(post.author)}</dc:creator><content:encoded>${xml(views[index].html.replace(/(href|src)="\//g, `$1="${url('/')}`))}</content:encoded></item>`;
    })
    .join('');
  const home = url(localePath('/blog', locale));
  const self = url(localePath('/blog/rss.xml', locale));
  const body = `<?xml version="1.0" encoding="UTF-8"?><rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:content="http://purl.org/rss/1.0/modules/content/"><channel><title>${xml(m.blog_rss_title({}, options))}</title><link>${xml(home)}</link><description>${xml(m.blog_description({}, options))}</description><language>${locale === baseLocale ? 'en' : locale}</language><atom:link href="${xml(self)}" rel="self" type="application/rss+xml"/>${posts[0] ? `<lastBuildDate>${new Date(posts[0].updatedAt).toUTCString()}</lastBuildDate>` : ''}${items}</channel></rss>`;
  return new Response(body, { headers: { 'Content-Type': 'application/rss+xml; charset=utf-8' } });
};
