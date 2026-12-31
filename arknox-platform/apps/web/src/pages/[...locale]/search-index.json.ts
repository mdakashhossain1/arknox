import type { APIRoute, GetStaticPaths } from 'astro';
import { capabilityReady } from '../../data/capability';
import { postPath } from '../../data/blog';
import { content, plainText } from '../../data/content';
import { faqs } from '../../data/faqs';
import { services } from '../../data/services';
import { localeParams, localePath } from '../../i18n';
import { m } from '../../paraglide/messages';
import type { Locale } from '../../paraglide/runtime';

export const getStaticPaths = (() => localeParams().map(({ locale, param }) => ({ params: { locale: param }, props: { locale } }))) satisfies GetStaticPaths;

/** One thing the search can find: kind, title, address, short text and the words to search. */
type Entry = { k: 'page' | 'post' | 'portfolio' | 'faq'; t: string; u: string; d: string; w: string };

/**
 * The search index of one language, built with the site: its pages, blog posts, portfolio
 * and questions. The search page reads it in the visitor's browser; nothing is sent anywhere.
 */
export const GET: APIRoute = async ({ props }) => {
  const locale = props.locale as Locale;
  const options = { locale };
  const path = (target: string) => localePath(target, locale);
  const data = await content(locale);
  const entries: Entry[] = [];
  const add = (k: Entry['k'], t: string, u: string, d: string, w = '') => entries.push({ k, t, u, d: d.slice(0, 200), w: w.slice(0, 5000) });

  add('page', m.home_heading({}, options), path('/'), m.home_description({}, options));
  add('page', m.about_heading({}, options), path('/about'), m.about_description({}, options));
  add('page', m.services_heading({}, options), path('/services'), m.services_description({}, options), services.map((service) => `${service.title({}, options)} ${service.summary({}, options)}`).join(' '));
  add('page', m.portfolio_heading({}, options), path('/portfolio'), m.portfolio_description({}, options));
  add('page', m.certificate_heading({}, options), path('/certificate'), m.certificate_description({}, options));
  add('page', m.contact_heading({}, options), path('/contact'), m.contact_description({ phone: '', email: '' }, options));
  add('page', m.leadership_heading({}, options), path('/leadership'), m.leadership_description({}, options));
  add('page', m.nav_government({}, options), path('/enterprise-and-government'), m.gov_description({}, options));
  if (capabilityReady) add('page', m.cap_heading({}, options), path('/capability-statement'), m.cap_description({}, options));
  add('page', m.faq_heading({}, options), path('/faq'), m.faq_description({}, options));
  add('page', m.store_heading({}, options), path('/store'), m.store_description({}, options));
  if (data.posts.length) add('page', m.blog_heading({}, options), path('/blog'), m.blog_description({}, options));
  for (const [label, target] of [
    [m.footer_privacy, '/privacy'],
    [m.footer_terms, '/terms'],
    [m.legal_payment, '/payment-billing-terms'],
    [m.footer_project_terms, '/project-terms'],
    [m.footer_refund, '/refund-cancellation-policy'],
    [m.footer_return, '/return'],
    [m.footer_shipping, '/shipping'],
    [m.legal_acceptable_use, '/acceptable-use'],
    [m.legal_cookies, '/cookies'],
    [m.legal_data_deletion, '/data-deletion'],
  ] as const) {
    add('page', label({}, options), path(target), '');
  }
  for (const post of data.posts) add('post', post.title, path(postPath(post.slug)), post.excerpt || plainText(post.body), `${post.tags.join(' ')} ${post.category?.name ?? ''} ${plainText(post.body)}`);
  for (const item of data.portfolio) add('portfolio', item.title, path(`/portfolio/${item.slug}`), item.description, `${item.client} ${item.tags.join(' ')}`);
  const questions = data.faq.length ? data.faq.flatMap((group) => group.items) : faqs.map((faq) => ({ question: faq.question({}, options), answer: faq.answer({}, options) }));
  questions.forEach((faq, index) => add('faq', faq.question, `${path('/faq')}#faq-${index + 1}`, faq.answer, faq.answer));

  return new Response(JSON.stringify(entries), { headers: { 'Content-Type': 'application/json' } });
};
