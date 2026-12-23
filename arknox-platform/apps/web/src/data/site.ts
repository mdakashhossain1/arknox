import { m } from '../paraglide/messages';

export const site = {
  name: 'Arknox',
  email: 'support@arknox.in',
  phone: '+91-8787388949',
  tel: '+918787388949',
  whatsapp: '918787388949',
  playStore: 'https://play.google.com/store/apps/details?id=com.arknox.in',
  address: [
    'Khatiyan No. 2785, Block Tepaniya RD Block, Near Pump House',
    'Dhajanagar Guan, Khamar Bari, Udaipur',
    'Gomati, Tripura 799114',
  ],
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

export const nav = [
  { href: '/about', label: m.nav_about },
  { href: '/services', label: m.nav_services },
  { href: '/portfolio', label: m.nav_portfolio },
  { href: '/ceo', label: m.nav_ceo },
  { href: '/contact', label: m.nav_contact },
];

export const footerLinks = [
  {
    title: m.footer_company,
    links: [
      { href: '/about', label: m.footer_about },
      { href: '/services', label: m.nav_services },
      { href: '/portfolio', label: m.nav_portfolio },
      { href: '/store', label: m.nav_store },
      { href: '/testimonials', label: m.footer_testimonials },
      { href: '/certificate', label: m.footer_certificates },
      { href: '/faq', label: m.footer_faqs },
    ],
  },
  {
    title: m.footer_policies,
    links: [
      { href: '/privacy', label: m.footer_privacy },
      { href: '/terms', label: m.footer_terms },
      { href: '/project-terms', label: m.footer_project_terms },
      { href: '/refund-cancellation-policy', label: m.footer_refund },
      { href: '/return', label: m.footer_return },
      { href: '/shipping', label: m.footer_shipping },
    ],
  },
];
