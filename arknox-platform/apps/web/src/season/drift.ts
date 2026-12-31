// Small pieces that drift across the look: sparks, leaves, petals, confetti. Each piece is a
// picture drawn once, so a frame only copies it.
import { TURN, between, pick, reachOf } from './draw';
import type { Ground, Stage } from './stage';

/** A picture of `size` px drawn once; `draw` works around the middle of it, at 2x for sharpness. */
export function sprite(size: number, draw: (g: Ground) => void) {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = size * 2;
  const g = canvas.getContext('2d')!;
  g.scale(2, 2);
  g.translate(size / 2, size / 2);
  draw(g);
  return canvas;
}

export type Range = [number, number];
export type Spec = {
  sprites: HTMLCanvasElement[];
  /** Logical size of the sprites, px. */
  art: number;
  /** One piece per this many px of the look's area, up to `max`. */
  area: number;
  max: number;
  /** px per second; negative rises. */
  fall: Range;
  /** Sideways wobble, px per second. */
  sway: Range;
  size: Range;
  spin?: number;
  alpha?: Range;
  /** Twinkles at about this many times a second. */
  twinkle?: number;
};

export function drift(stage: Stage, spec: Spec) {
  const rise = spec.fall[0] < 0;
  const reach = reachOf(stage);
  const spawn = (anywhere: boolean) => ({
    x: between(0, stage.width),
    y: anywhere ? between(0, reach) : rise ? reach + 20 : -20,
    speed: between(...spec.fall),
    sway: between(...spec.sway),
    freq: between(0.4, 1.1),
    phase: between(0, TURN),
    rot: between(0, TURN),
    spin: between(-1, 1) * (spec.spin ?? 0),
    scale: between(...spec.size),
    alpha: between(...(spec.alpha ?? [1, 1])),
    sprite: pick(spec.sprites),
  });
  const count = Math.max(4, Math.round(Math.min(spec.max, (stage.width * reach) / spec.area) * stage.amount));
  const pieces = Array.from({ length: count }, () => spawn(true));
  let time = 0;

  return {
    step(seconds: number) {
      time += seconds;
      for (const piece of pieces) {
        piece.y += piece.speed * seconds;
        piece.x += piece.sway * Math.cos(time * piece.freq + piece.phase) * seconds;
        piece.rot += piece.spin * seconds;
        if (piece.y > reach + 24 || piece.y < -24) Object.assign(piece, spawn(false));
      }
    },
    draw(g: Ground) {
      const half = spec.art / 2;
      for (const piece of pieces) {
        const wink = spec.twinkle ? 0.3 + 0.7 * (0.5 + 0.5 * Math.sin(time * spec.twinkle * TURN + piece.phase)) : 1;
        g.globalAlpha = piece.alpha * wink;
        g.save();
        g.translate(piece.x, piece.y);
        g.rotate(piece.rot);
        g.scale(piece.scale, piece.scale);
        g.drawImage(piece.sprite, -half, -half, spec.art, spec.art);
        g.restore();
      }
      g.globalAlpha = 1;
    },
  };
}

/** A soft round dab of one colour, centre to clear edge. */
/** `solid` is how far from the centre the colour stays full. */
export const dab = (color: string, size = 48, solid = 0) =>
  sprite(size, (g) => {
    const glow = g.createRadialGradient(0, 0, 0, 0, 0, size / 2);
    glow.addColorStop(0, color);
    if (solid) glow.addColorStop(solid, color);
    glow.addColorStop(1, 'transparent');
    g.fillStyle = glow;
    g.fillRect(-size / 2, -size / 2, size, size);
  });
