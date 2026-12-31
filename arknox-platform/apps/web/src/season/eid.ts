// Eid: stars that twinkle in turn, a crescent that rocks slowly and a lantern that swings from it.
import { TURN, between, reachOf } from './draw';
import { sprite } from './drift';
import type { Ground, Scene, Stage } from './stage';

const GOLD = '#f2b01e';

const star = (color: string) =>
  sprite(20, (g) => {
    g.beginPath();
    for (let i = 0; i < 8; i++) {
      const radius = i % 2 ? 2.2 : 9;
      g.lineTo(Math.cos((i * TURN) / 8 - Math.PI / 2) * radius, Math.sin((i * TURN) / 8 - Math.PI / 2) * radius);
    }
    g.closePath();
    g.fillStyle = color;
    g.fill();
  });

function crescent(g: Ground, radius: number, dark: boolean) {
  g.beginPath();
  g.arc(0, 0, radius, -Math.PI / 2, Math.PI / 2, true);
  g.quadraticCurveTo(-radius * 0.9, 0, 0, -radius);
  g.fillStyle = GOLD;
  g.fill();
  g.lineWidth = 2;
  g.lineJoin = 'round';
  g.strokeStyle = dark ? '#ffd877' : '#b87a00';
  g.stroke();
}

export function eid(stage: Stage): Scene {
  const { dark } = stage;
  const art = star(dark ? '#ffe9a3' : '#e39a00');
  const count = Math.round(Math.min(36, (stage.width * reachOf(stage)) / 11000) * stage.amount);
  const stars = Array.from({ length: count }, () => ({ x: between(0, stage.width), y: between(0, reachOf(stage)), size: between(0.7, 1.3), phase: between(0, TURN), rate: between(0.25, 0.6) }));
  const small = stage.width < 640;
  const home = () => ({ x: stage.width > 900 ? stage.width * 0.86 : stage.width - (small ? 56 : 96), y: small ? 100 : 72 });
  const unit = small ? 0.6 : 1;
  let time = 0;

  return {
    scenery() {},
    step: (seconds) => void (time += seconds),

    draw(behind) {
      for (const one of stars) {
        behind.globalAlpha = 0.15 + 0.85 * (0.5 + 0.5 * Math.sin(time * one.rate * TURN + one.phase));
        const size = 20 * one.size;
        behind.drawImage(art, one.x - size / 2, one.y - size / 2, size, size);
      }
      behind.globalAlpha = 1;
      const { x, y } = home();
      behind.save();
      behind.translate(x, y);
      behind.rotate(-0.5 + 0.07 * Math.sin(time * 0.9));
      crescent(behind, 44 * unit, dark);
      behind.restore();

      behind.save();
      behind.translate(x - 28 * unit, y + 38 * unit);
      behind.scale(unit, unit);
      behind.rotate(0.052 * Math.sin(time * 1.6));
      behind.strokeStyle = dark ? '#ffd877' : '#8a5a00';
      behind.lineWidth = 1.6;
      behind.beginPath();
      behind.moveTo(0, 0);
      behind.lineTo(0, 22);
      behind.stroke();
      behind.fillStyle = dark ? '#37b7c9' : '#0e7c8c';
      behind.beginPath();
      behind.roundRect(-8, 22, 16, 5, 2);
      behind.roundRect(-9.5, 27, 19, 23, 5);
      behind.fill();
      behind.fillStyle = `rgba(255,214,102,${0.75 + 0.2 * Math.sin(time * 3)})`;
      behind.beginPath();
      behind.roundRect(-5, 31, 10, 15, 3);
      behind.fill();
      behind.restore();
    },

    tap() {},
  };
}
