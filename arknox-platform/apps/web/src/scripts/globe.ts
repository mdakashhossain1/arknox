import type * as ThreeNamespace from 'three';

type Three = typeof ThreeNamespace;
type Place = { lat: number; lon: number; hub: boolean };

const facingChunk = /* glsl */ `
  uniform vec3 uCenter;
  uniform vec2 uMouse;
  uniform vec2 uRes;
  uniform float uGlowR;
  float facingOf(vec3 wp) { return normalize(wp - uCenter).z; }
  float glowOf(vec4 clip) {
    vec2 sp = (clip.xy / clip.w * 0.5 + 0.5) * uRes;
    return smoothstep(uGlowR, 0.0, length(sp - uMouse));
  }
`;

const start = async (section: HTMLElement) => {
  const THREE: Three = await import('three');
  const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const mount = section.querySelector<HTMLElement>('[data-globe-mount]')!;
  const avatars = [...section.querySelectorAll<HTMLElement>('[data-globe-av]')];
  const places: Place[] = JSON.parse(section.dataset.globePlaces || '[]');
  const arcPairs: [number, number][] = JSON.parse(section.dataset.globeArcs || '[]');
  const hubs = places.map((p, i) => (p.hub ? i : -1)).filter((i) => i >= 0);

  const toVec = (lat: number, lon: number) => {
    const phi = ((90 - lat) * Math.PI) / 180;
    const theta = ((lon + 180) * Math.PI) / 180;
    return new THREE.Vector3(-Math.sin(phi) * Math.cos(theta), Math.cos(phi), Math.sin(phi) * Math.sin(theta));
  };
  const toRgb = (css: string) => {
    const c = document.createElement('canvas');
    c.width = 1;
    c.height = 1;
    const ctx = c.getContext('2d', { willReadFrequently: true });
    if (!ctx) return new THREE.Color(0x111111);
    ctx.fillStyle = '#111';
    ctx.fillStyle = css;
    ctx.fillRect(0, 0, 1, 1);
    const [r, g, b] = ctx.getImageData(0, 0, 1, 1).data;
    return new THREE.Color(r / 255, g / 255, b / 255);
  };

  let hovered = -1;
  const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
  renderer.setClearColor(0x000000, 0);
  mount.appendChild(renderer.domElement);
  renderer.domElement.style.display = 'block';

  const scene = new THREE.Scene();
  const camera = new THREE.OrthographicCamera(-1, 1, 1, -1, -5000, 5000);
  camera.position.z = 1000;
  const globe = new THREE.Group();
  scene.add(globe);

  const color = new THREE.Color(0x111111);
  const shared = {
    uCenter: { value: new THREE.Vector3() },
    uMouse: { value: new THREE.Vector2(-9999, -9999) },
    uRes: { value: new THREE.Vector2(1, 1) },
    uGlowR: { value: 220 },
    uColor: { value: color },
    uPx: { value: 1 },
  };

  const count = 1300;
  const pts: InstanceType<Three['Vector3']>[] = [];
  let seed = 11;
  const rnd = () => {
    seed = (seed * 16807) % 2147483647;
    return (seed - 1) / 2147483646;
  };
  const golden = Math.PI * (3 - Math.sqrt(5));
  for (let i = 0; i < count; i++) {
    const y = 1 - ((i + 0.5) / count) * 2;
    const r = Math.sqrt(1 - y * y);
    const t = golden * i + (rnd() - 0.5) * 0.15;
    pts.push(new THREE.Vector3(Math.cos(t) * r, y + (rnd() - 0.5) * 0.02, Math.sin(t) * r).normalize());
  }
  const nodeGeo = new THREE.BufferGeometry().setFromPoints(pts);
  nodeGeo.setAttribute('aRand', new THREE.Float32BufferAttribute(pts.map(() => rnd()), 1));
  const nodeMat = new THREE.ShaderMaterial({
    uniforms: { ...shared, uSize: { value: 2.6 } },
    transparent: true,
    depthWrite: false,
    vertexShader: /* glsl */ `
      ${facingChunk}
      uniform float uSize;
      uniform float uPx;
      attribute float aRand;
      varying float vA;
      void main() {
        vec4 wp = modelMatrix * vec4(position, 1.0);
        float f = facingOf(wp.xyz);
        gl_Position = projectionMatrix * viewMatrix * wp;
        float g = glowOf(gl_Position) * step(0.0, f);
        vA = mix(0.05, 0.5, smoothstep(-0.1, 0.5, f)) + g * 0.5;
        float big = step(0.9, aRand);
        gl_PointSize = (uSize * (0.7 + 0.5 * aRand + big * 0.9) + g * 2.5)
          * uPx * mix(0.55, 1.0, smoothstep(-0.2, 0.6, f));
      }
    `,
    fragmentShader: /* glsl */ `
      uniform vec3 uColor;
      varying float vA;
      void main() {
        float d = length(gl_PointCoord - 0.5);
        if (d > 0.5) discard;
        gl_FragColor = vec4(uColor, vA * smoothstep(0.5, 0.35, d));
      }
    `,
  });
  globe.add(new THREE.Points(nodeGeo, nodeMat));

  const seg: number[] = [];
  const seen = new Set<string>();
  for (let i = 0; i < count; i++) {
    const near: { j: number; d: number }[] = [];
    for (let j = 0; j < count; j++) {
      if (j === i) continue;
      const d = pts[j].distanceToSquared(pts[i]);
      if (near.length < 4 || d < near[3].d) {
        near.push({ j, d });
        near.sort((a, b) => a.d - b.d);
        if (near.length > 4) near.pop();
      }
    }
    for (const { j } of near) {
      const key = i < j ? `${i}-${j}` : `${j}-${i}`;
      if (seen.has(key)) continue;
      seen.add(key);
      seg.push(pts[i].x, pts[i].y, pts[i].z, pts[j].x, pts[j].y, pts[j].z);
    }
  }
  const edgeGeo = new THREE.BufferGeometry();
  edgeGeo.setAttribute('position', new THREE.Float32BufferAttribute(seg, 3));
  const edgeMat = new THREE.ShaderMaterial({
    uniforms: shared,
    transparent: true,
    depthWrite: false,
    vertexShader: /* glsl */ `
      ${facingChunk}
      varying float vA;
      void main() {
        vec4 wp = modelMatrix * vec4(position, 1.0);
        float f = facingOf(wp.xyz);
        gl_Position = projectionMatrix * viewMatrix * wp;
        float g = glowOf(gl_Position) * step(0.0, f);
        vA = mix(0.012, 0.15, smoothstep(-0.1, 0.5, f)) + g * 0.4;
      }
    `,
    fragmentShader: /* glsl */ `
      uniform vec3 uColor;
      varying float vA;
      void main() { gl_FragColor = vec4(uColor, vA); }
    `,
  });
  globe.add(new THREE.LineSegments(edgeGeo, edgeMat));

  const cityVecs = places.map((p) => toVec(p.lat, p.lon));
  const arcMats: { mat: InstanceType<Three['ShaderMaterial']>; a: number; b: number }[] = [];
  arcPairs.forEach(([a, b], k) => {
    const va = cityVecs[a];
    const vb = cityVecs[b];
    if (!va || !vb) return;
    const angle = va.angleTo(vb);
    const lift = 0.03 + (angle / Math.PI) * 0.13;
    const curvePts: InstanceType<Three['Vector3']>[] = [];
    for (let s = 0; s <= 48; s++) {
      const t = s / 48;
      curvePts.push(new THREE.Vector3().copy(va).lerp(vb, t).normalize().multiplyScalar(1 + Math.sin(Math.PI * t) * lift));
    }
    const curve = new THREE.CatmullRomCurve3(curvePts);
    const geo = new THREE.TubeGeometry(curve, 64, 0.0032, 5, false);
    const mat = new THREE.ShaderMaterial({
      uniforms: {
        ...shared,
        uTime: { value: 0 },
        uSpeed: { value: 0.16 + (k % 4) * 0.035 },
        uOff: { value: (k * 0.37) % 1 },
        uHi: { value: 0 },
      },
      transparent: true,
      depthWrite: false,
      vertexShader: /* glsl */ `
        ${facingChunk}
        varying float vA;
        varying float vT;
        void main() {
          vec4 wp = modelMatrix * vec4(position, 1.0);
          vA = smoothstep(-0.35, 0.25, facingOf(wp.xyz));
          vT = uv.x;
          gl_Position = projectionMatrix * viewMatrix * wp;
        }
      `,
      fragmentShader: /* glsl */ `
        uniform vec3 uColor;
        uniform float uTime;
        uniform float uSpeed;
        uniform float uOff;
        uniform float uHi;
        varying float vA;
        varying float vT;
        void main() {
          float head = fract(uTime * uSpeed + uOff) * 1.3;
          float behind = head - vT;
          float pulse = behind >= 0.0 ? smoothstep(0.22, 0.0, behind) : 0.0;
          float base = uHi > 0.5 ? 0.7 : (uHi < -0.5 ? 0.05 : 0.28);
          float a = (base + pulse * (uHi < -0.5 ? 0.15 : 0.85)) * vA;
          gl_FragColor = vec4(uColor, a);
        }
      `,
    });
    globe.add(new THREE.Mesh(geo, mat));
    arcMats.push({ mat, a, b });
  });

  let w = 0;
  let h = 0;
  let R = 1;
  let mobile = false;
  let gy = 0;
  const tilt = -0.34;
  let spin = -0.75;
  let spinVel = 0;
  let tiltOffset = 0;
  let time = 0.6;
  let visible = true;
  let last = performance.now();
  let frame = 0;
  const pointer = { x: -9999, y: -9999, active: false };
  let dragging: { x: number; last: number } | null = null;

  const readTheme = () => {
    color.copy(toRgb(getComputedStyle(section).color));
  };

  const layout = () => {
    const rect = section.getBoundingClientRect();
    w = rect.width;
    h = rect.height;
    mobile = w < 768;
    const dpr = Math.min(2, window.devicePixelRatio || 1);
    renderer.setPixelRatio(dpr);
    renderer.setSize(w, h);
    camera.left = -w / 2;
    camera.right = w / 2;
    camera.top = h / 2;
    camera.bottom = -h / 2;
    camera.updateProjectionMatrix();
    R = mobile ? Math.min(w * 0.64, h * 0.4) : Math.min(w * 0.42, h * 0.66);
    const top = mobile ? h * 0.52 : h * 0.54;
    const cyScreen = top + R;
    gy = h / 2 - cyScreen;
    globe.scale.setScalar(R);
    globe.position.set(0, gy, 0);
    shared.uCenter.value.set(0, gy, 0);
    shared.uRes.value.set(w, h);
    shared.uPx.value = dpr;
    shared.uGlowR.value = mobile ? 140 : 240;
    readTheme();
  };

  const v = new THREE.Vector3();
  const sizeFor = (i: number) => (hubs.includes(i) ? 96 : 64) * (mobile ? 0.68 : 1);

  const render = () => {
    globe.rotation.set(tilt + tiltOffset, spin, 0, 'XYZ');
    globe.updateMatrixWorld();
    arcMats.forEach(({ mat, a, b }) => {
      mat.uniforms.uTime.value = time;
      mat.uniforms.uHi.value = hovered < 0 ? 0 : hovered === a || hovered === b ? 1 : -1;
    });
    renderer.render(scene, camera);

    cityVecs.forEach((cv, i) => {
      const el = avatars[i];
      if (!el) return;
      v.copy(cv).applyMatrix4(globe.matrixWorld);
      const facing = v.z / R;
      const sx = w / 2 + v.x;
      const sy = h / 2 - v.y;
      const show = facing > 0.04 && sy < h + 40;
      const depth = 0.62 + 0.38 * Math.min(1, Math.max(0, facing));
      const s = sizeFor(i) * depth;
      el.style.width = `${s}px`;
      el.style.height = `${s}px`;
      el.style.transform = `translate3d(${sx - s / 2}px, ${sy - s / 2}px, 0)`;
      el.style.opacity = show ? `${Math.min(1, (facing - 0.04) * 5)}` : '0';
      el.style.pointerEvents = show && facing > 0.25 ? 'auto' : 'none';
      el.style.zIndex = `${Math.round(facing * 100)}`;
    });
  };

  const tick = (now: number) => {
    const dt = Math.min(0.05, (now - last) / 1000);
    last = now;
    if (visible) {
      if (!reduce) {
        time += dt;
        if (!dragging) {
          spinVel *= 0.94;
          spin += (0.07 + spinVel) * dt * (hovered >= 0 ? 0.15 : 1);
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
    pointer.x = e.clientX - rect.left;
    pointer.y = e.clientY - rect.top;
    pointer.active = pointer.x >= 0 && pointer.y >= 0 && pointer.x <= w && pointer.y <= h;
    shared.uMouse.value.set(pointer.x, h - pointer.y);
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
    const py = e.clientY - rect.top;
    if (py < h / 2 + gy - R) return;
    dragging = { x: e.clientX, last: performance.now() };
    section.style.cursor = 'grabbing';
  };
  const onUp = () => {
    dragging = null;
    section.style.cursor = '';
  };
  const onLeave = () => {
    pointer.active = false;
    shared.uMouse.value.set(-9999, -9999);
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
