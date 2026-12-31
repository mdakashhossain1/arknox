// Spring: petals falling slowly, and a butterfly that loops through them.
import { TURN, reachOf } from './draw';
import { drift, sprite } from './drift';
import type { Scene, Stage } from './stage';

const petal = (fill: string, edge: string) =>
  sprite(22, (g) => {
    g.beginPath();
    g.moveTo(0, 9);
    g.bezierCurveTo(-9, 2, -6, -8, 0, -9);
    g.bezierCurveTo(6, -8, 9, 2, 0, 9);
    g.fillStyle = fill;
    g.fill();
    g.strokeStyle = edge;
    g.lineWidth = 1.2;
    g.stroke();
  });

export function spring(stage: Stage): Scene {
  const petals = drift(stage, {
    sprites: [petal('#ffb7d1', '#e0709c'), petal('#ffffff', '#d99ab5'), petal('#ff8fb8', '#d44f84')],
    art: 22,
    area: 15000,
    max: 30,
    fall: [14, 32],
    sway: [22, 48],
    size: [0.9, 1.6],
    spin: 1.8,
    alpha: [0.85, 1],
  });
  let time = 0;

  return {
    scenery() {},
    step(seconds) {
      time += seconds;
      petals.step(seconds);
    },
    draw(behind) {
      petals.draw(behind);
      const x = stage.width * (0.5 + 0.38 * Math.sin(time * 0.23));
      const y = reachOf(stage) * (0.42 + 0.22 * Math.sin(time * 0.37 + 1));
      const heading = Math.atan2(Math.cos(time * 0.37 + 1) * 0.22 * reachOf(stage) * 0.37, Math.cos(time * 0.23) * 0.38 * stage.width * 0.23);
      const flap = Math.abs(Math.cos(time * 11));
      behind.save();
      behind.translate(x, y);
      behind.rotate(heading + Math.PI / 2);
      behind.fillStyle = '#ffa41b';
      behind.strokeStyle = '#7a3b00';
      behind.lineWidth = 1.2;
      for (const side of [-1, 1]) {
        behind.beginPath();
        behind.ellipse(side * 6 * flap, -3, 6 * flap + 0.5, 8, side * 0.35, 0, TURN);
        behind.fill();
        behind.stroke();
      }
      behind.beginPath();
      behind.moveTo(0, -8);
      behind.lineTo(0, 9);
      behind.lineWidth = 2;
      behind.stroke();
      behind.restore();
    },
    tap() {},
  };
}
