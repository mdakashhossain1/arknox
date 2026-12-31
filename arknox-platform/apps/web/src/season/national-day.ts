// National day (India): a thin tricolour edge, a few soft tricolour pieces drifting, and confetti where the visitor clicks.
import { TURN, between, bits } from './draw';
import { drift, sprite } from './drift';
import type { Scene, Stage } from './stage';

const SAFFRON = '#ff9933';
const GREEN = '#138808';

const piece = (fill: string, edge: string) =>
  sprite(14, (g) => {
    g.beginPath();
    g.roundRect(-4.5, -3, 9, 6, 1.5);
    g.fillStyle = fill;
    g.fill();
    g.strokeStyle = edge;
    g.lineWidth = 1;
    g.stroke();
  });

export function nationalDay(stage: Stage): Scene {
  const { dark } = stage;
  const pieces = drift(stage, { sprites: [piece(SAFFRON, '#c9700f'), piece('#ffffff', dark ? '#aab4c8' : '#8d96a8'), piece(GREEN, '#0a5a04')], art: 14, area: 18000, max: 24, fall: [10, 24], sway: [14, 34], size: [0.9, 1.4], spin: 1.2, alpha: [0.65, 0.95] });
  const confetti = bits(120, 140, 1.5);
  const hues = [SAFFRON, '#ffffff', GREEN];

  return {
    scenery(g) {
      const band = stage.width / 3;
      ['#ff9933', dark ? '#e8edf6' : '#ffffff', '#138808'].forEach((fill, i) => {
        g.fillStyle = fill;
        g.globalAlpha = i === 1 ? 0.9 : 0.75;
        g.fillRect(i * band, 0, band + 1, 3);
      });
      g.globalAlpha = 1;
    },
    step(seconds) {
      pieces.step(seconds);
      confetti.step(seconds);
    },
    draw(behind) {
      pieces.draw(behind);
      for (const bit of confetti.list) {
        behind.globalAlpha = Math.max(0, 1 - (bit.age ?? 0) / bit.life);
        behind.fillStyle = bit.color!;
        behind.fillRect(bit.x - 2.5, bit.y - 1.8, 5, 3.6);
      }
      behind.globalAlpha = 1;
    },
    tap(x, y) {
      for (let i = 0; i < 30; i++) {
        const angle = between(0, TURN);
        const speed = between(40, 190);
        confetti.add({ x, y, vx: Math.cos(angle) * speed, vy: Math.sin(angle) * speed - 70, life: between(0.8, 1.6), color: hues[i % 3] });
      }
    },
  };
}
