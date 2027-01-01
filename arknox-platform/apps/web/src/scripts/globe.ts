import type { COBEOptions } from 'cobe';

type Place = { lat: number; lon: number; hub: boolean };
type P3 = [number, number, number];

const LOOP_SPEED = 0.16;
const GLOBE_SCALE = 1;
const SPHERE = 0.8;

const vec = (lat: number, lon: number): P3 => {
  const f = (lat * Math.PI) / 180;
  const l = (lon * Math.PI) / 180 - Math.PI;
  return [-Math.cos(f) * Math.cos(l), Math.sin(f), Math.cos(f) * Math.sin(l)];
};
const normalize = (v: P3): P3 => {
  const n = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};
const lerp3 = (a: P3, b: P3, t: number): P3 => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];

const view = (m: P3, phi: number, theta: number): P3 => {
  const c = Math.cos(theta);
  const e = Math.sin(theta);
  const d = Math.cos(phi);
  const f = Math.sin(phi);
  return [d * m[0] + f * m[2], f * e * m[0] + c * m[1] - d * e * m[2], -f * c * m[0] + e * m[1] + d * c * m[2]];
};

const luminance = (css: string) => {
  const c = document.createElement('canvas');
  c.width = 1;
  c.height = 1;
  const ctx = c.getContext('2d', { willReadFrequently: true });
  if (!ctx) return 1;
  ctx.fillStyle = css;
  ctx.fillRect(0, 0, 1, 1);
  const [r, g, b] = ctx.getImageData(0, 0, 1, 1).data;
  return (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
};

const start = async (section: HTMLElement) => {
  const { default: createGlobe } = await import('cobe');
  const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const mount = section.querySelector<HTMLElement>('[data-globe-mount]')!;
  const avatars = [...section.querySelectorAll<HTMLElement>('[data-globe-av]')];
  const places: Place[] = JSON.parse(section.dataset.globePlaces || '[]');
  const arcPairs: [number, number][] = JSON.parse(section.dataset.globeArcs || '[]');
  const hubs = places.map((p, i) => (p.hub ? i : -1)).filter((i) => i >= 0);
  const cityVecs = places.map((p) => vec(p.lat, p.lon));

  const globeCanvas = document.createElement('canvas');
  globeCanvas.className = 'absolute';
  globeCanvas.style.opacity = '0';
  globeCanvas.style.transition = 'opacity 0.8s';
  const arcCanvas = document.createElement('canvas');
  arcCanvas.className = 'pointer-events-none absolute inset-0';
  mount.append(globeCanvas, arcCanvas);
  const arcCtx = arcCanvas.getContext('2d');
  if (!arcCtx) return;

  let w = 0;
  let h = 0;
  let R = 1;
  let S = 1;
  let cxs = 0;
  let cys = 0;
  let dpr = 1;
  let mobile = false;
  let hovered = -1;
  let spin = 3.3;
  let spinVel = 0;
  let tilt = 0.42;
  let tiltOffset = 0;
  let time = 0.6;
  let visible = true;
  let last = performance.now();
  let frame = 0;
  let dark = true;
  let fg = '#fff';
  let globe: ReturnType<typeof import('cobe').default> | null = null;
  let dragging: { x: number; last: number } | null = null;
  const pointer = { y: -9999, active: false };

  const sizeFor = (i: number) => (hubs.includes(i) ? 88 : 54) * (mobile ? 0.7 : 1);
  const theta = () => tilt + tiltOffset;

  const config = (): COBEOptions => ({
    width: S * dpr,
    height: S * dpr,
    onRender: (state) => {
      state.phi = spin;
      state.theta = theta();
    },
    devicePixelRatio: 1,
    phi: spin,
    theta: theta(),
    dark: dark ? 1 : 0,
    diffuse: dark ? 3 : 0.4,
    mapSamples: 16000,
    mapBrightness: dark ? 6 : 1.2,
    baseColor: dark ? [0.3, 0.3, 0.33] : [1, 1, 1],
    markerColor: [1, 0.48, 0.24],
    glowColor: dark ? [0.12, 0.12, 0.16] : [1, 1, 1],
    scale: GLOBE_SCALE,
    markers: places.map((p) => ({ location: [p.lat, p.lon], size: p.hub ? 0.1 : 0.06 })),
  });

  const build = () => {
    globe?.destroy();
    globeCanvas.width = S * dpr;
    globeCanvas.height = S * dpr;
    globeCanvas.style.width = `${S}px`;
    globeCanvas.style.height = `${S}px`;
    globeCanvas.style.left = `${cxs - S / 2}px`;
    globeCanvas.style.top = `${cys - S / 2}px`;
    globe = createGlobe(globeCanvas, config());
    globeCanvas.style.opacity = '1';
  };

  const readTheme = () => {
    const cs = getComputedStyle(section);
    fg = cs.color;
    const nextDark = luminance(cs.backgroundColor) < 0.5;
    if (nextDark !== dark) {
      dark = nextDark;
      if (globe) build();
    }
  };

  const layout = () => {
    const rect = section.getBoundingClientRect();
    w = rect.width;
    h = rect.height;
    mobile = w < 768;
    dpr = Math.min(2, window.devicePixelRatio || 1);
    R = mobile ? Math.min(w * 0.64, h * 0.4) : Math.min(w * 0.3, h * 0.4);
    S = (2 * R) / (SPHERE * GLOBE_SCALE);
    cxs = w / 2;
    cys = h * (mobile ? 0.56 : 0.47) + R;
    arcCanvas.width = Math.round(w * dpr);
    arcCanvas.height = Math.round(h * dpr);
    arcCanvas.style.width = `${w}px`;
    arcCanvas.style.height = `${h}px`;
    readTheme();
    build();
  };

  const project = (m: P3): P3 => {
    const v = view(m, spin, theta());
    return [cxs + v[0] * R, cys - v[1] * R, v[2]];
  };

  const arcPaths = arcPairs.map(([a, b], k) => {
    const va = cityVecs[a];
    const vb = cityVecs[b];
    const dot = Math.min(1, Math.max(-1, va[0] * vb[0] + va[1] * vb[1] + va[2] * vb[2]));
    const lift = 0.03 + (Math.acos(dot) / Math.PI) * 0.13;
    const pts: P3[] = [];
    for (let s = 0; s <= 48; s++) {
      const t = s / 48;
      const p = normalize(lerp3(va, vb, t));
      const r = 1 + Math.sin(Math.PI * t) * lift;
      pts.push([p[0] * r, p[1] * r, p[2] * r]);
    }
    return { a, b, pts, speed: LOOP_SPEED + (k % 4) * 0.035, off: (k * 0.37) % 1 };
  });

  const drawArcs = () => {
    arcCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
    arcCtx.clearRect(0, 0, w, h);
    arcCtx.lineCap = 'round';
    arcCtx.strokeStyle = fg;
    for (const arc of arcPaths) {
      const state = hovered < 0 ? 0 : hovered === arc.a || hovered === arc.b ? 1 : -1;
      const base = state > 0 ? 0.7 : state < 0 ? 0.05 : 0.28;
      const head = ((time * arc.speed + arc.off) % 1) * 1.3;
      const screen = arc.pts.map(project);
      for (let s = 1; s < screen.length; s++) {
        const p = screen[s - 1];
        const q = screen[s];
        const facing = Math.min(p[2], q[2]);
        const vis = Math.min(1, Math.max(0, (facing + 0.35) / 0.6));
        if (vis <= 0) continue;
        const t = s / (screen.length - 1);
        const behind = head - t;
        const pulse = behind >= 0 ? Math.min(1, Math.max(0, 1 - behind / 0.22)) : 0;
        const a = (base + pulse * (state < 0 ? 0.15 : 0.85)) * vis;
        arcCtx.globalAlpha = Math.min(1, a);
        arcCtx.lineWidth = 1.6;
        arcCtx.beginPath();
        arcCtx.moveTo(p[0], p[1]);
        arcCtx.lineTo(q[0], q[1]);
        arcCtx.stroke();
      }
    }
    arcCtx.globalAlpha = 1;
  };

  const placeAvatars = () => {
    cityVecs.forEach((cv, i) => {
      const el = avatars[i];
      if (!el) return;
      const [sx, sy, facing] = project(cv);
      const show = facing > 0.2 && sy < h + 40;
      const depth = 0.62 + 0.38 * Math.min(1, Math.max(0, facing));
      const s = sizeFor(i) * depth;
      el.style.width = `${s}px`;
      el.style.height = `${s}px`;
      el.style.transform = `translate3d(${sx - s / 2}px, ${sy - s / 2}px, 0)`;
      el.style.opacity = show ? `${Math.min(1, (facing - 0.2) * 5)}` : '0';
      el.style.pointerEvents = show && facing > 0.3 ? 'auto' : 'none';
      el.style.zIndex = `${Math.round(facing * 100)}`;
    });
  };

  const render = () => {
    drawArcs();
    placeAvatars();
  };

  const tick = (now: number) => {
    const dt = Math.min(0.05, (now - last) / 1000);
    last = now;
    if (visible) {
      if (!reduce) {
        time += dt;
        if (!dragging) {
          spinVel *= 0.94;
          spin += (-0.07 + spinVel) * dt * (hovered >= 0 ? 0.15 : 1);
        }
        const target = pointer.active ? (pointer.y / h - 0.5) * 0.12 : 0;
        tiltOffset += (target - tiltOffset) * 0.04;
      }
      if (++frame % 90 === 0) readTheme();
      render();
    }
    requestAnimationFrame(tick);
  };

  const linked = (i: number) => {
    const set = new Set<number>([i]);
    arcPairs.forEach(([a, b]) => {
      if (a === i) set.add(b);
      if (b === i) set.add(a);
    });
    return set;
  };
  const setHover = (i: number) => {
    hovered = i;
    const lit = i >= 0 ? linked(i) : null;
    if (i >= 0) section.dataset.hover = '';
    else delete section.dataset.hover;
    avatars.forEach((el, k) => {
      if (k === i) el.dataset.show = '';
      else delete el.dataset.show;
      if (lit && !lit.has(k)) el.dataset.dim = '';
      else delete el.dataset.dim;
    });
  };
  avatars.forEach((el, i) => {
    el.addEventListener('pointerenter', () => setHover(i));
    el.addEventListener('pointerleave', () => setHover(-1));
  });

  const onMove = (e: PointerEvent) => {
    const rect = section.getBoundingClientRect();
    const px = e.clientX - rect.left;
    pointer.y = e.clientY - rect.top;
    pointer.active = px >= 0 && pointer.y >= 0 && px <= w && pointer.y <= h;
    if (dragging) {
      const dx = e.clientX - dragging.x;
      dragging.x = e.clientX;
      spin += (dx / R) * 1.1;
      spinVel = ((dx / R) * 1.1) / Math.max(0.016, (performance.now() - dragging.last) / 1000);
      spinVel = Math.max(-2, Math.min(2, spinVel));
      dragging.last = performance.now();
    }
    if (reduce) render();
  };
  const onDown = (e: PointerEvent) => {
    const target = e.target as HTMLElement | null;
    if (target?.closest('a,button')) return;
    const rect = section.getBoundingClientRect();
    if (e.clientY - rect.top < cys - R) return;
    dragging = { x: e.clientX, last: performance.now() };
    section.style.cursor = 'grabbing';
  };
  const onUp = () => {
    dragging = null;
    section.style.cursor = '';
  };
  const onLeave = () => {
    pointer.active = false;
  };

  layout();
  render();
  new ResizeObserver(() => {
    layout();
    render();
  }).observe(section);
  new IntersectionObserver(([entry]) => {
    visible = entry.isIntersecting;
  }).observe(section);
  window.addEventListener('pointermove', onMove, { passive: true });
  window.addEventListener('pointerup', onUp);
  section.addEventListener('pointerdown', onDown);
  document.addEventListener('pointerleave', onLeave);
  requestAnimationFrame(tick);
};

for (const section of document.querySelectorAll<HTMLElement>('[data-globe]')) {
  const observer = new IntersectionObserver(
    ([entry]) => {
      if (!entry.isIntersecting) return;
      observer.disconnect();
      start(section);
    },
    { rootMargin: '600px 0px' },
  );
  observer.observe(section);
}
