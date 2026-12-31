// Summer: slow rays of sunlight from the top corner, and a few warm specks floating up.
import { between } from './draw';
import { dab, drift } from './drift';
import type { Scene, Stage } from './stage';

export function summer(stage: Stage): Scene {
  const { dark } = stage;
  const speck = dab(dark ? 'rgba(255,214,120,.9)' : 'rgba(245,158,11,.9)', 24);
  const motes = drift(stage, { sprites: [speck], art: 24, area: 16000, max: 22, fall: [-14, -5], sway: [8, 20], size: [0.3, 0.8], twinkle: 0.3, alpha: [0.5, 1] });
  const rays = Array.from({ length: 6 }, (_, i) => ({ angle: 1.95 + i * 0.17, width: between(0.07, 0.14), phase: between(0, 6), rate: between(0.25, 0.5) }));
  const rgb = dark ? '255,214,120' : '255,184,3';
  let time = 0;

  return {
    scenery(g) {
      const glow = g.createRadialGradient(stage.width, 0, 0, stage.width, 0, Math.min(700, stage.width));
      glow.addColorStop(0, `rgba(${rgb},${dark ? 0.2 : 0.3})`);
      glow.addColorStop(1, 'transparent');
      g.fillStyle = glow;
      g.fillRect(0, 0, stage.width, stage.height);
    },
    step(seconds) {
      time += seconds;
      motes.step(seconds);
    },
    draw(behind) {
      const length = Math.hypot(stage.width, stage.height);
      for (const ray of rays) {
        behind.save();
        behind.translate(stage.width * 0.96, -30);
        behind.rotate(ray.angle - Math.PI / 2 + 0.05 * Math.sin(time * ray.rate + ray.phase));
        const fade = behind.createLinearGradient(0, 0, 0, length);
        const alpha = (dark ? 0.1 : 0.16) * (0.65 + 0.35 * Math.sin(time * ray.rate * 1.7 + ray.phase));
        fade.addColorStop(0, `rgba(${rgb},${alpha})`);
        fade.addColorStop(1, `rgba(${rgb},0)`);
        behind.fillStyle = fade;
        behind.beginPath();
        behind.moveTo(0, 0);
        behind.lineTo(-length * ray.width, length);
        behind.lineTo(length * ray.width, length);
        behind.closePath();
        behind.fill();
        behind.restore();
      }
      motes.draw(behind);
    },
    tap() {},
  };
}
