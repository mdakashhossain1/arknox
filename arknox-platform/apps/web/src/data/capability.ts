// What the capability statement needs from the owner. Leave a value empty and its row is not
// printed; nothing here is invented. The statement is kept out of search results and the
// sitemap until `capabilityReady` is true.
export const capability = {
  /** The GST number, printed on the statement only: the website never shows it elsewhere. */
  gstin: undefined as string | undefined,
  /** The seller id on the Government e-Marketplace, once registered. */
  gemSellerId: undefined as string | undefined,
  /** Support response times the owner commits to, for example "next business day". */
  supportResponse: undefined as string | undefined,
  /** Delivered work the owner has the client's permission to name. */
  pastPerformance: [] as { client: string; work: string; year: string }[],
};

export const capabilityReady = Boolean(capability.gstin && capability.supportResponse && capability.pastPerformance.length);

export const stack = ['PHP', 'Laravel', 'Node.js', 'Express', 'Python', 'Rust', 'REST APIs', 'MySQL', 'PostgreSQL', 'SQLite', 'Redis', 'JavaScript', 'TypeScript', 'React', 'Next.js', 'Tailwind CSS', 'Kotlin', 'Flutter', 'Linux VPS', 'Docker', 'Cloudflare R2'];
