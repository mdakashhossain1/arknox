type P = { x: number; y: number };
type Rect = { x: number; y: number; w: number; h: number };
type Geo = { w: number; h: number; head: Rect; cta: Rect };
type Leg = { kind: 'draw'; t0: number; t1: number; pts: P[] } | { kind: 'move'; t0: number; t1: number; to: P };
type Service = { name: string; image: string };
type GNode = { id: number; x: number; y: number; vx: number; vy: number; r: number; person: number; degree: number; born: number; dying: number };
type GEdge = { a: number; b: number; born: number; intro: boolean };
type Spark = { e: GEdge; t: number; speed: number; from: number };

const LOOP = 9;
const PARK = 6.2;
const INK_OUT = 7.8;
const SVG_NS = 'http://www.w3.org/2000/svg';

const lerp = (a: number, b: number, u: number) => a + (b - a) * u;
const clamp01 = (u: number) => Math.min(1, Math.max(0, u));

const bezier = (x1: number, y1: number, x2: number, y2: number) => {
  const cx = 3 * x1;
  const bx = 3 * (x2 - x1) - cx;
  const ax = 1 - cx - bx;
  const cy = 3 * y1;
  const by = 3 * (y2 - y1) - cy;
  const ay = 1 - cy - by;
  const sampleX = (t: number) => ((ax * t + bx) * t + cx) * t;
  const sampleY = (t: number) => ((ay * t + by) * t + cy) * t;
  const slopeX = (t: number) => (3 * ax * t + 2 * bx) * t + cx;
  return (x: number) => {
    if (x <= 0) return 0;
    if (x >= 1) return 1;
    let t = x;
    for (let i = 0; i < 8; i++) {
      const err = sampleX(t) - x;
      if (Math.abs(err) < 1e-5) break;
      const d = slopeX(t);
      if (Math.abs(d) < 1e-6) break;
      t -= err / d;
    }
    return sampleY(t);
  };
};
const glide = bezier(0.45, 0, 0.3, 1);

const wobble = (pts: P[], amp: number, waves: number): P[] =>
  pts.map((p, i) => {
    const prev = pts[Math.max(0, i - 1)];
    const next = pts[Math.min(pts.length - 1, i + 1)];
    const dx = next.x - prev.x;
    const dy = next.y - prev.y;
    const len = Math.hypot(dx, dy) || 1;
    const u = i / (pts.length - 1);
    const off = amp * Math.sin(u * Math.PI * 2 * waves) * Math.sin(u * Math.PI);
    return { x: p.x - (dy / len) * off, y: p.y + (dx / len) * off };
  });

const loop = (c: P, rx: number, ry: number, n = 80): P[] =>
  Array.from({ length: n + 1 }, (_, i) => {
    const u = i / n;
    const a = -Math.PI * 0.15 + u * Math.PI * 2.18;
    const grow = 1 + 0.06 * u;
    return { x: c.x + Math.cos(a) * rx * grow, y: c.y + Math.sin(a) * ry * grow - 4 * u };
  });

const curve = (a: P, ctrl: P, b: P, n = 40): P[] =>
  Array.from({ length: n + 1 }, (_, i) => {
    const u = i / n;
    return {
      x: (1 - u) ** 2 * a.x + 2 * (1 - u) * u * ctrl.x + u * u * b.x,
      y: (1 - u) ** 2 * a.y + 2 * (1 - u) * u * ctrl.y + u * u * b.y,
    };
  });

const measureLine = (pts: P[]) => {
  const cum = [0];
  for (let i = 1; i < pts.length; i++) cum.push(cum[i - 1] + Math.hypot(pts[i].x - pts[i - 1].x, pts[i].y - pts[i - 1].y));
  return cum;
};

const pointAt = (pts: P[], cum: number[], u: number): P => {
  const target = cum[cum.length - 1] * clamp01(u);
  let i = 1;
  while (i < cum.length - 1 && cum[i] < target) i++;
  const span = cum[i] - cum[i - 1] || 1;
  const k = (target - cum[i - 1]) / span;
  return { x: lerp(pts[i - 1].x, pts[i].x, k), y: lerp(pts[i - 1].y, pts[i].y, k) };
};

const toD = (pts: P[]) => pts.map((p, i) => `${i ? 'L' : 'M'}${p.x.toFixed(1)} ${p.y.toFixed(1)}`).join(' ');
const progress = (t: number, t0: number, t1: number) => glide(clamp01((t - t0) / (t1 - t0)));

const positionAt = (start: P, legs: Leg[], t: number): P => {
  let pos = start;
  for (const leg of legs) {
    const end = leg.kind === 'draw' ? leg.pts[leg.pts.length - 1] : leg.to;
    if (t >= leg.t1) {
      pos = end;
      continue;
    }
    if (t <= leg.t0) return pos;
    const u = progress(t, leg.t0, leg.t1);
    if (leg.kind === 'draw') return pointAt(leg.pts, measureLine(leg.pts), u);
    return { x: lerp(pos.x, end.x, u), y: lerp(pos.y, end.y, u) };
  }
  return pos;
};

const buildScene = (g: Geo) => {
  const mobile = g.w < 768;
  const meet = { x: g.head.x + g.head.w / 2, y: Math.max(28, g.head.y - (mobile ? 26 : 40)) };
  const aStart = { x: mobile ? g.w * 0.06 : Math.max(16, g.head.x - 30), y: mobile ? meet.y + 22 : g.head.y + g.head.h * 0.5 };
  const jStart = { x: mobile ? g.w * 0.9 : g.head.x + g.head.w + 30, y: mobile ? meet.y + 18 : g.head.y + g.head.h * 0.35 };
  const aMeet = { x: meet.x - 18, y: meet.y + 4 };
  const jMeet = { x: meet.x + 18, y: meet.y - 2 };
  const amp = mobile ? 8 : 12;
  const arc = (from: P, to: P) => ({ x: from.x + (to.x - from.x) * 0.15, y: Math.min(from.y, to.y) - (mobile ? 6 : 50) });

  const c = { x: g.cta.x + g.cta.w / 2, y: g.cta.y + g.cta.h / 2 };
  const rx = g.cta.w / 2 + (mobile ? 12 : 20);
  const ry = g.cta.h / 2 + 12;
  const ring = loop(c, rx, ry);

  const tip = { x: c.x - rx * 0.62, y: c.y + ry * 0.95 };
  const tail = { x: Math.max(16, c.x - rx - (mobile ? 20 : 120)), y: tip.y + (mobile ? 70 : 60) };
  const shaft = curve(tail, { x: tail.x + 10, y: tip.y + 10 }, tip);
  const back = shaft[shaft.length - 4];
  const dir = Math.atan2(tip.y - back.y, tip.x - back.x) + Math.PI;
  const arm = (turn: number): P[] => [tip, { x: tip.x + Math.cos(dir + turn) * 15, y: tip.y + Math.sin(dir + turn) * 15 }];
  const headA = arm(0.5);
  const headB = arm(-0.5);

  const allison: Leg[] = [
    { kind: 'draw', t0: 0.4, t1: 2.5, pts: wobble(curve(aStart, arc(aStart, aMeet), aMeet, 80), amp, 3) },
    { kind: 'move', t0: 2.55, t1: 2.72, to: { x: meet.x - 4, y: meet.y + 2 } },
    { kind: 'move', t0: 2.72, t1: 3.1, to: { x: meet.x - 34, y: meet.y + 12 } },
    { kind: 'move', t0: 3.4, t1: 4.3, to: tail },
    { kind: 'draw', t0: 4.5, t1: 5.4, pts: shaft },
    { kind: 'draw', t0: 5.45, t1: 5.7, pts: headA },
    { kind: 'move', t0: 5.7, t1: 5.8, to: headB[0] },
    { kind: 'draw', t0: 5.8, t1: 6.05, pts: headB },
    { kind: 'move', t0: 8.1, t1: 8.95, to: aStart },
  ];
  const jessica: Leg[] = [
    { kind: 'draw', t0: 0.6, t1: 2.5, pts: wobble(curve(jStart, arc(jStart, jMeet), jMeet, 80), amp, 2.5) },
    { kind: 'move', t0: 2.55, t1: 2.72, to: { x: meet.x + 4, y: meet.y } },
    { kind: 'move', t0: 2.72, t1: 3.1, to: { x: meet.x + 32, y: meet.y - 10 } },
    { kind: 'move', t0: 3.2, t1: 3.75, to: ring[0] },
    { kind: 'draw', t0: 3.8, t1: 5.0, pts: ring },
    { kind: 'move', t0: 5.1, t1: 5.9, to: { x: c.x + rx * 0.35, y: c.y + ry + 22 } },
    { kind: 'move', t0: 8.1, t1: 8.95, to: jStart },
  ];
  return { meet, aStart, jStart, allison, jessica };
};

const interp = (t: number, xs: number[], ys: number[]) => {
  if (t <= xs[0]) return ys[0];
  for (let i = 1; i < xs.length; i++) {
    if (t <= xs[i]) return lerp(ys[i - 1], ys[i], (t - xs[i - 1]) / (xs[i] - xs[i - 1] || 1));
  }
  return ys[ys.length - 1];
};

const rand = (seed: number) => {
  let s = seed;
  return () => {
    s = (s * 16807) % 2147483647;
    return (s - 1) / 2147483646;
  };
};

const init = (section: HTMLElement) => {
  const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const canvas = section.querySelector<HTMLCanvasElement>('[data-op-canvas]')!;
  const content = section.querySelector<HTMLElement>('[data-op-content]')!;
  const head = section.querySelector<HTMLElement>('[data-op-head]')!;
  const cta = section.querySelector<HTMLElement>('[data-op-cta]')!;
  const svg = section.querySelector<SVGSVGElement>('[data-op-ink]')!;
  const burst = svg.querySelector<SVGGElement>('[data-op-burst]')!;
  const cursorEls = [...section.querySelectorAll<HTMLElement>('[data-op-cursor]')];
  const youEl = section.querySelector<HTMLElement>('[data-op-you]')!;
  const inks = ['#f43f5e', '#0284c7'];
  const services: Service[] = JSON.parse(section.querySelector('[data-op-data]')!.textContent || '[]');
  const images = services.map((s) => {
    const img = new Image();
    img.src = s.image;
    return img;
  });
  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  let visible = true;
  let geo: Geo | null = null;
  let scene: ReturnType<typeof buildScene> | null = null;
  let inkEls: { el: SVGPathElement; leg: Extract<Leg, { kind: 'draw' }>; len: number }[] = [];
  let clockStart: number | null = null;
  const pointer = { x: -9999, y: -9999 };
  const spring = cursorEls.map(() => ({ x: 0, y: 0, vx: 0, vy: 0 }));
  let lastFrame = performance.now();

  const measure = () => {
    const box = section.getBoundingClientRect();
    const rel = (el: HTMLElement): Rect => {
      const r = el.getBoundingClientRect();
      return { x: r.left - box.left, y: r.top - box.top, w: r.width, h: r.height };
    };
    geo = { w: box.width, h: box.height, head: rel(head), cta: rel(cta) };
    scene = buildScene(geo);
    svg.setAttribute('width', String(geo.w));
    svg.setAttribute('height', String(geo.h));
    svg.setAttribute('viewBox', `0 0 ${geo.w} ${geo.h}`);
    for (const { el } of inkEls) el.remove();
    inkEls = [];
    const legsList = [scene.allison, scene.jessica];
    legsList.forEach((legs, who) => {
      for (const leg of legs) {
        if (leg.kind !== 'draw') continue;
        const el = document.createElementNS(SVG_NS, 'path');
        const len = measureLine(leg.pts).at(-1)!;
        el.setAttribute('d', toD(leg.pts));
        el.setAttribute('fill', 'none');
        el.setAttribute('stroke', inks[who]);
        el.setAttribute('stroke-width', '3');
        el.setAttribute('stroke-linecap', 'round');
        el.setAttribute('stroke-linejoin', 'round');
        el.setAttribute('stroke-dasharray', `${len} ${len + 10}`);
        svg.insertBefore(el, burst);
        inkEls.push({ el, leg, len });
      }
    });
    burst.setAttribute('data-at', `${scene.meet.x},${scene.meet.y + 4}`);
    if (burst.childElementCount === 0) {
      burst.setAttribute('stroke', '#f59e0b');
      burst.setAttribute('stroke-width', '3');
      burst.setAttribute('stroke-linecap', 'round');
      for (let i = 0; i < 7; i++) {
        const a = -Math.PI / 2 + (i - 3) * 0.45;
        const line = document.createElementNS(SVG_NS, 'line');
        line.setAttribute('x1', String(Math.cos(a) * 14));
        line.setAttribute('y1', String(Math.sin(a) * 14));
        line.setAttribute('x2', String(Math.cos(a) * 26));
        line.setAttribute('y2', String(Math.sin(a) * 26));
        burst.appendChild(line);
      }
    }
  };

  const paintDoodles = (t: number, dt: number) => {
    if (!scene) return;
    for (const { el, leg, len } of inkEls) {
      const offset = t >= INK_OUT + 0.5 ? len : len * (1 - progress(t, leg.t0, leg.t1));
      const opacity = t < leg.t0 ? 0 : clamp01(1 - (t - INK_OUT) / 0.4);
      el.style.strokeDashoffset = String(offset);
      el.style.opacity = String(opacity);
    }
    const s = interp(t, [0, 2.68, 3.15, LOOP], [0.4, 0.4, 1.25, 1.25]);
    const o = interp(t, [0, 2.66, 2.72, 3.0, 3.25, LOOP], [0, 0, 1, 1, 0, 0]);
    burst.setAttribute('transform', `translate(${scene.meet.x} ${scene.meet.y + 4}) scale(${s})`);
    burst.setAttribute('opacity', String(o));

    [[scene.aStart, scene.allison], [scene.jStart, scene.jessica]].forEach(([start, legs], i) => {
      const base = positionAt(start as P, legs as Leg[], t);
      const dx = base.x - pointer.x;
      const dy = base.y - pointer.y;
      const d = Math.hypot(dx, dy);
      let tx = 0;
      let ty = 0;
      if (d <= 110 && d !== 0) {
        const f = ((110 - d) / 110) * 46;
        tx = (dx / d) * f;
        ty = (dy / d) * f;
      }
      const sp = spring[i];
      const steps = Math.max(1, Math.ceil(dt / 0.008));
      const h = dt / steps;
      for (let k = 0; k < steps; k++) {
        sp.vx += (220 * (tx - sp.x) - 22 * sp.vx) * h;
        sp.vy += (220 * (ty - sp.y) - 22 * sp.vy) * h;
        sp.x += sp.vx * h;
        sp.y += sp.vy * h;
      }
      cursorEls[i].style.transform = `translate(${base.x + sp.x}px, ${base.y + sp.y}px)`;
    });
  };

  const random = rand(41);
  let w = 0;
  let h = 0;
  let dpr = 1;
  let compact = false;
  let cx = 0;
  let cy = 0;
  let scale = 1;
  let wall = 0;
  let fg = '#000';
  let bgColor = '#fff';
  let font = 'sans-serif';
  let time = 0;
  let nextJoin = 1.2;
  let nextIntro = 2.6;
  let personCursor = 0;
  let uid = 0;
  const gp = { x: -9999, y: -9999, active: false };
  let drag: { node: GNode; ox: number; oy: number } | null = null;
  let hover: GNode | null = null;
  const nodes: GNode[] = [];
  const edges: GEdge[] = [];
  const sparks: Spark[] = [];
  const byId = new Map<number, GNode>();

  const readTheme = () => {
    const cs = getComputedStyle(section);
    fg = cs.color || fg;
    bgColor = cs.backgroundColor || bgColor;
    font = cs.fontFamily || font;
  };
  new MutationObserver(readTheme).observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
  window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', readTheme);
  const maxNodes = () => (compact ? 52 : 96);

  const addNode = (person: number, near?: GNode) => {
    const angle = random() * Math.PI * 2;
    const dist = near ? 30 + random() * 20 : random() * 120;
    const node: GNode = { id: uid++, x: (near ? near.x : cx) + Math.cos(angle) * dist, y: (near ? near.y : cy) + Math.sin(angle) * dist, vx: 0, vy: 0, r: 0, person, degree: 0, born: time, dying: -1 };
    nodes.push(node);
    byId.set(node.id, node);
    return node;
  };
  const connected = (a: number, b: number) => edges.some((e) => (e.a === a && e.b === b) || (e.a === b && e.b === a));
  const link = (a: GNode, b: GNode, intro = false) => {
    if (a === b || connected(a.id, b.id)) return null;
    const e: GEdge = { a: a.id, b: b.id, born: time, intro };
    edges.push(e);
    a.degree++;
    b.degree++;
    return e;
  };
  const pick = (exclude?: GNode) => {
    const pool = nodes.filter((n) => n.dying < 0 && n !== exclude);
    const total = pool.reduce((s, n) => s + (n.degree + 1) * (n.person >= 0 ? 2.4 : 1), 0);
    let r = random() * total;
    for (const n of pool) {
      r -= (n.degree + 1) * (n.person >= 0 ? 2.4 : 1);
      if (r <= 0) return n;
    }
    return pool[pool.length - 1];
  };
  const onScreen = (p: number) => nodes.some((n) => n.person === p && n.dying < 0);
  const nextPerson = () => {
    for (let i = 0; i < services.length; i++) {
      const p = personCursor % services.length;
      personCursor++;
      if (!onScreen(p)) return p;
    }
    return -1;
  };
  const join = () => {
    const target = pick();
    let person = -1;
    if (random() < 0.3 && services.length) {
      const faces = nodes.filter((n) => n.person >= 0 && n.dying < 0);
      if (faces.length >= (compact ? 7 : 10)) {
        const quiet = faces.find((f) => f.degree <= 2);
        if (quiet) quiet.dying = time;
      }
      person = nextPerson();
    }
    const node = addNode(person, target);
    if (target) {
      const e = link(node, target);
      if (e) sparks.push({ e, t: 0, speed: 1.4, from: node.id });
    }
    if (random() < 0.45) {
      const second = pick(node);
      if (second && second !== target) link(node, second);
    }
    const alive = nodes.filter((n) => n.dying < 0);
    if (alive.length > maxNodes()) {
      const old = alive.find((n) => n.person < 0 && n.degree <= 1);
      if (old) old.dying = time;
    }
  };
  const introduce = () => {
    for (let tries = 0; tries < 12; tries++) {
      const mid = pick();
      if (!mid) return;
      const friends = edges
        .filter((e) => e.a === mid.id || e.b === mid.id)
        .map((e) => byId.get(e.a === mid.id ? e.b : e.a))
        .filter((n): n is GNode => !!n && n.dying < 0);
      if (friends.length < 2) continue;
      const a = friends[Math.floor(random() * friends.length)];
      const b = friends[Math.floor(random() * friends.length)];
      if (a === b || connected(a.id, b.id)) continue;
      const e = link(a, b, true);
      if (e) {
        sparks.push({ e, t: 0, speed: 0.9, from: a.id });
        return;
      }
    }
  };
  const targetRadius = (n: GNode) => (n.person >= 0 ? Math.min(compact ? 42 : 58, 12 + n.degree * 3.4) * scale : (2.6 + Math.min(4, Math.sqrt(n.degree) * 1.1)) * scale);

  const simulate = (dt: number) => {
    const k = Math.min(1, dt * 60);
    for (let i = 0; i < nodes.length; i++) {
      const a = nodes[i];
      for (let j = i + 1; j < nodes.length; j++) {
        const b = nodes[j];
        let dx = a.x - b.x;
        let dy = a.y - b.y;
        let d2 = dx * dx + dy * dy;
        if (d2 < 0.01) {
          dx = random() - 0.5;
          dy = random() - 0.5;
          d2 = 0.5;
        }
        const d = Math.sqrt(d2);
        const min = a.r + b.r + (a.person >= 0 && b.person >= 0 ? 22 : 10) * scale;
        let f = (1250 * scale * scale) / d2;
        if (d < min) f += (min - d) * 0.25;
        const fx = (dx / d) * f;
        const fy = (dy / d) * f;
        a.vx += fx * k;
        a.vy += fy * k;
        b.vx -= fx * k;
        b.vy -= fy * k;
      }
    }
    for (const e of edges) {
      const a = byId.get(e.a);
      const b = byId.get(e.b);
      if (!a || !b) continue;
      const dx = b.x - a.x;
      const dy = b.y - a.y;
      const d = Math.hypot(dx, dy) || 1;
      const rest = (40 + (a.r + b.r) * 0.75) * scale;
      const f = (d - rest) * 0.018;
      const fx = (dx / d) * f;
      const fy = (dy / d) * f;
      a.vx += fx * k;
      a.vy += fy * k;
      b.vx -= fx * k;
      b.vy -= fy * k;
    }
    for (const n of nodes) {
      n.vx += (cx - n.x) * 0.0032 * k;
      n.vy += (cy - n.y) * 0.0042 * k;
      if (compact) {
        if (n.y < wall + n.r) n.vy += (wall + n.r - n.y) * 0.06 * k;
      } else if (n.x < wall + n.r) {
        n.vx += (wall + n.r - n.x) * 0.06 * k;
      }
      if (n.y > h - 16 - n.r) n.vy -= (n.y - (h - 16 - n.r)) * 0.06 * k;
      n.vx += (-(n.y - cy) * 0.00012 + Math.sin(time * 0.6 + n.id) * 0.02) * k;
      n.vy += ((n.x - cx) * 0.00012 + Math.cos(time * 0.5 + n.id) * 0.02) * k;
      if (gp.active && !drag) {
        const dx = n.x - gp.x;
        const dy = n.y - gp.y;
        const d = Math.hypot(dx, dy);
        const R = 110 * scale;
        if (d < R && d > 0.1) {
          const f = (1 - d / R) * 0.6;
          n.vx += (dx / d) * f * k;
          n.vy += (dy / d) * f * k;
        }
      }
      n.vx *= 0.82;
      n.vy *= 0.82;
      const sp = Math.hypot(n.vx, n.vy);
      if (sp > 8) {
        n.vx = (n.vx / sp) * 8;
        n.vy = (n.vy / sp) * 8;
      }
      if (drag && drag.node === n) continue;
      n.x += n.vx * k;
      n.y += n.vy * k;
    }
    for (const n of nodes) {
      const target = n.dying >= 0 ? 0 : targetRadius(n);
      n.r += (target - n.r) * Math.min(1, dt * 5);
    }
    for (let i = nodes.length - 1; i >= 0; i--) {
      const n = nodes[i];
      if (n.dying >= 0 && time - n.dying > 1.2) {
        for (let j = edges.length - 1; j >= 0; j--) {
          const e = edges[j];
          if (e.a === n.id || e.b === n.id) {
            byId.get(e.a === n.id ? e.b : e.a)!.degree--;
            edges.splice(j, 1);
          }
        }
        byId.delete(n.id);
        nodes.splice(i, 1);
        for (const o of nodes) {
          if (o.degree === 0 && o.dying < 0) {
            const t = pick(o);
            const e = t ? link(o, t, true) : null;
            if (e) sparks.push({ e, t: 0, speed: 1.1, from: o.id });
          }
        }
      }
    }
  };

  const layout = () => {
    const rect = section.getBoundingClientRect();
    const prevCx = cx;
    const prevCy = cy;
    w = rect.width;
    h = rect.height;
    dpr = Math.min(2, window.devicePixelRatio || 1);
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
    compact = w < 1024;
    scale = compact ? Math.max(0.72, Math.min(1, w / 520)) : Math.min(1.2, Math.max(0.85, w / 1440));
    const box = content.getBoundingClientRect();
    wall = compact ? box.bottom - rect.top + 24 : box.right - rect.left + 48;
    cx = compact ? w * 0.5 : (wall + w) / 2;
    cy = compact ? (wall + h) / 2 : h * 0.5;
    if (nodes.length) {
      for (const n of nodes) {
        n.x += cx - prevCx;
        n.y += cy - prevCy;
      }
    }
    readTheme();
  };

  const seed = () => {
    const first = addNode(nextPerson());
    const second = addNode(nextPerson(), first);
    link(first, second);
    const start = compact ? 40 : 84;
    for (let i = 0; i < start; i++) join();
    for (let i = 0; i < 14; i++) introduce();
    for (const n of nodes) n.r = targetRadius(n);
    for (let i = 0; i < 360; i++) simulate(1 / 60);
  };

  const drawFace = (n: GNode, alpha: number) => {
    ctx.globalAlpha = alpha;
    ctx.fillStyle = bgColor;
    ctx.beginPath();
    ctx.arc(n.x, n.y, n.r + 3, 0, Math.PI * 2);
    ctx.fill();
    const img = images[n.person];
    if (img.complete && img.naturalWidth) {
      const side = Math.min(img.naturalWidth, img.naturalHeight);
      ctx.save();
      ctx.beginPath();
      ctx.arc(n.x, n.y, n.r, 0, Math.PI * 2);
      ctx.clip();
      ctx.drawImage(img, (img.naturalWidth - side) / 2, (img.naturalHeight - side) / 2, side, side, n.x - n.r, n.y - n.r, n.r * 2, n.r * 2);
      ctx.restore();
    } else {
      ctx.fillStyle = fg;
      ctx.globalAlpha = alpha * 0.1;
      ctx.beginPath();
      ctx.arc(n.x, n.y, n.r, 0, Math.PI * 2);
      ctx.fill();
    }
  };

  const draw = () => {
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    ctx.lineCap = 'round';
    const focus = drag?.node ?? hover;
    const near = new Set<number>();
    if (focus) {
      near.add(focus.id);
      for (const e of edges) {
        if (e.a === focus.id) near.add(e.b);
        if (e.b === focus.id) near.add(e.a);
      }
    }
    const life = (n: GNode) => {
      const grow = Math.min(1, (time - n.born) / 0.6);
      const die = n.dying >= 0 ? Math.max(0, 1 - (time - n.dying) / 1.2) : 1;
      return grow * die;
    };
    ctx.strokeStyle = fg;
    for (const e of edges) {
      const a = byId.get(e.a);
      const b = byId.get(e.b);
      if (!a || !b) continue;
      const on = !focus || (near.has(a.id) && near.has(b.id) && (a === focus || b === focus));
      const age = Math.min(1, (time - e.born) / 0.8);
      let g = 0;
      if (gp.active) {
        const mx = (a.x + b.x) / 2 - gp.x;
        const my = (a.y + b.y) / 2 - gp.y;
        g = Math.max(0, 1 - Math.hypot(mx, my) / (160 * scale));
      }
      const base = e.intro ? 0.42 : 0.3;
      ctx.globalAlpha = Math.min(life(a), life(b)) * (focus ? (on ? 0.9 : focus.person >= 0 ? 0.05 : 0.15) : Math.min(1, base + g * 0.5));
      ctx.lineWidth = focus && on ? 1.6 : e.intro ? 1.2 : 1;
      ctx.beginPath();
      ctx.moveTo(a.x, a.y);
      ctx.lineTo(a.x + (b.x - a.x) * age, a.y + (b.y - a.y) * age);
      ctx.stroke();
    }
    ctx.fillStyle = fg;
    for (let i = sparks.length - 1; i >= 0; i--) {
      const s = sparks[i];
      const a = byId.get(s.from);
      const b = byId.get(s.from === s.e.a ? s.e.b : s.e.a);
      if (!a || !b || s.t >= 1) {
        sparks.splice(i, 1);
        continue;
      }
      for (let tail = 0; tail < 6; tail++) {
        const t = Math.max(0, s.t - tail * 0.035);
        ctx.globalAlpha = (1 - tail / 6) * (1 - s.t * 0.3);
        ctx.beginPath();
        ctx.arc(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t, (2.8 - tail * 0.35) * scale, 0, Math.PI * 2);
        ctx.fill();
      }
    }
    for (const n of nodes) {
      const l = life(n);
      const dim = focus && !near.has(n.id) ? (focus.person >= 0 ? 0.18 : 0.45) : 1;
      if (n.person >= 0) {
        drawFace(n, l * dim);
        if (focus === n) {
          ctx.globalAlpha = 1;
          ctx.strokeStyle = fg;
          ctx.lineWidth = 1.5;
          ctx.beginPath();
          ctx.arc(n.x, n.y, n.r + 6, 0, Math.PI * 2);
          ctx.stroke();
        }
      } else {
        let g = 0;
        if (gp.active) g = Math.max(0, 1 - Math.hypot(n.x - gp.x, n.y - gp.y) / (140 * scale));
        ctx.fillStyle = fg;
        ctx.globalAlpha = l * dim * Math.min(1, 0.55 + g * 0.45);
        ctx.beginPath();
        ctx.arc(n.x, n.y, n.r + g * 1.5, 0, Math.PI * 2);
        ctx.fill();
      }
      const age = time - n.born;
      if (age < 1.4 && n.dying < 0) {
        ctx.strokeStyle = fg;
        ctx.lineWidth = 1;
        ctx.globalAlpha = (1 - age / 1.4) * 0.6;
        ctx.beginPath();
        ctx.arc(n.x, n.y, n.r + 4 + age * 26 * scale, 0, Math.PI * 2);
        ctx.stroke();
      }
    }
    if (focus && focus.person >= 0) {
      ctx.globalAlpha = 1;
      ctx.textAlign = 'center';
      ctx.font = `600 13px ${font}`;
      const y = focus.y + focus.r + 22;
      const label = services[focus.person].name;
      const tw = ctx.measureText(label).width;
      ctx.fillStyle = bgColor;
      ctx.fillRect(focus.x - tw / 2 - 6, y - 14, tw + 12, 20);
      ctx.fillStyle = fg;
      ctx.fillText(label, focus.x, y);
    }
    ctx.globalAlpha = 1;
  };

  const hit = (x: number, y: number) => {
    let best: GNode | null = null;
    let bestD = Infinity;
    for (const n of nodes) {
      if (n.dying >= 0) continue;
      const d = Math.hypot(n.x - x, n.y - y);
      const reach = Math.max(n.r + 4, 12);
      if (d < reach && d < bestD) {
        best = n;
        bestD = d;
      }
    }
    return best;
  };

  const tick = (now: number) => {
    const dt = Math.min(0.05, (now - lastFrame) / 1000);
    lastFrame = now;
    if (visible) {
      if (!reduce) {
        time += dt;
        if (time > nextJoin) {
          join();
          nextJoin = time + 1.1 + random() * 1.1;
        }
        if (time > nextIntro) {
          introduce();
          nextIntro = time + 1.6 + random() * 1.6;
        }
        for (const s of sparks) s.t += dt * s.speed;
        simulate(dt);
      }
      draw();
      if (clockStart === null) clockStart = now;
      paintDoodles(reduce ? PARK : ((now - clockStart) / 1000) % LOOP, dt);
    }
    requestAnimationFrame(tick);
  };

  const localPoint = (e: PointerEvent) => {
    const rect = section.getBoundingClientRect();
    return { x: e.clientX - rect.left, y: e.clientY - rect.top };
  };
  const onMove = (e: PointerEvent) => {
    const p = localPoint(e);
    gp.x = p.x;
    gp.y = p.y;
    gp.active = p.x >= 0 && p.y >= 0 && p.x <= w && p.y <= h;
    if (e.pointerType !== 'touch') {
      pointer.x = p.x;
      pointer.y = p.y;
      if (gp.active) {
        youEl.hidden = false;
        youEl.style.transform = `translate(${p.x}px, ${p.y}px)`;
      } else youEl.hidden = true;
    }
    if (drag) {
      drag.node.x = p.x + drag.ox;
      drag.node.y = p.y + drag.oy;
      drag.node.vx = 0;
      drag.node.vy = 0;
    } else {
      hover = gp.active ? hit(p.x, p.y) : null;
      canvas.style.cursor = hover ? 'grab' : '';
    }
    if (reduce) draw();
  };
  const onDown = (e: PointerEvent) => {
    const p = localPoint(e);
    const n = hit(p.x, p.y);
    if (!n) return;
    drag = { node: n, ox: n.x - p.x, oy: n.y - p.y };
    canvas.setPointerCapture(e.pointerId);
    canvas.style.cursor = 'grabbing';
  };
  const onUp = () => {
    drag = null;
    canvas.style.cursor = hover ? 'grab' : '';
  };
  const onLeave = () => {
    gp.active = false;
    hover = null;
    pointer.x = -9999;
    pointer.y = -9999;
    youEl.hidden = true;
  };

  measure();
  layout();
  seed();
  draw();
  paintDoodles(reduce ? PARK : 0, 0.016);

  new ResizeObserver(() => {
    measure();
    layout();
    draw();
  }).observe(section);
  document.fonts?.ready.then(measure);
  window.setTimeout(measure, 1200);
  new IntersectionObserver(([entry]) => {
    visible = entry.isIntersecting;
  }).observe(section);
  window.addEventListener('pointermove', onMove, { passive: true });
  document.addEventListener('pointerleave', onLeave);
  canvas.addEventListener('pointerdown', onDown);
  canvas.addEventListener('pointerup', onUp);
  canvas.addEventListener('pointercancel', onUp);
  images.forEach((img) => img.addEventListener('load', () => draw()));
  requestAnimationFrame(tick);
};

for (const section of document.querySelectorAll<HTMLElement>('[data-onepf]')) init(section);
