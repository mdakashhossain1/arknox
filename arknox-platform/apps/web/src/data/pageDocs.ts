// Plain Markdown versions of the website's key pages, for readers and AI tools that do not
// run a browser. They are built from the same messages and facts as the pages themselves.
import { m } from '../paraglide/messages';
import { company, monthYear } from './company';
import { documentDate, documents, type DocumentId } from './documents';
import { services } from './services';
import { site } from './site';

export const docPages = ['index', 'about', 'services', 'contact', 'certificate', 'ceo'] as const;
export type DocPage = (typeof docPages)[number];

const absolute = (path: string) => new URL(path, `${company.url}/`).href;
const mark = (id: DocumentId, ids: readonly DocumentId[]) => `[^${ids.indexOf(id) + 1}]`;
const footnotes = (ids: readonly DocumentId[], locale: string) =>
  ids
    .map((id, index) => {
      const item = documents[id];
      const options = { locale: locale as 'en' };
      return `[^${index + 1}]: [${item.title({}, options)}](${absolute(item.file)})${item.number ? `, ${m.doc_label_number({}, options)} ${item.number}` : ''}, ${item.date.label({}, options)} ${documentDate(item.date.iso, locale)}. [${m.doc_verify({}, options)}](${item.verify})`;
    })
    .join('\n');

export const docPath = (page: DocPage) => (page === 'index' ? '/index.md' : `/${page}.md`);

export function pageDoc(page: DocPage, locale: string): string {
  const options = { locale: locale as 'en' };
  const proofs = ['trademark', 'iso', 'udyam', 'gst'] as const;
  const homeProofs = ['gst', 'udyam', 'iso'] as const;
  const list = (items: string[]) => items.map((item) => `- ${item}`).join('\n');
  switch (page) {
    case 'index':
      return [
        `# ${m.home_heading({}, options)}`,
        m.home_lead({}, options),
        `## ${m.home_build({}, options)}`,
        list(services.map((item) => `**${item.title({}, options)}**: ${item.summary({}, options)}`)),
        `## ${m.home_certified({}, options)}`,
        `${m.home_certified_text({}, options)}${homeProofs.map((id) => mark(id, homeProofs)).join('')}`,
        footnotes(homeProofs, locale),
      ].join('\n\n');
    case 'about':
      return [
        `# ${m.about_heading({}, options)}`,
        m.about_lead({}, options),
        ...[
          [m.about_mission, m.about_mission_text],
          [m.about_vision, m.about_vision_text],
          [m.about_expertise, m.about_expertise_text],
          [m.about_why, m.about_why_text],
        ].map(([title, text]) => `## ${title({}, options)}\n\n${text({}, options)}`),
        `## ${m.about_facts({}, options)}`,
        list([
          `${m.fact_name({}, options)}: ${company.name}`,
          `${m.fact_since({}, options)}: ${monthYear(company.foundingDate!, locale)}${mark('trademark', proofs)}`,
          `${m.fact_services({}, options)}: ${services.map((item) => item.title({}, options)).join(', ')}`,
          `${m.fact_location({}, options)}: ${site.address.join(', ')}`,
          `${m.fact_contact({}, options)}: ${site.email}, ${site.phone}`,
          `${m.fact_leader({}, options)}: ${company.founder.name}, ${m.ceo_role({}, options)}`,
        ]),
        `## ${m.about_trust({}, options)}`,
        list(proofs.map((id) => `${documents[id].title({}, options)}${mark(id, proofs)}`)),
        footnotes(proofs, locale),
      ].join('\n\n');
    case 'services':
      return [
        `# ${m.services_heading({}, options)}`,
        m.services_lead({}, options),
        ...services.map((item) => {
          const extra = 'stack' in item ? `\n\n- ${m.services_platforms({}, options)}: ${item.platforms!.join(', ')}\n- ${m.services_stack({}, options)}: ${item.stack!.join(', ')}` : '';
          return `## ${item.title({}, options)}\n\n${item.summary({}, options)}${extra}`;
        }),
        `## ${m.services_faq_heading({}, options)}`,
        ...[
          [m.services_faq_1_q, m.services_faq_1_a],
          [m.services_faq_2_q, m.services_faq_2_a],
          [m.services_faq_3_q, m.services_faq_3_a],
          [m.services_faq_4_q, m.services_faq_4_a],
        ].map(([question, answer]) => `### ${question({}, options)}\n\n${answer({}, options)}`),
      ].join('\n\n');
    case 'contact':
      return [`# ${m.contact_heading({}, options)}`, list([`${m.contact_email({}, options)}: ${site.email}`, `${m.contact_phone_heading({}, options)}: ${site.phone}`, `WhatsApp: https://wa.me/${site.whatsapp}`, `${m.contact_address({}, options)}: ${site.address.join(', ')}`])].join('\n\n');
    case 'certificate':
      return [
        `# ${m.certificate_heading({}, options)}`,
        m.certificate_lead({}, options),
        ...proofs.map((id) => {
          const item = documents[id];
          const lines = [
            ...(item.number ? [`${m.doc_label_number({}, options)}: ${item.number}`] : []),
            `${item.date.label({}, options)}: ${documentDate(item.date.iso, locale)}`,
            ...(item.validUntil ? [`${m.doc_label_valid_until({}, options)}: ${documentDate(item.validUntil, locale)}`] : []),
            `${m.doc_label_issuer({}, options)}: ${item.issuer({}, options)}`,
            `${m.doc_open({}, options)}: ${absolute(item.file)}`,
            `${m.doc_verify({}, options)}: ${item.verify}`,
          ];
          return `## ${item.title({}, options)}\n\n${item.proves({}, options)}\n\n${list(lines)}`;
        }),
      ].join('\n\n');
    case 'ceo':
      return [`# ${company.founder.name}`, m.ceo_role({}, options), `> ${m.ceo_quote({}, options)}`, m.ceo_text({}, options)].join('\n\n');
  }
}
