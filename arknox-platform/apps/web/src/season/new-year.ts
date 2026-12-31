// Fireworks and confetti: now and then by themselves, and wherever the visitor clicks.
import { TURN, between, bits, pick, sky } from './draw';
import { drift, sprite } from './drift';
import type { Scene, Stage } from './stage';

const colors = [['#f25c05', '#ffb52e'], ['#d81b7a', '#ff86b8'], ['#1b8fd6', '#6cc6ff'], ['#12a08f', '#66dccb'], ['#7a4fc0', '#b596ea']];

const strip = (fill: string) =>
  sprite(14, (g) => {
    g.fillStyle = fill;
    g.fillRect(-2.5, -5, 5, 10);
  });

export function newYear(stage: Stage): Scene {
  const { pointer, dark } = stage;
  const sparks = bits(900, 90, 1.5);
  const confetti = drift(stage, { sprites: colors.flat().map(strip), art: 14, area: 20000, max: 30, fall: [34, 70], sway: [30, 70], size: [0.7, 1.2], spin: 4, alpha: [0.75, 1] });
  const rockets: { x: number; y: number; top: number }[] = [];
  /** Fireworks stay in the first screen of the hero; the page below it is long. */
  const reach = Math.min(stage.height, 720);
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
  burst(stage.width * 0.3, reach * 0.16, 0.6);
  burst(stage.width * 0.7, reach * 0.4, 0.7);
  sparks.step(0.25);

  return {
    scenery(g) {
      sky(g, stage, dark ? '#141a38' : '#dfe6fb');
    },

    step(seconds) {
      wait -= seconds;
      if (wait < 0) {
        wait = between(1.4, 2.6) / stage.amount;
        rockets.push({ x: between(0.08, 0.92) * stage.width, y: reach - 40, top: between(60, reach * 0.55) });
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
      confetti.step(seconds);
    },

    draw(behind) {
      confetti.draw(behind);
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
