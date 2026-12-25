import type { APIRoute, GetStaticPaths } from 'astro';
import { content, type Post } from '../../../../data/content';
import { viewOf } from '../../../../data/postPage';
import { localeParams } from '../../../../i18n';

export const getStaticPaths = (async () => {
  const paths = [];
  for (const { locale, param } of localeParams()) {
    for (const post of (await content(locale)).posts) if (post.lang === locale) paths.push({ params: { locale: param, slug: post.slug }, props: { post } });
  }
  return paths;
}) satisfies GetStaticPaths;

export const GET: APIRoute = async ({ props }) => {
  const view = await viewOf((props as { post: Post }).post);
  return new Response(view.document, { headers: { 'Content-Type': 'text/markdown; charset=utf-8' } });
};
