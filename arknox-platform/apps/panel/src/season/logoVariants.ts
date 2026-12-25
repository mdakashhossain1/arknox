export type LogoVariant = { svg: string; css: string; motion: string; keyframes: string };

const ink = '#8aa0bf';
const red = '#e5303f';
const pop = (name: string) => `.${name}{transform-box:view-box;transform-origin:0 0}`;

export const logoVariants = {
  winter: {
    svg: `<g transform="translate(262 128) rotate(14) scale(1.5)"><g class="sway">
<path d="M-68-4C-66-62-30-104 26-112C70-118 104-92 112-54C92-64 76-44 70-4Z" fill="${red}" stroke="#a31526" stroke-width="10" stroke-linejoin="round"/>
<rect x="-86" y="-22" width="172" height="44" rx="22" fill="#fff" stroke="${ink}" stroke-width="14"/>
<circle class="pom" cx="112" cy="-52" r="36" fill="#fff" stroke="${ink}" stroke-width="14"/></g></g>
<circle class="f1" cx="440" cy="40" r="22" fill="#fff" stroke="${ink}" stroke-width="8"/>
<circle class="f2" cx="560" cy="150" r="18" fill="#fff" stroke="${ink}" stroke-width="8"/>
<circle class="f3" cx="390" cy="190" r="15" fill="#fff" stroke="${ink}" stroke-width="8"/>`,
    css: `${pop('sway')}.pom{transform-box:fill-box;transform-origin:center}`,
    motion: `.sway{animation:lw-sway 2.6s ease-in-out infinite}.pom{animation:lw-pom 1.3s ease-in-out infinite}.f1{animation:lw-fall 3s linear infinite}.f2{animation:lw-fall 3s linear -1s infinite}.f3{animation:lw-fall 3s linear -2s infinite}`,
    keyframes: `@keyframes lw-sway{50%{transform:rotate(-4deg)}}@keyframes lw-pom{50%{transform:translateY(-10px)}}@keyframes lw-fall{0%{transform:translateY(-24px);opacity:0}25%,70%{opacity:1}100%{transform:translateY(90px);opacity:0}}`,
  },
  'new-year': {
    svg: `<g transform="translate(262 130) rotate(18) scale(1.4)"><g class="sway">
<path d="M-60 0L0-170L60 0Z" fill="#ec4899" stroke="#b02a6f" stroke-width="10" stroke-linejoin="round"/>
<path d="M-44-44L44-44L33-76L-33-76Z" fill="#fbbf24"/>
<path d="M-23-104L23-104L14-132L-14-132Z" fill="#fbbf24"/>
<rect x="-70" y="-10" width="140" height="26" rx="13" fill="#14b8a6" stroke="#0b7f73" stroke-width="8"/>
<circle class="pom" cy="-176" r="28" fill="#fbbf24" stroke="#c98a05" stroke-width="10"/></g></g>
<path class="s1" transform="translate(520 80) scale(1.6)" d="M0-40L11-11L40 0L11 11L0 40L-11 11L-40 0L-11-11Z" fill="#fbbf24"/>
<path class="s2" transform="translate(600 210) scale(1.5)" d="M0-30L8-8L30 0L8 8L0 30L-8 8L-30 0L-8-8Z" fill="#14b8a6"/>`,
    css: `${pop('sway')}.pom,.s1,.s2{transform-box:fill-box;transform-origin:center}`,
    motion: `.sway{animation:ln-sway 2.4s ease-in-out infinite}.pom{animation:ln-pom 1.2s ease-in-out infinite}.s1{animation:ln-spark 2.4s ease-in-out infinite}.s2{animation:ln-spark 2.4s ease-in-out -1.2s infinite}`,
    keyframes: `@keyframes ln-sway{50%{transform:rotate(-5deg)}}@keyframes ln-pom{50%{transform:translateY(-12px)}}@keyframes ln-spark{0%,100%{transform:scale(.45) rotate(0);opacity:.5}50%{transform:scale(1) rotate(25deg);opacity:1}}`,
  },
  summer: {
    svg: `<g transform="translate(525 90) scale(1.6)"><g class="sun">
<g fill="#ffb703">${[0, 45, 90, 135, 180, 225, 270, 315].map((a) => `<rect x="-9" y="-92" width="18" height="30" rx="9" transform="rotate(${a})"/>`).join('')}</g>
<circle r="46" fill="#ffb703" stroke="#e07a00" stroke-width="10"/></g></g>
<g transform="translate(262 268) scale(1.4)"><g class="bob">
<path d="M-98-30H-14V8Q-14 40-56 40Q-98 40-98 8ZM14-30H98V8Q98 40 56 40Q14 40 14 8Z" fill="#1b2340" stroke="#ffc43d" stroke-width="12" stroke-linejoin="round"/>
<path d="M-14-18Q0-32 14-18" fill="none" stroke="#1b2340" stroke-width="12" stroke-linecap="round"/>
<path class="g" d="M-82-20L-56-20L-76 20L-98 20ZM30-20L56-20L36 20L14 20Z" fill="#fff"/></g></g>`,
    css: `.sun{transform-box:view-box;transform-origin:0 0}.bob{transform-box:view-box;transform-origin:0 0}`,
    motion: `.sun{animation:ls-sun 2.4s ease-in-out infinite}.bob{animation:ls-bob 2.4s ease-in-out infinite}.g{animation:ls-glint 2.4s ease-in-out infinite}`,
    keyframes: `@keyframes ls-sun{50%{transform:scale(1.14)}}@keyframes ls-bob{50%{transform:translateY(-7px)}}@keyframes ls-glint{0%,100%{opacity:.35}50%{opacity:1}}`,
  },
} satisfies Record<string, LogoVariant>;

const base = '.sl-art{position:absolute;inset:0;width:100%;height:100%;overflow:visible;pointer-events:none}';

/** Animation only runs while <html data-motion="on">: absent or "off" is the still picture. */
export function logoStyle(look: keyof typeof logoVariants) {
  const { css, motion, keyframes } = logoVariants[look];
  return `${base}[data-logo-art='${look}']{${css}}:root[data-motion='on'] [data-logo-art='${look}']{${motion}}${keyframes}`;
}
