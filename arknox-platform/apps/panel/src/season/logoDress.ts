import type { LogoLook } from './looks';

const NS = 'http://www.w3.org/2000/svg';
const added = new Set<LogoLook>();

// A constructable sheet is not blocked by `style-src 'self'`, a <style> element would be.
function addStyle(look: LogoLook, css: string) {
  if (added.has(look)) return;
  added.add(look);
  if (typeof CSSStyleSheet !== 'undefined' && 'replaceSync' in CSSStyleSheet.prototype && 'adoptedStyleSheets' in document) {
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(css);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
  } else {
    const element = document.createElement('style');
    element.textContent = css;
    document.head.append(element);
  }
}

/** Lays the look's drawing over the plain logo inside `host` (a positioned box around the logo image). */
export async function dressLogo(host: HTMLElement, look: LogoLook) {
  const { logoVariants, logoStyle } = await import('./logoVariants');
  if (host.querySelector('[data-logo-art]')) return;
  addStyle(look, logoStyle(look));
  const art = document.createElementNS(NS, 'svg');
  art.setAttribute('viewBox', '0 0 641.25 537.44');
  art.setAttribute('class', 'sl-art');
  art.setAttribute('data-logo-art', look);
  art.setAttribute('aria-hidden', 'true');
  art.setAttribute('focusable', 'false');
  art.innerHTML = logoVariants[look].svg;
  host.append(art);
}

export function undressLogo(host: HTMLElement) {
  host.querySelector('[data-logo-art]')?.remove();
}
