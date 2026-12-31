// A topic explained in several parts. The admin marks a post with the tag `series:<slug>`;
// the tag `pillar` on one of them makes it the topic's start page. Parts read in the order
// they were published. Posts without a series tag are untouched.
import type { Post } from './content';

const prefix = 'series:';

export const seriesPath = (slug: string) => `/blog/series/${slug}`;

export const seriesSlugOf = (post: Post) => {
  const tag = post.tags.find((item) => item.startsWith(prefix));
  const slug = tag?.slice(prefix.length).toLowerCase();
  return slug && /^[a-z0-9]+(-[a-z0-9]+)*$/.test(slug) ? slug : undefined;
};

/** Tags a reader sees: the series marker and `pillar` are for the site, not for display. */
export const visibleTags = (post: Post) => post.tags.filter((tag) => !tag.startsWith(prefix) && tag !== 'pillar');

export type Series = { slug: string; title: string; pillar?: Post; parts: Post[] };

export function seriesIn(posts: Post[]): Series[] {
  const groups = new Map<string, Post[]>();
  for (const post of posts) {
    const slug = seriesSlugOf(post);
    if (slug) groups.set(slug, [...(groups.get(slug) ?? []), post]);
  }
  return [...groups].map(([slug, items]) => {
    const parts = items.sort((a, b) => a.publishedAt.localeCompare(b.publishedAt));
    const pillar = parts.find((item) => item.tags.includes('pillar'));
    const first = pillar ?? parts[0];
    return { slug, title: first.title, pillar, parts };
  });
}

export const seriesOf = (posts: Post[], post: Post) => {
  const slug = seriesSlugOf(post);
  return slug ? seriesIn(posts).find((item) => item.slug === slug) : undefined;
};

/** The post before and after this one: in its series when it has one, otherwise by date. */
export function neighbours(posts: Post[], post: Post) {
  const list = seriesOf(posts, post)?.parts ?? [...posts].sort((a, b) => a.publishedAt.localeCompare(b.publishedAt));
  const at = list.findIndex((item) => item.slug === post.slug);
  return { previous: list[at - 1], next: list[at + 1] };
}
