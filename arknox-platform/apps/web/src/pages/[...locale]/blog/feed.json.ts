import type { APIRoute, GetStaticPaths } from 'astro';
import { content } from '../../../data/content';
import { viewOf } from '../../../data/postPage';
import { localeParams, localePath } from '../../../i18n';
import { m } from '../../../paraglide/messages';

export const getStaticPaths = (() => localeParams().map(({ locale, param }) => ({ params: { locale: param }, props: { locale } }))) satisfies GetStaticPaths;

export const GET: APIRoute = async ({ props, site }) => {
  const locale = props.locale as string;
  const options = { locale: locale as 'en' };
  const url = (path: string) => new URL(path, site).href;
  const posts = (await content(locale)).posts.filter((post) => post.lang === locale).slice(0, 30);
  const items = await Promise.all(
    posts.map(async (post) => {
      const view = await viewOf(post);
      return {
        id: view.url,
        url: view.url,
        title: post.title,
        summary: post.excerpt || undefined,
        content_html: view.html.replace(/(href|src)="\//g, `$1="${url('/')}`),
        content_text: view.text,
        date_published: post.publishedAt,
        date_modified: post.updatedAt,
        authors: [{ name: post.author }],
        tags: post.tags,
        language: post.lang,
        image: post.cover ? url(post.cover.src) : undefined,
      };
    }),
  );
  const feed = {
    version: 'https://jsonfeed.org/version/1.1',
    title: m.blog_rss_title({}, options),
    home_page_url: url(localePath('/blog', locale)),
    feed_url: url(localePath('/blog/feed.json', locale)),
    description: m.blog_description({}, options),
    language: locale,
    items,
  };
  return new Response(JSON.stringify(feed), { headers: { 'Content-Type': 'application/feed+json; charset=utf-8' } });
};
