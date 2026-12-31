import { m } from '../paraglide/messages';

export const site = {
  name: 'Arknox',
  email: 'support@arknox.in',
  phone: '+91-8787388949',
  tel: '+918787388949',
  whatsapp: '918787388949',
  panel: 'https://app.arknox.in',
  playStore: 'https://play.google.com/store/apps/details?id=com.arknox.in',
  social: [
    { label: 'Facebook', icon: 'facebook-logo', href: 'https://www.facebook.com/people/Arknox-Technology/61567105649997/' },
    { label: 'X', icon: 'x-logo', href: 'https://x.com/arknoxindia' },
    { label: 'Instagram', icon: 'instagram-logo', href: 'https://www.instagram.com/arknoxindia/' },
    { label: 'YouTube', icon: 'youtube-logo', href: 'https://www.youtube.com/@arknoxtechnology' },
  ],
} as const;

// A plain hyphen: a non-breaking hyphen (U+2011) is missing from the Latin font, so the browser
// fell back to the Arabic font and downloaded it on every page.
export const isolatedPhone = `\u2066${site.phone}\u2069`;

export const panelUrl = (path: '/login' | '/register') => `${site.panel}${path}`;

export const nav = [
  { href: '/', label: m.nav_home },
  { href: '/about', label: m.nav_about },
  { href: '/services', label: m.nav_services },
  { href: '/portfolio', label: m.nav_portfolio },
  { href: '/store', label: m.nav_store },
  { href: '/contact', label: m.nav_contact },
];

export const governmentPath = '/enterprise-and-government';

export const audiences = [
  { id: 'startups', icon: 'rocket', title: m.who_startups, text: m.who_startups_text, href: '/services' },
  { id: 'enterprise', icon: 'office', title: m.who_enterprise, text: m.who_enterprise_text, href: `${governmentPath}#enterprise` },
  { id: 'government', icon: 'bank', title: m.who_government, text: m.who_government_text, href: governmentPath },
  { id: 'international', icon: 'globe', title: m.who_international, text: m.who_international_text, href: `${governmentPath}#international` },
] as const;

export const resourceLinks = [
  { href: '/portfolio', label: m.nav_portfolio, icon: 'folder' },
  { href: '/blog', label: m.nav_blog, icon: 'news', needsBlog: true },
  { href: '/store', label: m.nav_store, icon: 'tag' },
  { href: '/faq', label: m.footer_faqs, icon: 'chat' },
  { href: '/search', label: m.search_open, icon: 'search' },
] as const;

export const companyLinks = [
  { href: '/about', label: m.footer_about, icon: 'office' },
  { href: '/certificate', label: m.footer_certificates, icon: 'certificate' },
  { href: '/leadership', label: m.nav_leadership, icon: 'user', footerOnly: true },
] as const;

export const footerLinks = [
  {
    title: m.footer_policies,
    links: [
      { href: '/privacy', label: m.footer_privacy },
      { href: '/terms', label: m.footer_terms },
      { href: '/payment-billing-terms', label: m.legal_payment },
      { href: '/project-terms', label: m.footer_project_terms },
      { href: '/refund-cancellation-policy', label: m.footer_refund },
      { href: '/return', label: m.footer_return },
      { href: '/shipping', label: m.footer_shipping },
      { href: '/acceptable-use', label: m.legal_acceptable_use },
      { href: '/cookies', label: m.legal_cookies },
      { href: '/data-deletion', label: m.legal_data_deletion },
    ],
  },
];
