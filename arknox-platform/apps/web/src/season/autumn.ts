// Autumn: leaves turning slowly as they sway down.
import { drift, sprite } from './drift';
import type { Scene, Stage } from './stage';

const leaf = (fill: string, edge: string) =>
  sprite(26, (g) => {
    g.beginPath();
    g.moveTo(0, -11);
    g.bezierCurveTo(11, -7, 10, 7, 0, 11);
    g.bezierCurveTo(-10, 7, -11, -7, 0, -11);
    g.fillStyle = fill;
    g.fill();
    g.strokeStyle = edge;
    g.lineWidth = 1.4;
    g.lineJoin = 'round';
    g.stroke();
    g.beginPath();
    g.moveTo(0, -9);
    g.lineTo(0, 13);
    g.moveTo(0, -2);
    g.lineTo(5, -6);
    g.moveTo(0, 3);
    g.lineTo(-5, -1);
    g.stroke();
  });

export function autumn(stage: Stage): Scene {
  const leaves = drift(stage, {
    sprites: [leaf('#e8571a', '#a53a0b'), leaf('#f4a11d', '#b36a05'), leaf('#c92f2f', '#861616'), leaf('#9c5a24', '#5f3310')],
    art: 26,
    area: 18000,
    max: 26,
    fall: [26, 52],
    sway: [26, 60],
    size: [0.8, 1.4],
    spin: 1.4,
    alpha: [0.8, 1],
  });
  return { scenery() {}, step: leaves.step, draw: leaves.draw, tap() {} };
}
