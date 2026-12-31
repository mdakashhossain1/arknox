import { localePath } from '../i18n';
import { m } from '../paraglide/messages';
import { site } from './site';

export const legalVersion = '1.0';

/** Facts the owner still has to give. A value left undefined shows the "to be published" text on the page. */
export const legalFacts = {
  legalName: undefined as string | undefined,
  registeredAddress: undefined as string | undefined,
  courtCity: undefined as string | undefined,
  grievanceOfficerName: undefined as string | undefined,
  grievanceOfficerRole: undefined as string | undefined,
};

export const legalDocs = [
  { slug: 'privacy', title: m.legal_privacy },
  { slug: 'terms', title: m.legal_terms },
  { slug: 'payment-billing-terms', title: m.legal_payment },
  { slug: 'refund-cancellation-policy', title: m.legal_refund },
  { slug: 'acceptable-use', title: m.legal_acceptable_use },
  { slug: 'cookies', title: m.legal_cookies },
  { slug: 'data-deletion', title: m.legal_data_deletion },
  { slug: 'project-terms', title: m.legal_project_terms },
  { slug: 'return', title: m.legal_return },
  { slug: 'shipping', title: m.legal_shipping },
] as const;

export const legalDoc = (slug: string) => legalDocs.find((doc) => doc.slug === slug);

const values = (): Record<string, string> => ({
  SUPPORT_EMAIL: site.email,
  SUPPORT_PHONE: site.phone,
  LEGAL_NAME: legalFacts.legalName ?? 'Arknox',
  REGISTERED_ADDRESS: legalFacts.registeredAddress ?? m.legal_country_only(),
  COURT_CITY: legalFacts.courtCity ?? m.legal_pending(),
  GRIEVANCE_OFFICER_NAME: legalFacts.grievanceOfficerName ?? m.legal_pending(),
  GRIEVANCE_OFFICER_ROLE: legalFacts.grievanceOfficerRole ?? m.legal_pending(),
});

/** Fills the `{{NAME}}` keys of a legal text and points its site links at the reader's language. */
export function fillLegal(body: string) {
  const known = values();
  return body
    .replace(/\{\{(\w+)\}\}/g, (match, key: string) => known[key] ?? match)
    .replace(/href="(\/[a-z-]*)"/g, (_, path: string) => `href="${localePath(path)}"`);
}

export const tableOfContents = (body: string) =>
  [...body.matchAll(/<h2 id="([\w-]+)">(.*?)<\/h2>/g)].map((match) => ({ id: match[1], text: match[2].replace(/<[^>]+>/g, '') }));
