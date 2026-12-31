// The ten hero looks. Pieces that fall, burst or twinkle are fired through canvas-confetti (ISC,
// catdad/canvas-confetti); rain and the sun are in effects.ts.
import confetti from 'canvas-confetti';
import type { Shape } from 'canvas-confetti';
import { add, glow, rain, rand, setPlaying, sun } from './effects';
import type { Look } from './looks';

export type Ctx = { layer: HTMLElement; dark: boolean; compact: boolean };
export type Scene = { start(): void; stop(): void; tap(x: number, y: number): void };

const pick = <T>(list: T[]) => list[Math.floor(Math.random() * list.length)];
const leaf = confetti.shapeFromPath({ path: 'M10 0C20 7 20 19 10 30 0 19 0 7 10 0Z' });
const petal = confetti.shapeFromPath({ path: 'M10 0C18 4 22 14 10 24 -2 14 2 4 10 0Z' });

function still(ctx: Ctx, tint: string, effects: (layer: HTMLElement) => void = () => {}) {
  const wrap = add(ctx.layer, 'absolute inset-0');
  add(wrap, `absolute inset-0 ${tint}`);
  effects(wrap);
  const canvas = document.createElement('canvas');
  canvas.className = 'absolute inset-0 size-full';
  wrap.append(canvas);
  const fire = confetti.create(canvas, { resize: true, useWorker: false });
  const timers: number[] = [];
  return {
    wrap,
    fire: (options: confetti.Options) => void fire(options),
    every: (ms: number, action: () => void) => {
      action();
      timers.push(window.setInterval(action, ms));
    },
    scene(extra: Partial<Scene> = {}): Scene {
      return {
        start() {
          setPlaying(wrap, true);
          extra.start?.();
        },
        stop() {
          timers.splice(0).forEach(clearInterval);
          fire.reset();
          setPlaying(wrap, false);
        },
        tap: extra.tap ?? (() => {}),
      };
    },
  };
}

/** Runs `begin` each time the look starts, so a timer is never left behind. */
function make(ctx: Ctx, tint: string, begin: (kit: ReturnType<typeof still>) => void, effects?: (layer: HTMLElement) => void, tap?: (kit: ReturnType<typeof still>, x: number, y: number) => void): Scene {
  const kit = still(ctx, tint, effects);
  return kit.scene({ start: () => begin(kit), tap: tap ? (x, y) => tap(kit, x, y) : undefined });
}

const firework = (ctx: Ctx, fire: (o: confetti.Options) => void, x: number, y: number) =>
  fire({
    particleCount: ctx.compact ? 38 : 70,
    spread: 360,
    startVelocity: 28,
    ticks: 70,
    gravity: 0.8,
    decay: 0.92,
    scalar: 0.9,
    colors: ['#f5a300', '#e11d74', '#2563eb', '#10b981', '#8b5cf6'],
    origin: { x, y },
  });

const burst = (ctx: Ctx, fire: (o: confetti.Options) => void, x: number, y: number, size = 1) =>
  fire({
    particleCount: Math.round((ctx.compact ? 32 : 56) * size),
    spread: 360,
    startVelocity: rand(14, 22) * size,
    gravity: 0.45,
    decay: 0.93,
    ticks: 140,
    scalar: 1.3,
    shapes: ['circle'],
    colors: ['#ec1c8c', '#ff7a00', '#ffd400', '#18b36b', '#1e9bff', '#8b3dff'],
    origin: { x, y },
  });

const fall = (fire: (o: confetti.Options) => void, shapes: Shape[], colors: string[], scalar: [number, number], gravity = 0.35) =>
  fire({ particleCount: 1, startVelocity: 0, ticks: 520, gravity, drift: rand(-0.8, 0.8), decay: 1, flat: shapes[0] === 'circle', scalar: rand(...scalar), shapes, colors, origin: { x: rand(0, 1), y: -0.08 } });

export const scenes: Record<Look, (ctx: Ctx) => Scene> = {
  'new-year': (ctx) =>
    make(
      ctx,
      'bg-[radial-gradient(60%_55%_at_50%_0%,rgba(255,190,0,0.2),transparent)]',
      ({ fire, every }) => {
        every(1300, () => firework(ctx, fire, rand(0.1, 0.9), rand(0.1, 0.45)));
        every(5200, () => fire({ particleCount: 14, angle: pick([60, 120]), spread: 55, startVelocity: 45, ticks: 220, origin: { x: pick([0, 1]), y: 0.9 } }));
      },
      undefined,
      (kit, x, y) => firework(ctx, kit.fire, x, y),
    ),

  winter: (ctx) =>
    make(ctx, 'bg-[radial-gradient(70%_60%_at_50%_0%,rgba(147,197,253,0.28),transparent)]', ({ fire, every }) => {
      const colors = ctx.dark ? ['#ffffff', '#dbeafe'] : ['#7fb0e6', '#a9cdf3', '#c7defa'];
      every(ctx.compact ? 170 : 90, () => fall(fire, ['circle'], colors, [0.6, 1.4], 0.3));
    }),

  diwali: (ctx) => {
    let halo: HTMLElement;
    const scene = make(
      ctx,
      'bg-[radial-gradient(60%_55%_at_50%_0%,rgba(255,160,0,0.3),transparent)]',
      ({ fire, every }) => {
        const colors = ['#ffb703', '#ff8c00', '#ffd166', '#e85d04'];
        every(ctx.compact ? 150 : 80, () => fire({ particleCount: 1, angle: 90, spread: 30, flat: true, startVelocity: rand(7, 12), ticks: 260, gravity: 0.04, drift: rand(-0.4, 0.4), decay: 0.96, scalar: rand(1, 1.8), shapes: ['circle'], colors, origin: { x: rand(0, 1), y: rand(0.55, 1) } }));
      },
      (layer) => {
        halo = add(layer, 'absolute inset-x-0 top-0 h-2/3 bg-[radial-gradient(45%_70%_at_50%_0%,rgba(255,196,60,0.35),transparent)]');
      },
    );
    glow(halo!);
    return scene;
  },

  holi: (ctx) =>
    make(
      ctx,
      'bg-[radial-gradient(40%_50%_at_15%_20%,rgba(236,28,140,0.16),transparent),radial-gradient(40%_50%_at_85%_30%,rgba(30,155,255,0.16),transparent)]',
      ({ fire, every }) => {
        burst(ctx, fire, 0.3, 0.3);
        every(2400, () => burst(ctx, fire, rand(0.12, 0.88), rand(0.18, 0.6)));
      },
      undefined,
      (kit, x, y) => burst(ctx, kit.fire, x, y, 1.4),
    ),

  eid: (ctx) => {
    let moon: HTMLElement;
    const scene = make(
      ctx,
      'bg-[radial-gradient(45%_60%_at_85%_0%,rgba(16,185,129,0.2),transparent)]',
      ({ fire, every }) => {
        const colors = ctx.dark ? ['#fde68a', '#ffffff', '#fcd34d'] : ['#d99a00', '#f4c430', '#c98a00'];
        every(ctx.compact ? 320 : 190, () => fire({ particleCount: 1, startVelocity: 0, gravity: 0, ticks: 220, flat: true, scalar: rand(0.8, 1.7), shapes: ['star'], colors, origin: { x: rand(0, 1), y: rand(0.02, 0.85) } }));
      },
      (layer) => {
        moon = add(layer, 'absolute end-[10%] top-8 size-14 -rotate-12 rounded-full shadow-[inset_-12px_-2px_0_0_#e0a800] drop-shadow-[0_0_14px_rgba(255,200,0,0.55)]');
      },
    );
    glow(moon!);
    return scene;
  },

  summer: (ctx) => make(ctx, 'bg-[radial-gradient(50%_55%_at_100%_0%,rgba(255,190,0,0.32),transparent)]', () => {}, sun),

  monsoon: (ctx) => make(ctx, 'bg-linear-to-b from-slate-500/10 to-transparent', () => {}, (layer) => rain(layer, ctx.compact ? 22 : 44, ctx.dark)),

  autumn: (ctx) =>
    make(ctx, 'bg-[radial-gradient(60%_55%_at_50%_0%,rgba(234,120,20,0.2),transparent)]', ({ fire, every }) => {
      const colors = ['#c2410c', '#d97706', '#b45309', '#dc2626', '#a16207'];
      every(ctx.compact ? 420 : 230, () => fall(fire, [leaf], colors, [3, 4.5], 0.3));
    }),

  spring: (ctx) =>
    make(ctx, 'bg-[radial-gradient(60%_55%_at_50%_0%,rgba(244,114,182,0.2),transparent)]', ({ fire, every }) => {
      const colors = ['#f9a8d4', '#fbcfe8', '#f472b6', '#fda4af'];
      every(ctx.compact ? 420 : 240, () => fall(fire, [petal], colors, [2.4, 3.8], 0.28));
    }),

  'national-day': (ctx) =>
    make(ctx, 'bg-[linear-gradient(90deg,rgba(255,153,51,0.14),transparent_35%,transparent_65%,rgba(19,136,8,0.12))]', ({ fire, every }) => {
      const colors = ctx.dark ? ['#ff9933', '#ffffff', '#2ea043'] : ['#ff9933', '#1e3a8a', '#138808'];
      every(ctx.compact ? 420 : 260, () => fire({ particleCount: 1, startVelocity: 0, ticks: 480, gravity: 0.3, drift: rand(-0.6, 0.6), scalar: rand(0.8, 1.2), shapes: ['square'], colors, origin: { x: rand(0, 1), y: -0.05 } }));
    }),
};
