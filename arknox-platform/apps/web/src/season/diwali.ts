// Diwali: golden sparks drifting down, two diyas whose flames flicker and glow, and a warm edge.
import { TURN, between, bits } from './draw';
import { dab, drift, sprite } from './drift';
import type { Scene, Stage } from './stage';

const GOLD = '#ffb21e';

export function diwali(stage: Stage): Scene {
  const { dark, pointer } = stage;
  const spark = sprite(14, (g) => {
    const glow = g.createRadialGradient(0, 0, 0, 0, 0, 7);
    glow.addColorStop(0, dark ? '#fff4c9' : '#f59e0b');
    glow.addColorStop(0.3, GOLD);
    glow.addColorStop(1, 'transparent');
    g.fillStyle = glow;
    g.fillRect(-7, -7, 14, 14);
  });
  const sparks = drift(stage, { sprites: [spark], art: 14, area: 9000, max: 46, fall: [12, 32], sway: [10, 26], size: [0.6, 1.2], twinkle: 0.5, alpha: [0.6, 1] });
  const burst = bits(120, 120, 1.4);
  const glow = dab(dark ? 'rgba(255,170,50,.55)' : 'rgba(255,150,30,.4)', 128);
  const diyas = () => {
    const row = stage.ledges[0];
    const middle = stage.width / 2;
    const reach = stage.width < 640 ? middle - 38 : 400;
    return [middle - reach, middle + reach].map((x) => ({ x, y: row ? row.y + (stage.width < 640 ? 84 : 40) : 300 }));
  };
  let time = 0;

  return {
    scenery(g) {
      for (const x of [0, stage.width]) {
        const warm = g.createRadialGradient(x, 0, 0, x, 0, Math.min(620, stage.width * 0.8));
        warm.addColorStop(0, dark ? 'rgba(255,150,40,.22)' : 'rgba(255,170,60,.22)');
        warm.addColorStop(1, 'transparent');
        g.fillStyle = warm;
        g.fillRect(0, 0, stage.width, stage.height);
      }
      for (const { x, y } of diyas()) {
        g.beginPath();
        g.moveTo(x - 17, y - 7);
        g.quadraticCurveTo(x - 14, y + 9, x, y + 9);
        g.quadraticCurveTo(x + 14, y + 9, x + 17, y - 7);
        g.closePath();
        g.fillStyle = '#c4452b';
        g.fill();
        g.fillStyle = '#8f2a1c';
        g.fillRect(x - 18, y - 9, 36, 4);
      }
    },

    step(seconds) {
      time += seconds;
      sparks.step(seconds);
      burst.step(seconds);
      if (pointer.inside && pointer.idle < 0.04 && Math.random() < 0.5) burst.add({ x: pointer.x, y: pointer.y, vx: between(-40, 40), vy: between(-50, 10), life: between(0.5, 1), radius: between(1, 2) });
    },

    draw(behind) {
      sparks.draw(behind);
      for (const [i, { x, y }] of diyas().entries()) {
        const pulse = 0.85 + 0.15 * Math.sin(time * 2.2 + i * 2);
        behind.globalAlpha = pulse;
        behind.drawImage(glow, x - 64 * pulse, y - 64 * pulse - 12, 128 * pulse, 128 * pulse);
        behind.globalAlpha = 1;
        const flick = 1 + 0.16 * Math.sin(time * 9 + i) + 0.08 * Math.sin(time * 23 + i * 3);
        behind.save();
        behind.translate(x, y - 9);
        behind.rotate(0.07 * Math.sin(time * 6 + i));
        behind.scale(1, flick);
        behind.beginPath();
        behind.moveTo(0, -17);
        behind.quadraticCurveTo(8, -6, 0, 0);
        behind.quadraticCurveTo(-8, -6, 0, -17);
        behind.fillStyle = '#ff8a00';
        behind.fill();
        behind.beginPath();
        behind.moveTo(0, -10);
        behind.quadraticCurveTo(3.4, -4, 0, 0);
        behind.quadraticCurveTo(-3.4, -4, 0, -10);
        behind.fillStyle = '#ffe27a';
        behind.fill();
        behind.restore();
      }
      for (const bit of burst.list) {
        behind.globalAlpha = Math.max(0, 1 - (bit.age ?? 0) / bit.life);
        behind.beginPath();
        behind.arc(bit.x, bit.y, bit.radius ?? 1.5, 0, TURN);
        behind.fillStyle = GOLD;
        behind.fill();
      }
      behind.globalAlpha = 1;
    },

    tap(x, y) {
      for (let i = 0; i < 26; i++) {
        const angle = between(0, TURN);
        const speed = between(30, 150);
        burst.add({ x, y, vx: Math.cos(angle) * speed, vy: Math.sin(angle) * speed - 40, life: between(0.6, 1.3), radius: between(1, 2.4) });
      }
    },
  };
}
