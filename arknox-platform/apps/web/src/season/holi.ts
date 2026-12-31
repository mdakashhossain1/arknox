// Holi: soft powder drifting across, and bursts of colour now and then and wherever the visitor clicks.
import { TURN, between, pick, reachOf } from './draw';
import { dab, drift } from './drift';
import type { Scene, Stage } from './stage';

const hues = ['#ec1c8c', '#ff7a00', '#ffd400', '#18b36b', '#1e9bff', '#8b3dff'];
const LIFE = 1.1;

type Splash = { x: number; y: number; age: number; blobs: { angle: number; reach: number; size: number; dab: HTMLCanvasElement }[] };

export function holi(stage: Stage): Scene {
  const dabs = hues.map((hue) => dab(hue, 48, 0.5));
  const powder = drift(stage, { sprites: dabs, art: 48, area: 14000, max: 26, fall: [5, 16], sway: [14, 34], size: [0.18, 0.4], alpha: [0.35, 0.7] });
  const splashes: Splash[] = [];
  let wait = 2.2;

  const splash = (x: number, y: number, age = 0) => {
    if (splashes.length > 8) splashes.shift();
    const blobs = Array.from({ length: 9 }, (_, i) => ({ angle: (i / 9) * TURN + between(-0.3, 0.3), reach: between(50, 150), size: between(0.8, 1.6), dab: pick(dabs) }));
    splashes.push({ x, y, age, blobs });
  };
  const place = (age = 0) => splash(between(0.12, 0.88) * stage.width, between(0.18, 0.7) * reachOf(stage), age);

  place(0.5);
  place(0.3);

  return {
    scenery() {},

    step(seconds) {
      powder.step(seconds);
      wait -= seconds;
      if (wait < 0) {
        wait = between(2.2, 4) / stage.amount;
        place();
      }
      for (let i = splashes.length - 1; i >= 0; i--) {
        splashes[i].age += seconds;
        if (splashes[i].age > LIFE) splashes.splice(i, 1);
      }
    },

    draw(behind) {
      for (const one of splashes) {
        const t = one.age / LIFE;
        const out = 1 - (1 - t) ** 3;
        behind.globalAlpha = 0.75 * (1 - t) ** 1.2;
        for (const blob of one.blobs) {
          const size = (stage.width < 640 ? 70 : 105) * blob.size * (0.4 + out);
          behind.drawImage(blob.dab, one.x + Math.cos(blob.angle) * blob.reach * out - size / 2, one.y + Math.sin(blob.angle) * blob.reach * out - size / 2, size, size);
        }
      }
      behind.globalAlpha = 1;
      powder.draw(behind);
    },

    tap: (x, y) => splash(x, y),
  };
}
