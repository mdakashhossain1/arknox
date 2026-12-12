import { defineMiddleware } from 'astro:middleware';
import { paraglideMiddleware } from './paraglide/server';

export const onRequest = defineMiddleware((context, next) => {
  // A static build asks for /hi.html, which carries no /hi/ prefix for Paraglide to read.
  const url = new URL(context.url);
  url.pathname = url.pathname.replace(/\.html$/, '');
  return paraglideMiddleware(new Request(url), () => next());
});
