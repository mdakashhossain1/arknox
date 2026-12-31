import { directionOf, postPath, readableDate } from './blog';
import type { Post } from './content';
import { localePath } from '../i18n';
import type { BlogPost } from '../components/blog14';
import { m } from '../paraglide/messages';
import { getLocale } from '../paraglide/runtime';

export const blogCards = (posts: Post[]): BlogPost[] => {
  const locale = getLocale();
  const numbers = new Intl.NumberFormat(locale);
  return posts.map((post) => {
    const minutes = Math.max(1, Math.round(post.body.replace(/<[^>]*>/g, ' ').split(/\s+/).filter(Boolean).length / 200));
    const other = post.lang !== locale;
    return {
      title: post.title,
      excerpt: post.excerpt || undefined,
      href: localePath(postPath(post.slug)),
      cover: post.cover?.src,
      category: post.category?.name,
      categoryLang: post.category?.lang,
      date: post.publishedAt,
      dateLabel: readableDate(post.publishedAt, locale),
      readTime: m.blog_reading_time({ minutes: numbers.format(minutes) }),
      lang: other ? post.lang : undefined,
      dir: other ? directionOf(post.lang) : undefined,
    };
  });
};
