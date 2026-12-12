import { baseLocale, getLocale, locales } from './paraglide/runtime';

export const localePaths = () => locales.map((locale) => ({ params: { locale: locale === baseLocale ? undefined : locale } }));

export function localePath(path: string, locale: string = getLocale()) {
  if (locale === baseLocale) return path;
  return path === '/' ? `/${locale}` : `/${locale}${path}`;
}

export function pagePath(pathname: string) {
  const path = pathname.replace(/\.html$/, '').replace(new RegExp(`^/(${locales.join('|')})(?=/|$)`), '');
  return path === '' || path === '/index' ? '/' : path;
}
