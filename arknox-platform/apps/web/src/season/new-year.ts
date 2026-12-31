// Fireworks over a town: now and then by themselves, and wherever the visitor clicks.
import { TURN, between, bits, pick, sky } from './draw';
import type { Ground, Scene, Stage } from './stage';

const colors = [['#f25c05', '#ffb52e'], ['#d81b7a', '#ff86b8'], ['#1b8fd6', '#6cc6ff'], ['#12a08f', '#66dccb'], ['#7a4fc0', '#b596ea']];

export function newYear(stage: Stage): Scene {
  const { pointer, dark } = stage;
  const sparks = bits(900, 90, 1.5);
  const rockets: { x: number; y: number; top: number }[] = [];
  let wait = 0.2;
  let turn = 0;

  const burst = (x: number, y: number, size: number) => {
    const pair = colors[turn++ % colors.length];
    const count = Math.round(96 * size * (0.5 + stage.amount / 2));
    for (let i = 0; i < count; i++) {
      const angle = (i / count) * TURN;
      const speed = (i % 3 === 0 ? 105 : 190) * size * between(0.9, 1.08);
      sparks.add({ x, y, vx: Math.cos(angle) * speed, vy: Math.sin(angle) * speed, life: between(1, 1.6), color: pair[i % 2] });
    }
  };

  // The first picture already has two, also for people who asked for no motion.
  burst(stage.width * 0.3, stage.height * 0.14, 0.6);
  burst(stage.width * 0.57, stage.height * 0.5, 0.7);
  sparks.step(0.25);

  const small = stage.width < 640;
  const street = (g: Ground, wall: string, light: string, low: number, step: number, seed: number) => {
    for (let x = 0, i = seed; x < stage.width; i++) {
      const width = 34 + ((i * 23) % 30);
      const height = (low + ((i * 37) % 44)) * (small ? 0.4 : 0.55);
      const top = stage.height - height;
      g.fillStyle = wall;
      g.fillRect(x, top, width - 3, height);
      if (i % 4 === 1) g.fillRect(x + width / 2 - 2, top - 14, 3, 14);
      g.fillStyle = light;
      for (let y = top + 9; y < stage.height - 8; y += 12) {
        for (let column = 0; column * 9 < width - 15; column++) {
          if ((column * 7 + Math.round((y - top) / 12) * 3 + i) % 5 < 2) g.fillRect(Math.round(x + 6 + column * 9), Math.round(y), 4, 5);
        }
      }
      x += width * step;
    }
  };

  return {
    scenery(g) {
      sky(g, stage, dark ? '#141a38' : '#dfe6fb');
      street(g, dark ? '#28315c' : '#bcc8ee', dark ? '#6f79ad' : '#dbe3fb', 44, 1.05, 3);
      street(g, dark ? '#1b2143' : '#8796d3', dark ? '#ffd477' : '#fff1c4', 20, 1.12, 8);
    },

    step(seconds) {
      wait -= seconds;
      if (wait < 0) {
        wait = between(1.4, 2.6) / stage.amount;
        rockets.push({ x: between(0.08, 0.92) * stage.width, y: stage.height - 40, top: between(50, stage.height * 0.6) });
      }
      for (let i = rockets.length - 1; i >= 0; i--) {
        const rocket = rockets[i];
        rocket.y -= 430 * seconds;
        if (rocket.y > rocket.top) continue;
        burst(rocket.x, rocket.y, between(0.7, 1));
        rockets.splice(i, 1);
      }
      if (pointer.inside && pointer.idle < 0.04) {
        for (let i = 0; i < 2; i++) sparks.add({ x: pointer.x, y: pointer.y, vx: between(-60, 60), vy: between(-60, 60), life: between(0.4, 0.9), color: pick(colors[turn % colors.length]) });
      }
      sparks.step(seconds);
    },

    draw(behind) {
      behind.lineCap = 'round';
      behind.lineWidth = 2.4;
      behind.strokeStyle = '#f29a3c';
      for (const rocket of rockets) {
        behind.beginPath();
        behind.moveTo(rocket.x, rocket.y);
        behind.lineTo(rocket.x, rocket.y + 20);
        behind.stroke();
      }
      for (const spark of sparks.list) {
        behind.globalAlpha = Math.max(0, 1 - ((spark.age ?? 0) / spark.life) ** 2);
        behind.strokeStyle = spark.color!;
        behind.beginPath();
        behind.moveTo(spark.x, spark.y);
        behind.lineTo(spark.x - spark.vx * 0.06, spark.y - spark.vy * 0.06);
        behind.stroke();
      }
      behind.globalAlpha = 1;
    },

    tap: (x, y) => burst(x, y, 1.1),
  };
}
