// The facts about Arknox that structured data, the About page, llms.txt and the Markdown pages
// all read, so every page says the same thing. Only facts that are already on the website or
// in the company documents belong here.
import { m } from '../paraglide/messages';
import { services } from './services';
import { site } from './site';

export const origin = 'https://arknox.in';
export const ids = { organization: `${origin}/#organization`, website: `${origin}/#website`, founder: `${origin}/ceo#person` };

export const company = {
  name: 'Arknox Technology',
  brand: 'Arknox',
  url: origin,
  email: site.email,
  telephone: site.tel,
  logo: `${origin}/android-icon-192x192.png`,
  image: `${origin}/og-default.png`,
  address: {
    streetAddress: 'Khatiyan No. 2785, Block Tepaniya RD Block, Near Pump House, Dhajanagar Guan, Khamar Bari',
    addressLocality: 'Udaipur',
    addressRegion: 'Tripura',
    postalCode: '799114',
    addressCountry: 'IN',
  },
  founder: { name: 'Akash Hossain', jobTitle: 'Founder and Chief Executive Officer' },
  languages: ['en', 'hi', 'ar'],
  // The founding date is the trademark registration date. The legal name stays empty: the owner has not given one.
  foundingDate: '2024-08-24' as string | undefined,
  legalName: undefined as string | undefined,
  trademark: { mark: 'Arknox', number: '6590479', class: '42', registeredOn: '2024-08-24' },
  certificates: [
    { name: 'ISO 9001:2015 quality management system, design and development of software, websites and apps', file: 'ARKNOX_QMS_iso.pdf' },
    { name: 'MSME Udyam registration', file: 'Print_Udyam_Registration_Certificate.pdf' },
    { name: 'GST registration', file: 'rc_gst.pdf' },
  ],
};

// Old reviews are not shown until the owner has a verified way to collect them.
export const showTestimonials = false;

export const sections = ['/', '/about', '/services', '/portfolio', '/store', '/ceo', '/certificate', '/contact', '/faq', '/blog'];

/** The services in English, for structured data and the files made for AI tools. */
export const englishServices = () => services.map((item) => ({ name: item.title({}, { locale: 'en' }), text: item.summary({}, { locale: 'en' }) }));

export const monthYear = (iso: string, locale: string) => new Intl.DateTimeFormat(locale, { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(new Date(iso));
export const longDate = (iso: string, locale: string) => new Intl.DateTimeFormat(locale, { dateStyle: 'long', timeZone: 'UTC' }).format(new Date(iso));
export const trademarkLine = (locale: string) =>
  m.about_trademark_text(
    { mark: company.trademark.mark, number: company.trademark.number, class: company.trademark.class, scope: m.about_trademark_scope({}, { locale: locale as 'en' }), date: longDate(company.trademark.registeredOn, locale), office: m.about_trademark_office({}, { locale: locale as 'en' }) },
    { locale: locale as 'en' },
  );
