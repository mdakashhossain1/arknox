// Extra facts about a post's author, matched by the name written in the admin. Add an entry
// only with facts the author has confirmed: it is shown in the author box and in the page's
// structured data.
export type Author = { role?: string; bio?: string; url?: string; sameAs?: string[] };

export const authors: Record<string, Author> = {};
