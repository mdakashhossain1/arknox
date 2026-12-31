// Small CSS effects for the hero looks, built on the Web Animations API so no stylesheet or inline
// style is needed. Rain follows Magic UI "Meteors" and the sun rings follow Magic UI "Ripple"
// (both MIT, magicuidesign/magicui), reworked for plain DOM and our colours.

export const rand = (low: number, high: number) => low + Math.random() * (high - low);

export function add(parent: HTMLElement, className: string) {
  const element = document.createElement('div');
  element.className = className;
  parent.append(element);
  return element;
}

export function setPlaying(root: HTMLElement, playing: boolean) {
  for (const animation of root.getAnimations({ subtree: true })) {
    if (playing) animation.play();
    else animation.pause();
  }
}

export function rain(layer: HTMLElement, count: number, dark: boolean) {
  const width = layer.clientWidth;
  const height = layer.clientHeight;
  const angle = -74;
  const travel = height * 1.2 + 80;
  const head = dark ? 'bg-sky-300' : 'bg-sky-600';
  const tail = dark ? 'from-sky-300/70' : 'from-sky-600/60';
  for (let i = 0; i < count; i++) {
    const drop = add(layer, `absolute -top-10 size-0.5 rounded-full ${head}`);
    add(drop, `absolute top-1/2 h-px w-10 -translate-y-1/2 bg-linear-to-r ${tail} to-transparent`);
    const left = `${Math.round(rand(0, width + height * 0.35))}px`;
    const frame = (distance: number, opacity: number) => ({ left, opacity, transform: `rotate(${angle}deg) translateX(-${distance}px)` });
    drop.animate([frame(0, 0.9), { ...frame(travel * 0.85, 0.9), offset: 0.85 }, frame(travel, 0)], {
      duration: rand(700, 1300),
      delay: rand(0, 1500),
      iterations: Infinity,
      easing: 'linear',
    });
  }
}

export function sun(layer: HTMLElement) {
  const root = add(layer, 'absolute -top-80 -end-80 size-160');
  const rays = add(root, 'absolute inset-0 rounded-full bg-[repeating-conic-gradient(rgba(255,176,0,0.2)_0_7deg,transparent_7deg_22deg)] mask-[radial-gradient(circle,black,transparent_68%)]');
  rays.animate([{ transform: 'rotate(0deg)' }, { transform: 'rotate(360deg)' }], { duration: 120000, iterations: Infinity });
  const sizes = ['size-56', 'size-80', 'size-104', 'size-128', 'size-152'];
  sizes.forEach((size, i) => {
    const ring = add(root, `absolute inset-0 m-auto ${size} rounded-full border border-amber-500/35 bg-amber-400/10`);
    ring.animate([{ transform: 'scale(1)' }, { transform: 'scale(0.9)' }, { transform: 'scale(1)' }], { duration: 3400, delay: i * 60, iterations: Infinity, easing: 'ease-in-out' });
  });
}

export function glow(element: HTMLElement) {
  element.animate([{ opacity: 0.55 }, { opacity: 1 }, { opacity: 0.55 }], { duration: 4200, iterations: Infinity, easing: 'ease-in-out' });
}
