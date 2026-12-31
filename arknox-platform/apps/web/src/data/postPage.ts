// Everything a post is shown with, worked out once per post and language: the rendered body,
// its contents list, reading time and the Markdown twin. Pages, feeds and llms.txt share it.
import { m } from '../paraglide/messages';
import { localePath } from '../i18n';
import { directionOf, postPath, readableDate } from './blog';
import { inlineImage, type Post } from './content';
import { imageIds, minutesToRead, renderPost, textOf, type InlineImage, type Rendered } from './postBody';

export type PostView = Rendered & {
  minutes: number;
  /** The post's own address, in the language it is written in. */
  url: string;
  text: string;
  document: string;
};

const origin = 'https://arknox.in/';
const cache = new Map<string, Promise<PostView>>();

async function build(post: Post): Promise<PostView> {
  const options = { locale: post.lang };
  const pictures = new Map<string, InlineImage>();
  for (const pid of imageIds(post.body)) {
    const found = await inlineImage(pid);
    if (found) pictures.set(pid, found);
  }
  const rendered = renderPost(post.body, {
    lang: post.lang,
    dir: directionOf(post.lang),
    origin,
    localize: (path) => localePath(path, post.lang),
    image: (pid) => pictures.get(pid),
    labels: {
      note: m.blog_note({}, options),
      tip: m.blog_tip({}, options),
      warning: m.blog_warning({}, options),
      takeaways: m.blog_takeaways({}, options),
      transcript: m.blog_transcript({}, options),
      watchOnYoutube: m.blog_watch_youtube({}, options),
      anchor: m.blog_anchor({}, options),
      chartData: m.blog_chart_data({}, options),
      ctaButton: m.blog_cta_button({}, options),
      copy: m.blog_copy({}, options),
      copied: m.blog_copied({}, options),
    },
  });
  const url = new URL(localePath(postPath(post.slug), post.lang), origin).href;
  const minutes = minutesToRead(rendered.words);
  const facts = [
    post.excerpt && `> ${post.excerpt}`,
    `- ${m.blog_by({}, options)}: ${post.author}`,
    post.category && `- ${m.nav_blog({}, options)}: ${post.category.name}`,
    `- ${readableDate(post.publishedAt, post.lang)}${post.updatedAt.slice(0, 10) !== post.publishedAt.slice(0, 10) ? ` (${m.blog_updated({ date: readableDate(post.updatedAt, post.lang) }, options)})` : ''}`,
    `- ${m.blog_reading_time({ minutes }, options)}`,
    `- ${url}`,
  ].filter(Boolean);
  const document = [`# ${post.title}`, facts.join('\n'), rendered.markdown, `---\n${url}`].join('\n\n');
  return { ...rendered, minutes, url, text: textOf(rendered.html), document };
}

export function viewOf(post: Post): Promise<PostView> {
  const key = `${post.lang}/${post.slug}`;
  let found = cache.get(key);
  if (!found) {
    found = build(post);
    cache.set(key, found);
  }
  return found;
}
