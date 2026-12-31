import { Camera, Geometry, Mesh, Program, Renderer, Transform } from 'ogl';

const vertex = /* glsl */ `
  attribute vec3 position;
  attribute float seed;
  uniform mat4 modelViewMatrix;
  uniform mat4 projectionMatrix;
  uniform float uTime;
  uniform float uScale;
  varying float vLight;
  varying float vPulse;
  void main() {
    vec4 mv = modelViewMatrix * vec4(position, 1.0);
    vLight = clamp(0.5 + (mv.z + 5.0) * 0.5, 0.0, 1.0);
    vPulse = smoothstep(0.92, 1.0, sin(uTime * 0.9 + seed * 40.0));
    gl_PointSize = (3.2 + vPulse * 4.0) * uScale * (0.7 + vLight * 0.6);
    gl_Position = projectionMatrix * mv;
  }
`;

const fragment = /* glsl */ `
  precision mediump float;
  uniform vec3 uColor;
  uniform vec3 uBright;
  varying float vLight;
  varying float vPulse;
  void main() {
    float d = length(gl_PointCoord - 0.5);
    if (d > 0.5) discard;
    vec3 color = mix(uColor, uBright, vPulse);
    gl_FragColor = vec4(color, (0.18 + vLight * 0.82) * smoothstep(0.5, 0.3, d));
  }
`;

function sphere(count: number) {
  const position = new Float32Array(count * 3);
  const seed = new Float32Array(count);
  const golden = Math.PI * (3 - Math.sqrt(5));
  for (let i = 0; i < count; i++) {
    const y = 1 - (i / (count - 1)) * 2;
    const r = Math.sqrt(1 - y * y);
    const a = golden * i;
    position.set([Math.cos(a) * r, y, Math.sin(a) * r], i * 3);
    seed[i] = Math.random();
  }
  return { position: { size: 3, data: position }, seed: { size: 1, data: seed } };
}

function rgb(value: string): [number, number, number] {
  const probe = document.createElement('canvas').getContext('2d')!;
  probe.fillStyle = value;
  const hex = probe.fillStyle;
  return [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255) as [number, number, number];
}

export function openGlobe(canvas: HTMLCanvasElement, options: { still: boolean }) {
  const renderer = new Renderer({ canvas, alpha: true, antialias: false, dpr: Math.min(devicePixelRatio, 2) });
  const gl = renderer.gl;
  gl.clearColor(0, 0, 0, 0);
  const camera = new Camera(gl, { fov: 30 });
  camera.position.set(0, 0, 5);
  const scene = new Transform();
  const style = getComputedStyle(document.documentElement);
  const program = new Program(gl, {
    vertex,
    fragment,
    transparent: true,
    depthTest: false,
    uniforms: {
      uTime: { value: 0 },
      uScale: { value: 1 },
      uColor: { value: rgb(style.getPropertyValue('--accent').trim() || '#b84300') },
      uBright: { value: rgb(style.getPropertyValue('--bright').trim() || '#ff7a3d') },
    },
  });
  const globe = new Mesh(gl, { mode: gl.POINTS, geometry: new Geometry(gl, sphere(900)), program });
  globe.setParent(scene);
  globe.rotation.x = 0.35;

  const box = canvas.parentElement!;
  const resize = () => {
    const { clientWidth, clientHeight } = box;
    renderer.setSize(clientWidth, clientHeight);
    canvas.style.width = '100%';
    canvas.style.height = '100%';
    camera.perspective({ aspect: clientWidth / clientHeight });
    program.uniforms.uScale.value = renderer.dpr * Math.max(0.8, clientWidth / 420);
  };
  const observer = new ResizeObserver(resize);
  observer.observe(box);
  resize();

  let frame = 0;
  let last = performance.now();
  const draw = (now: number) => {
    const delta = Math.min((now - last) / 1000, 0.1);
    last = now;
    globe.rotation.y += delta * 0.18;
    program.uniforms.uTime.value += delta;
    renderer.render({ scene, camera });
  };
  const loop = (now: number) => {
    draw(now);
    frame = requestAnimationFrame(loop);
  };

  draw(last);
  return {
    play() {
      if (options.still || frame) return;
      last = performance.now();
      frame = requestAnimationFrame(loop);
    },
    pause() {
      cancelAnimationFrame(frame);
      frame = 0;
    },
    destroy() {
      this.pause();
      observer.disconnect();
      gl.getExtension('WEBGL_lose_context')?.loseContext();
    },
  };
}
