import type { LogoLook } from './looks';

const urls = import.meta.glob<string>('../assets/seasons/*-logo-*.{avif,webp}', { eager: true, query: '?url', import: 'default' });
const WIDTHS = [128, 256];
/** The logo fills 88.76% of the picture's width, so the picture is drawn this much larger than its box and centred on it. */
const SCALE = 1.1267;
const CSS = `.sl-art{position:absolute;left:-6.12%;top:-7.91%;width:${SCALE * 100}%;max-width:none;height:auto;pointer-events:none}`;

let sheet: CSSStyleSheet | undefined;

// A constructable sheet is not blocked by `style-src 'self'`, a <style> element would be.
function addStyle() {
  if (sheet) return;
  if (typeof CSSStyleSheet !== 'undefined' && 'replaceSync' in CSSStyleSheet.prototype && 'adoptedStyleSheets' in document) {
    sheet = new CSSStyleSheet();
    sheet.replaceSync(CSS);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
  } else {
    document.head.append(Object.assign(document.createElement('style'), { textContent: CSS }));
  }
}

export const logoSet = (look: LogoLook, format: 'avif' | 'webp') =>
  WIDTHS.map((width) => `${urls[`../assets/seasons/${look}-logo-${width}.${format}`]} ${width}w`).join(', ');

/** Swaps the plain logo inside `host` (a square positioned box) for the look's logo with its accessory; the plain one stays if the picture fails. */
export function dressLogo(host: HTMLElement, look: LogoLook) {
  const plain = host.querySelector<HTMLElement>('img:not([data-logo-art])');
  if (!plain || host.querySelector('[data-logo-art]')) return;
  addStyle();
  const sizes = `${Math.ceil(host.offsetWidth * SCALE)}px`;
  const picture = document.createElement('picture');
  picture.dataset.logoArt = look;
  for (const [type, format] of [['image/avif', 'avif'], ['image/webp', 'webp']] as const) {
    const source = document.createElement('source');
    source.type = type;
    source.srcset = logoSet(look, format);
    source.sizes = sizes;
    picture.append(source);
  }
  const image = document.createElement('img');
  image.className = 'sl-art';
  image.alt = '';
  image.width = image.height = WIDTHS[1];
  image.decoding = 'async';
  image.setAttribute('aria-hidden', 'true');
  image.src = urls[`../assets/seasons/${look}-logo-${WIDTHS[1]}.webp`];
  image.srcset = logoSet(look, 'webp');
  image.sizes = sizes;
  image.addEventListener('load', () => {
    plain.hidden = true;
  }, { once: true });
  image.addEventListener('error', () => picture.remove(), { once: true });
  picture.append(image);
  host.append(picture);
}

export function undressLogo(host: HTMLElement) {
  host.querySelector('[data-logo-art]')?.remove();
  host.querySelector<HTMLElement>('img:not(.sl-art)')?.removeAttribute('hidden');
}
