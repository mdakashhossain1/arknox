// Drawing helpers shared by the looks.
import type { Ground, Stage } from './stage';

export const TURN = Math.PI * 2;
export const between = (low: number, high: number) => low + Math.random() * (high - low);
/** The pieces live in the first screens of the look only: the hero is long, and the rest of it is plain. */
export const reachOf = (stage: Stage) => Math.min(stage.height, 900);
export const pick = <T>(list: readonly T[]) => list[Math.floor(Math.random() * list.length)];

/** The page's own background, so the scenery ends without a line. */
export const pageColor = () => getComputedStyle(document.documentElement).getPropertyValue('--page').trim();

export function disc(g: Ground, x: number, y: number, radius: number, fill: string) {
  g.beginPath();
  g.arc(x, y, radius, 0, TURN);
  g.fillStyle = fill;
  g.fill();
}

export function fade(g: Ground, top: number, bottom: number, from: string, to: string) {
  const colors = g.createLinearGradient(0, top, 0, bottom);
  colors.addColorStop(0, from);
  colors.addColorStop(1, to);
  return colors;
}

/** The sky: a tint under the header that ends in the page's own color. */
export function sky(g: Ground, stage: Stage, tint: string) {
  g.fillStyle = fade(g, 0, stage.height, tint, pageColor());
  g.fillRect(0, 0, stage.width, stage.height);
}

export type Bit = { x: number; y: number; vx: number; vy: number; life: number; color?: string; radius?: number; age?: number };

/** Short-lived pieces such as sparks. */
export function bits(limit: number, gravity: number, drag: number) {
  const list: Bit[] = [];
  return {
    list,
    add(bit: Bit) {
      if (list.length < limit) list.push(bit);
    },
    step(seconds: number) {
      const keep = Math.exp(-drag * seconds);
      for (let i = list.length - 1; i >= 0; i--) {
        const bit = list[i];
        bit.vy = bit.vy * keep + gravity * seconds;
        bit.vx *= keep;
        bit.x += bit.vx * seconds;
        bit.y += bit.vy * seconds;
        bit.age = (bit.age ?? 0) + seconds;
        if (bit.age > bit.life) list.splice(i, 1);
      }
    },
  };
}
