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

export const nav = [
  { href: '/about', label: 'About' },
  { href: '/services', label: 'Services' },
  { href: '/portfolio', label: 'Portfolio' },
  { href: '/ceo', label: 'CEO' },
  { href: '/contact', label: 'Contact' },
] as const;

export const footerLinks = [
  {
    title: 'Company',
    links: [
      { href: '/about', label: 'About Us' },
      { href: '/services', label: 'Services' },
      { href: '/portfolio', label: 'Portfolio' },
      { href: '/testimonials', label: 'Testimonials' },
      { href: '/certificate', label: 'Certificates' },
      { href: '/faq', label: 'FAQs' },
    ],
  },
  {
    title: 'Policies',
    links: [
      { href: '/privacy', label: 'Privacy Policy' },
      { href: '/terms', label: 'Terms & Conditions' },
      { href: '/project-terms', label: 'Project Terms' },
      { href: '/refund-cancellation-policy', label: 'Refund & Cancellation' },
      { href: '/return', label: 'Return Policy' },
      { href: '/shipping', label: 'Shipping Policy' },
    ],
  },
] as const;
