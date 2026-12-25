// Plain Markdown versions of the website's key pages, for readers and AI tools that do not
// run a browser. They are built from the same messages and facts as the pages themselves.
import { m } from '../paraglide/messages';
import { company, monthYear, trademarkLine } from './company';
import { services } from './services';
import { site } from './site';

export const docPages = ['index', 'about', 'services', 'contact', 'certificate', 'ceo'] as const;
export type DocPage = (typeof docPages)[number];

export const docPath = (page: DocPage) => (page === 'index' ? '/index.md' : `/${page}.md`);

export function pageDoc(page: DocPage, locale: string): string {
  const options = { locale: locale as 'en' };
  const list = (items: string[]) => items.map((item) => `- ${item}`).join('\n');
  switch (page) {
    case 'index':
      return [
        `# ${m.home_heading({}, options)}`,
        m.home_lead({}, options),
        `## ${m.home_build({}, options)}`,
        list(services.map((item) => `**${item.title({}, options)}**: ${item.summary({}, options)}`)),
        `## ${m.home_certified({}, options)}`,
        m.home_certified_text({}, options),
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
          `${m.fact_since({}, options)}: ${monthYear(company.foundingDate!, locale)}`,
          `${m.fact_services({}, options)}: ${services.map((item) => item.title({}, options)).join(', ')}`,
          `${m.fact_location({}, options)}: ${site.address.join(', ')}`,
          `${m.fact_contact({}, options)}: ${site.email}, ${site.phone}`,
          `${m.fact_leader({}, options)}: ${company.founder.name}, ${m.ceo_role({}, options)}`,
        ]),
        `## ${m.about_trust({}, options)}`,
        list([`${m.about_trademark({}, options)}: ${trademarkLine(locale)}`, m.certificate_iso({}, options), m.certificate_msme({}, options), m.certificate_gst({}, options)]),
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
        ...[
          [m.certificate_iso, m.certificate_iso_text, 'ARKNOX_QMS_iso.pdf'],
          [m.certificate_msme, m.certificate_msme_text, 'Print_Udyam_Registration_Certificate.pdf'],
          [m.certificate_gst, m.certificate_gst_text, 'rc_gst.pdf'],
        ].map(([title, text, file]) => `## ${(title as typeof m.certificate_iso)({}, options)}\n\n${(text as typeof m.certificate_iso)({}, options)}\n\n${company.url}/assets/certificates/${file as string}`),
      ].join('\n\n');
    case 'ceo':
      return [`# ${company.founder.name}`, m.ceo_role({}, options), `> ${m.ceo_quote({}, options)}`, m.ceo_text({}, options)].join('\n\n');
  }
}
