// Addresses and dates of the blog. The addresses are the old site's, so their search
// ranking carries over: /blog, /blog/page/2, /blog/post/<slug>, /blog/category/<slug>.
import type { Post } from './content';

export const PER_PAGE = 10;

export const postPath = (slug: string) => `/blog/post/${slug}`;
export const blogPath = (page = 1) => (page > 1 ? `/blog/page/${page}` : '/blog');
export const categoryPath = (slug: string, page = 1) => (page > 1 ? `/blog/category/${slug}/page/${page}` : `/blog/category/${slug}`);

export const pageCount = (posts: Post[]) => Math.max(1, Math.ceil(posts.length / PER_PAGE));
export const pageOf = (posts: Post[], page: number) => posts.slice((page - 1) * PER_PAGE, page * PER_PAGE);

/** A date as people read it in `locale`, the same everywhere in the world. */
export const readableDate = (iso: string, locale: string) =>
  new Intl.DateTimeFormat(locale, { dateStyle: 'long', timeZone: 'UTC' }).format(new Date(iso));

/** The text direction of content written in `lang`. */
export const directionOf = (lang: string) => (lang === 'ar' ? 'rtl' : 'ltr');
