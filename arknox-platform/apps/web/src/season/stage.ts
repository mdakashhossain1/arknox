// The canvas a seasonal look is drawn on: sizes, the pointer and the frame loop. A look only
// draws; it never moves the page, and the text always stays above it.

export type Ledge = { x: number; y: number; w: number };
export type Pointer = { x: number; y: number; vx: number; vy: number; inside: boolean; idle: number };
export type Ground = CanvasRenderingContext2D;

export type Stage = {
  width: number;
  height: number;
  dark: boolean;
  /** Share of the moving pieces to draw: lower on a weak device. */
  amount: number;
  /** Seconds the look has been running. */
  time: number;
  pointer: Pointer;
  /** Top edges of the buttons and cards, for things that settle on them. */
  ledges: Ledge[];
};

export type Scene = {
  /** Still scenery, painted once per size and theme. */
  scenery(g: Ground): void;
  step(seconds: number): void;
  /** `behind` is under the text; `front` is for small trims on the ledges. */
  draw(behind: Ground, front: Ground): void;
  tap(x: number, y: number): void;
};

const clamp = (value: number, low: number, high: number) => Math.max(low, Math.min(high, value));

/** Frames between speed checks, and the frame time in ms that counts as slow. */
const CHECK = 40;
const SLOW = 23;

export function openStage(host: HTMLElement, box: HTMLElement, makeScene: (stage: Stage) => Scene) {
  const add = (className: string) => {
    const canvas = document.createElement('canvas');
    // The fade is on each canvas: on the box it would lift the picture above the page's content.
    canvas.className = `absolute inset-0 size-full opacity-0 transition-opacity duration-700 motion-reduce:transition-none ${className}`;
    box.append(canvas);
    return canvas.getContext('2d')!;
  };
  const still = add('-z-20');
  const behind = add('-z-10');
  const front = add('z-10');
  const theme = matchMedia('(prefers-color-scheme: dark)');
  const isDark = () => (document.documentElement.dataset.theme ? document.documentElement.dataset.theme === 'dark' : theme.matches);
  const pointer: Pointer = { x: 0, y: 0, vx: 0, vy: 0, inside: false, idle: 1 };
  const stage: Stage = { width: 0, height: 0, dark: isDark(), amount: 1, time: 0, pointer, ledges: [] };

  let scene: Scene | undefined;
  let moving = false;
  let visible = true;
  let frame = 0;
  let last = 0;
  let ease = 0; // 1: fewer pixels, 2: fewer pieces too
  let frames = 0;
  let spent = 0;

  const paint = () => {
    behind.clearRect(0, 0, stage.width, stage.height);
    front.clearRect(0, 0, stage.width, stage.height);
    scene?.draw(behind, front);
  };

  /** Sizes the canvases and paints; `fresh` also starts the look again. */
  const build = (fresh = true) => {
    const area = box.getBoundingClientRect();
    if (!area.width) return;
    stage.width = Math.round(area.width);
    stage.height = Math.round(area.height);
    stage.dark = isDark();
    stage.amount = ease === 2 ? 0.55 : 1;
    const ratio = Math.min(ease ? 1 : stage.width < 640 ? 1.5 : 2, devicePixelRatio || 1);
    for (const g of [still, behind, front]) {
      g.canvas.width = stage.width * ratio;
      g.canvas.height = stage.height * ratio;
      g.setTransform(ratio, 0, 0, ratio, 0, 0);
      g.canvas.classList.remove('opacity-0');
    }
    stage.ledges = [...host.querySelectorAll('[data-ledge]')].map((element) => {
      const edge = element.getBoundingClientRect();
      return { x: edge.left - area.left + 3, y: edge.top - area.top, w: edge.width - 6 };
    });
    if (fresh || !scene) scene = makeScene(stage);
    scene.scenery(still);
    frames = spent = 0;
    paint();
  };

  const tick = (now: number) => {
    frame = requestAnimationFrame(tick);
    const gap = now - last;
    last = now;
    if (gap < 200) {
      frames++;
      spent += gap;
    }
    if (frames === CHECK) {
      const slow = spent / frames > SLOW;
      frames = spent = 0;
      if (slow && ease < 2) {
        ease++;
        build(ease === 2);
        return;
      }
    }
    const seconds = clamp(gap / 1000, 0.001, 0.034);
    stage.time += seconds;
    pointer.idle += seconds;
    if (pointer.idle > 0.05) {
      pointer.vx *= Math.exp(-9 * seconds);
      pointer.vy *= Math.exp(-9 * seconds);
    }
    scene?.step(seconds);
    paint();
  };

  // Runs only while it can be seen, to save the battery.
  const run = () => {
    const go = moving && visible && !document.hidden;
    if (go && !frame) {
      last = performance.now();
      frame = requestAnimationFrame(tick);
    } else if (!go && frame) {
      cancelAnimationFrame(frame);
      frame = 0;
    }
  };

  const move = (event: PointerEvent) => {
    const area = box.getBoundingClientRect();
    const x = event.clientX - area.left;
    const y = event.clientY - area.top;
    const seconds = Math.max(0.008, pointer.idle);
    if (pointer.inside && seconds < 0.2) {
      pointer.vx = pointer.vx * 0.6 + clamp((x - pointer.x) / seconds, -2400, 2400) * 0.4;
      pointer.vy = pointer.vy * 0.6 + clamp((y - pointer.y) / seconds, -2400, 2400) * 0.4;
    }
    Object.assign(pointer, { x, y, inside: true, idle: 0 });
  };
  const leave = () => Object.assign(pointer, { inside: false, vx: 0, vy: 0 });

  host.addEventListener('pointermove', move, { passive: true });
  host.addEventListener('pointerdown', move, { passive: true });
  // A click, not a press: a press also begins every scroll on a phone. `detail` is 0 for the keyboard.
  host.addEventListener('click', (event) => {
    if (!moving || !event.detail || (event.target as Element).closest('[data-season-pause]')) return;
    const area = box.getBoundingClientRect();
    scene?.tap(event.clientX - area.left, event.clientY - area.top);
  });
  host.addEventListener('pointerup', (event) => event.pointerType !== 'mouse' && leave(), { passive: true });
  host.addEventListener('pointercancel', leave, { passive: true });
  host.addEventListener('pointerleave', leave, { passive: true });
  document.addEventListener('visibilitychange', run);
  theme.addEventListener('change', () => build());
  new MutationObserver(() => build()).observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
  new IntersectionObserver((entries) => {
    visible = entries.at(-1)!.isIntersecting;
    run();
  }).observe(box);
  // Runs once at the start too, so it also builds the first picture.
  let size = '';
  new ResizeObserver(() => {
    const now = `${box.offsetWidth}x${box.offsetHeight}`;
    if (now === size) return;
    size = now;
    build();
  }).observe(box);

  return {
    setMoving(on: boolean) {
      moving = on;
      run();
    },
  };
}
