import { ArrowRight01Icon, Calendar03Icon, Clock01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

import { Badge } from "@/components/ui/badge";

interface BlogPost {
  title: string;
  excerpt?: string;
  href: string;
  cover?: string;
  category?: string;
  categoryLang?: string;
  date?: string;
  dateLabel?: string;
  readTime?: string;
  tags?: string[];
  price?: string;
  lang?: string;
  dir?: string;
}

interface Blog14Props {
  heading?: string;
  description?: string;
  listHeading?: string;
  posts: BlogPost[];
  feature?: boolean;
  level?: 2 | 3;
  className?: string;
}

const Cover = ({ post, className }: { post: BlogPost; className?: string }) => (
  <div className={cn("relative aspect-video overflow-hidden rounded-xl bg-surface", className)}>
    {post.cover ? (
      <img
        src={post.cover}
        alt=""
        width="640"
        height="360"
        loading="lazy"
        decoding="async"
        className="size-full object-cover transition-transform duration-500 group-hover:scale-105"
      />
    ) : (
      <span className="flex size-full items-center justify-center bg-tint font-display text-5xl text-primary" aria-hidden="true">
        {post.title.trim().charAt(0)}
      </span>
    )}
  </div>
);

const Meta = ({ post }: { post: BlogPost }) => post.date && post.dateLabel && post.readTime ? (
  <p className="flex flex-wrap items-center gap-x-4 gap-y-1 text-sm text-muted-foreground">
    <span className="inline-flex items-center gap-1.5">
      <HugeiconsIcon icon={Calendar03Icon} className="size-4" />
      <time dateTime={post.date}>{post.dateLabel}</time>
    </span>
    <span className="inline-flex items-center gap-1.5">
      <HugeiconsIcon icon={Clock01Icon} className="size-4" />
      {post.readTime}
    </span>
  </p>
) : post.tags?.length ? (
  <ul className="flex flex-wrap gap-2">
    {post.tags.map((tag) => (
      <li key={tag} className="rounded-full bg-surface px-3 py-1 text-xs font-medium text-muted-foreground">
        <bdi>{tag}</bdi>
      </li>
    ))}
  </ul>
) : null;

const Card = ({ post, Heading }: { post: BlogPost; Heading: "h2" | "h3" }) => (
  <article className="group relative flex flex-col gap-5" lang={post.lang} dir={post.dir}>
    <Cover post={post} />
    <div className="flex flex-col items-start gap-3">
      {post.category && (
        <Badge variant="outline" lang={post.categoryLang}>
          {post.category}
        </Badge>
      )}
      <Heading className="text-lg leading-snug font-semibold text-balance">
        <a href={post.href} className="after:absolute after:inset-0 hover:underline focus-visible:underline focus-visible:outline-none">
          {post.title}
        </a>
      </Heading>
      {post.excerpt && <p className="line-clamp-3 text-sm leading-relaxed text-pretty text-muted-foreground">{post.excerpt}</p>}
      <Meta post={post} />
      {post.price && <p className="text-lg font-semibold">{post.price}</p>}
    </div>
  </article>
);

const Blog14 = ({ heading, description, listHeading, posts, feature = true, level = 2, className }: Blog14Props) => {
  const lead = feature ? posts[0] : undefined;
  const list = feature ? posts.slice(1) : posts;
  const Item = level === 2 ? "h2" : "h3";

  return (
    <section className={cn("py-16 md:py-24", className)}>
      <div className="wrap">
        <div className="flex flex-col gap-12">
          {(heading || description) && (
            <header className="flex flex-col items-center gap-4 text-center">
              {heading && <h2 className="max-w-3xl text-3xl font-semibold tracking-tight text-balance md:text-4xl lg:text-5xl">{heading}</h2>}
              {description && <p className="max-w-2xl text-lg text-pretty text-muted-foreground md:text-xl">{description}</p>}
            </header>
          )}
          {lead && (
            <article className="group relative grid grid-cols-1 items-center gap-8 md:grid-cols-2 lg:gap-16" lang={lead.lang} dir={lead.dir}>
              <Cover post={lead} />
              <div className="flex flex-col items-start gap-3">
                {lead.category && (
                  <Badge variant="outline" lang={lead.categoryLang}>
                    {lead.category}
                  </Badge>
                )}
                <Item className="text-2xl leading-tight font-semibold tracking-tight text-balance md:text-3xl">
                  <a href={lead.href} className="after:absolute after:inset-0 hover:underline focus-visible:underline focus-visible:outline-none">
                    {lead.title}
                  </a>
                </Item>
                {lead.excerpt && <p className="text-base leading-relaxed text-pretty text-muted-foreground md:text-lg">{lead.excerpt}</p>}
                <Meta post={lead} />
                <span className="mt-2 inline-flex items-center gap-1.5 text-sm font-semibold text-primary" aria-hidden="true">
                  <HugeiconsIcon icon={ArrowRight01Icon} className="size-4 rtl:-scale-x-100" />
                </span>
              </div>
            </article>
          )}
          {list.length > 0 && (
            <div className="flex flex-col gap-8">
              {listHeading && <h3 className="text-xl font-semibold tracking-tight md:text-2xl">{listHeading}</h3>}
              <div className="grid grid-cols-1 gap-x-8 gap-y-12 sm:grid-cols-2 lg:grid-cols-3">
                {list.map((post) => (
                  <Card key={post.href} post={post} Heading={lead ? "h3" : Item} />
                ))}
              </div>
            </div>
          )}
        </div>
      </div>
    </section>
  );
};

export { Blog14 };
export type { BlogPost };
