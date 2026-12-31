import { m } from '../paraglide/messages';

export const services = [
  {
    icon: 'device-mobile',
    slug: 'mobile',
    photo: 'portfolio-c',
    title: m.service_mobile,
    summary: m.service_mobile_text,
    platforms: ['Android', 'iOS'],
    stack: ['Flutter', 'React Native', 'Android Studio', 'Kotlin', 'Swift'],
    uses: [m.use_education, m.use_health, m.use_shopping, m.use_travel, m.use_news, m.use_social, m.use_gaming],
  },
  {
    icon: 'browser',
    slug: 'web',
    photo: 'service-web',
    title: m.service_web,
    summary: m.service_web_text,
    platforms: ['Web'],
    stack: ['React', 'Angular', 'Node.js', 'Laravel', 'PHP', 'Python', 'Java', 'MySQL'],
    uses: [m.use_ecommerce, m.use_crm, m.use_projects, m.use_scheduling, m.use_learning, m.use_blogging, m.use_documents],
  },
  {
    icon: 'desktop',
    slug: 'desktop',
    photo: 'portfolio-a',
    title: m.service_desktop,
    summary: m.service_desktop_text,
    platforms: ['Windows', 'macOS', 'Linux', 'Raspberry Pi'],
    stack: ['Java Spring', 'C++', 'C#', 'Python', 'Swift', 'Rust', 'React'],
    uses: [m.use_utilities, m.use_productivity, m.use_security, m.use_media, m.use_custom],
  },
  { icon: 'pen-nib', slug: 'design', photo: 'portfolio-b', title: m.service_design, summary: m.service_design_text },
  { icon: 'cloud', slug: 'cloud', photo: 'service-hosting', title: m.service_cloud, summary: m.service_cloud_text },
  { icon: 'brain', slug: 'ai', photo: 'service-cloud', title: m.service_ai, summary: m.service_ai_text },
];
