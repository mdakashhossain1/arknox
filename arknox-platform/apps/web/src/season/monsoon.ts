// Monsoon: slanted rain with ripples where it lands, and a cool tint under the header.
import { TURN, between, reachOf, sky } from './draw';
import type { Scene, Stage } from './stage';

type Drop = { x: number; y: number; length: number; speed: number };
type Ripple = { x: number; y: number; age: number };

const SLANT = 0.22;
const RIPPLE = 0.9;

export function monsoon(stage: Stage): Scene {
  const { dark } = stage;
  const reach = reachOf(stage);
  const fresh = (anywhere: boolean): Drop => ({ x: between(-40, stage.width + 40), y: anywhere ? between(0, reach) : between(-80, -10), length: between(10, 22), speed: between(380, 620) });
  const count = Math.round(Math.min(70, (stage.width * reach) / 7500) * stage.amount);
  const drops = Array.from({ length: Math.max(8, count) }, () => fresh(true));
  const ripples: Ripple[] = [];

  const ripple = (x: number, y: number) => {
    if (ripples.length < 14) ripples.push({ x, y, age: 0 });
  };

  return {
    scenery: (g) => sky(g, stage, dark ? '#14233a' : '#d8e6f6'),

    step(seconds) {
      for (const drop of drops) {
        drop.y += drop.speed * seconds;
        drop.x -= drop.speed * SLANT * seconds;
        if (drop.y < reach + 10) continue;
        if (Math.random() < 0.25) ripple(drop.x, reach - between(2, 10));
        Object.assign(drop, fresh(false));
      }
      for (let i = ripples.length - 1; i >= 0; i--) {
        ripples[i].age += seconds;
        if (ripples[i].age > RIPPLE) ripples.splice(i, 1);
      }
    },

    draw(behind) {
      behind.lineCap = 'round';
      behind.lineWidth = 1.4;
      behind.strokeStyle = dark ? 'rgba(170,205,245,.45)' : 'rgba(40,100,170,.4)';
      behind.beginPath();
      for (const drop of drops) {
        behind.moveTo(drop.x, drop.y);
        behind.lineTo(drop.x + drop.length * SLANT, drop.y - drop.length);
      }
      behind.stroke();
      behind.lineWidth = 1.2;
      for (const one of ripples) {
        const t = one.age / RIPPLE;
        behind.globalAlpha = 0.6 * (1 - t);
        behind.beginPath();
        behind.ellipse(one.x, one.y, 4 + 26 * t, (4 + 26 * t) * 0.32, 0, 0, TURN);
        behind.stroke();
      }
      behind.globalAlpha = 1;
    },

    tap(x, y) {
      ripple(x, y);
      ripple(x + between(-24, 24), y + between(-10, 10));
    },
  };
}
