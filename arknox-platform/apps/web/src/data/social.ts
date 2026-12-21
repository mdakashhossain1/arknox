import { site } from './site';

/** A social link in the footer: its name, the icon drawn for it and where it goes. */
export type SocialLink = { label: string; icon: string; href: string };

const platforms: Record<string, { label: string; icon: string }> = {
  facebook: { label: 'Facebook', icon: 'facebook-logo' },
  instagram: { label: 'Instagram', icon: 'instagram-logo' },
  x: { label: 'X', icon: 'x-logo' },
  linkedin: { label: 'LinkedIn', icon: 'linkedin-logo' },
  youtube: { label: 'YouTube', icon: 'youtube-logo' },
  github: { label: 'GitHub', icon: 'github-logo' },
  whatsapp: { label: 'WhatsApp', icon: 'whatsapp-logo' },
};

const fallback: SocialLink[] = site.social.map((item) => ({ ...item }));

/** An https address with a host and nothing that could break out of the attribute. */
const safe = (url: string) => /^https:\/\/[^\s<>"'`]+\.[^\s<>"'`]+$/.test(url) && url.length <= 300;

async function read(): Promise<SocialLink[]> {
  // Read when the site is built. With no API address, or when the API cannot be reached,
  // the links kept in site.ts are shown, so a build never fails on it.
  const api = (process.env.ARKNOX_API_URL ?? '').replace(/\/+$/, '');
  if (!/^https?:\/\//.test(api)) return fallback;
  try {
    const response = await fetch(`${api}/api/v1/platform`, { signal: AbortSignal.timeout(5000) });
    if (!response.ok) return fallback;
    const status = (await response.json()) as { links?: { platform?: unknown; url?: unknown }[] };
    if (!Array.isArray(status.links)) return fallback;
    return status.links.flatMap((link) => {
      const known = typeof link.platform === 'string' ? platforms[link.platform] : undefined;
      return known && typeof link.url === 'string' && safe(link.url) ? [{ ...known, href: link.url }] : [];
    });
  } catch {
    return fallback;
  }
}

let links: Promise<SocialLink[]> | undefined;

/** The footer's social links, read once per build. */
export const socialLinks = () => (links ??= read());
