// Snow that the pointer pushes away. It settles on the buttons and cards until brushed off.
import { TURN, between, bits, disc, fade, pageColor, pick, sky } from './draw';
import type { Ground, Scene, Stage } from './stage';

type Flake = { x: number; y: number; z: number; vx: number; vy: number; turn: number; spin: number; phase: number; size: number; art: HTMLCanvasElement };

const ART = 26;
const PUSH = 130;
/** Width of one column of settled snow, and its greatest depth, in px. */
const COLUMN = 4;
const DEPTH = 8;

function art(draw: (g: Ground) => void) {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = ART * 2;
  const g = canvas.getContext('2d')!;
  g.scale(2, 2);
  g.translate(ART / 2, ART / 2);
  draw(g);
  return canvas;
}

/** `twigs`: how far along each arm a pair of twigs sits, and how long they are. */
const crystal = (color: string, twigs: [number, number][]) => art((g) => {
  g.strokeStyle = color;
  g.lineWidth = 1.5;
  g.lineCap = 'round';
  for (let arm = 0; arm < 6; arm++) {
    g.beginPath();
    g.moveTo(0, 0);
    g.lineTo(0, -11);
    for (const [at, length] of twigs) {
      for (const side of [-1, 1]) {
        g.moveTo(0, -at);
        g.lineTo(side * length, -at - length * 0.7);
      }
    }
    g.stroke();
    g.rotate(TURN / 6);
  }
});

function pine(g: Ground, x: number, y: number, height: number, [shade, light, snow]: string[]) {
  g.fillStyle = '#6b4a35';
  g.fillRect(x - height * 0.035, y - height * 0.12, height * 0.07, height * 0.14);
  for (let tier = 0; tier < 3; tier++) {
    const bottom = y - height * (0.1 + tier * 0.25);
    const top = bottom - height * 0.4;
    const width = height * (0.27 - tier * 0.06);
    for (const [side, fill] of [[-1, light], [1, shade]] as const) {
      g.beginPath();
      g.moveTo(x, top);
      g.quadraticCurveTo(x + side * width * 0.35, bottom - height * 0.12, x + side * width, bottom);
      g.quadraticCurveTo(x + side * width * 0.5, bottom + height * 0.035, x, bottom + height * 0.02);
      g.fillStyle = fill;
      g.fill();
    }
    g.beginPath();
    g.moveTo(x, top);
    g.quadraticCurveTo(x - width * 0.3, bottom - height * 0.17, x - width * 0.62, bottom - height * 0.08);
    g.quadraticCurveTo(x - width * 0.2, bottom - height * 0.16, x + width * 0.12, bottom - height * 0.26);
    g.fillStyle = snow;
    g.fill();
  }
}

export function winter(stage: Stage): Scene {
  const { pointer, dark } = stage;
  const ink = dark ? '#d8e6fb' : '#86a9d3';
  const dot = art((g) => disc(g, 0, 0, 4, dark ? '#e6effc' : '#a9c4e4'));
  const arts = [crystal(ink, [[5, 4], [8, 2.6]]), crystal(ink, [[6.5, 4]]), dot, dot, dot];
  const loose = bits(80, 160, 1.2);

  const fresh = (anywhere: boolean): Flake => {
    const z = between(0.35, 1);
    return {
      x: between(-30, stage.width + 30),
      y: anywhere ? between(0, stage.height) : between(-60, -20),
      z,
      vx: 0,
      vy: 0,
      turn: between(0, TURN),
      spin: between(-1, 1),
      phase: between(0, TURN),
      size: 0.5 + 0.6 * z,
      art: pick(arts),
    };
  };
  const count = Math.round(Math.min(150, (stage.width * stage.height) / 7000) * stage.amount);
  const flakes = Array.from({ length: count }, () => fresh(true));

  const banks = stage.ledges.map((ledge) => ({
    ...ledge,
    depth: Array.from({ length: Math.max(2, Math.floor(ledge.w / COLUMN)) + 1 }, (_, i) => DEPTH * (0.5 + 0.18 * Math.sin(i / 7 + ledge.x) + 0.12 * Math.sin(i / 2.7))),
  }));

  /** Adds a flake to the bank it has just crossed, if any. */
  const settle = (flake: Flake, before: number) => {
    if (flake.z < 0.45) return false;
    const bank = banks.find((item) => before < item.y && flake.y >= item.y && flake.x > item.x && flake.x < item.x + item.w);
    if (!bank) return false;
    const column = Math.round((flake.x - bank.x) / COLUMN);
    for (let i = -3; i <= 3; i++) {
      const at = column + i;
      if (at >= 0 && at < bank.depth.length) bank.depth[at] = Math.min(DEPTH, bank.depth[at] + 0.7 * (1 - Math.abs(i) / 4));
    }
    return true;
  };

  const brush = () => {
    if (!pointer.inside || pointer.idle > 0.2) return;
    for (const bank of banks) {
      if (Math.abs(pointer.y - bank.y) > 30) continue;
      bank.depth.forEach((depth, i) => {
        const x = bank.x + i * COLUMN;
        if (Math.abs(x - pointer.x) > 24 || depth < 1) return;
        bank.depth[i] *= 0.6;
        if (Math.random() < 0.35) loose.add({ x, y: bank.y - 3, vx: pointer.vx * 0.25 + between(-40, 40), vy: between(-90, -20), life: between(0.5, 1), radius: between(1, 2.6) });
      });
    }
  };

  // Phones have less room under the text, so the ground is lower there.
  const scale = stage.width < 640 ? 0.75 : 1;
  const hill = (x: number, base: number, rise: number, phase: number) => base - rise * (0.5 + 0.5 * Math.sin(x / 210 + phase)) - rise * 0.35 * Math.sin(x / 83 + phase * 2);

  return {
    scenery(g) {
      const { width, height } = stage;
      sky(g, stage, dark ? '#13203a' : '#d9e8f8');
      const ridge = (base: number, rise: number, phase: number, from: string, to: string) => {
        g.beginPath();
        g.moveTo(0, height);
        for (let x = 0; x <= width + 8; x += 8) g.lineTo(x, hill(x, base, rise, phase));
        g.lineTo(width, height);
        g.fillStyle = fade(g, base - rise, height, from, to);
        g.fill();
      };
      const far = height - 50 * scale;
      ridge(far, 34 * scale, 0.6, dark ? '#2b3f63' : '#c3d8ef', dark ? '#1d2b47' : '#d9e7f6');
      const colors = dark ? ['#1c3a45', '#2a5059', '#a9bfdd'] : ['#5f8f96', '#7eaab0', '#f4f9ff'];
      for (let x = 40; x < width; x += 74) pine(g, x, hill(x, far, 34 * scale, 0.6) + 8, (40 + ((x * 7) % 24)) * scale, colors);
      ridge(height - 16 * scale, 26 * scale, 2.4, dark ? '#34496f' : '#eef5fd', pageColor());
    },

    step(seconds) {
      const drag = Math.exp(-1.8 * seconds);
      flakes.forEach((flake, i) => {
        if (pointer.inside) {
          const dx = flake.x - pointer.x;
          const dy = flake.y - pointer.y;
          const distance = Math.hypot(dx, dy) || 1;
          if (distance < PUSH) {
            const force = (1 - distance / PUSH) * flake.z * seconds;
            flake.vx += ((dx / distance) * 420 + pointer.vx * 2.2) * force;
            flake.vy += ((dy / distance) * 420 + pointer.vy * 1.4) * force;
          }
        }
        flake.vx *= drag;
        flake.vy *= drag;
        const before = flake.y;
        flake.x += (Math.sin(stage.time * 0.9 + flake.phase) * 14 * flake.z + flake.vx) * seconds;
        flake.y += (62 * (0.4 + 0.6 * flake.z) + flake.vy) * seconds;
        flake.turn += flake.spin * seconds;
        if (settle(flake, before) || flake.y > stage.height + 24 || flake.x < -60 || flake.x > stage.width + 60) flakes[i] = fresh(false);
      });
      brush();
      loose.step(seconds);
    },

    draw(behind, front) {
      for (const flake of flakes) {
        const size = ART * flake.size;
        behind.save();
        behind.globalAlpha = 0.45 + 0.55 * flake.z;
        behind.translate(flake.x, flake.y);
        behind.rotate(flake.turn);
        behind.drawImage(flake.art, -size / 2, -size / 2, size, size);
        behind.restore();
      }
      front.fillStyle = dark ? '#dfe9f7' : '#ffffff';
      front.strokeStyle = dark ? '#8fa6c6' : '#a9c1df';
      for (const bank of banks) {
        const end = bank.depth.length - 1;
        front.beginPath();
        front.moveTo(bank.x, bank.y + 1);
        bank.depth.forEach((depth, i) => front.lineTo(bank.x + i * COLUMN, bank.y - depth * Math.min(1, Math.sqrt(Math.min(i, end - i) / 3))));
        front.lineTo(bank.x + bank.w, bank.y + 1);
        front.closePath();
        front.fill();
        front.stroke();
      }
      for (const bit of loose.list) disc(front, bit.x, bit.y, bit.radius!, dark ? '#e9f0fb' : '#9fbbdc');
    },

    tap(x, y) {
      for (const flake of flakes) {
        const dx = flake.x - x;
        const dy = flake.y - y;
        const distance = Math.hypot(dx, dy) || 1;
        if (distance > 260) continue;
        const force = (1 - distance / 260) * 620;
        flake.vx += (dx / distance) * force;
        flake.vy += (dy / distance) * force;
      }
    },
  };
}
