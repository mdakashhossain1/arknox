const VERTEX = `attribute vec2 p; varying vec2 v; void main() { v = p * 0.5 + 0.5; gl_Position = vec4(p, 0.0, 1.0); }`;

const FRAGMENT = `
precision highp float;
varying vec2 v;
uniform float time;
uniform vec2 size;

float hash(vec2 q) { return fract(sin(dot(q, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 q) {
  vec2 i = floor(q);
  vec2 f = fract(q);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float fbm(vec2 q) {
  float s = 0.0;
  float a = 0.5;
  for (int i = 0; i < 5; i++) { s += a * noise(q); q = q * 2.02 + 7.3; a *= 0.5; }
  return s;
}

void main() {
  vec2 q = vec2(v.x * size.x / size.y, v.y) * 1.6;
  float n = fbm(q + vec2(time * 0.08, -time * 0.05) + fbm(q * 1.4 - time * 0.06) * 1.8);
  float glow = smoothstep(0.0, 0.85, v.y) * 0.55 + n * 0.75;
  vec3 navy = vec3(0.055, 0.063, 0.11);
  vec3 ember = vec3(0.78, 0.30, 0.07);
  vec3 flame = vec3(1.0, 0.56, 0.2);
  vec3 col = mix(navy, ember, smoothstep(0.35, 0.8, glow));
  col = mix(col, flame, smoothstep(0.82, 1.15, glow) * 0.7);
  gl_FragColor = vec4(col, 1.0);
}`;

const compile = (gl: WebGLRenderingContext, type: number, source: string) => {
  const shader = gl.createShader(type)!;
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  return gl.getShaderParameter(shader, gl.COMPILE_STATUS) ? shader : null;
};

const start = (canvas: HTMLCanvasElement) => {
  const gl = canvas.getContext('webgl');
  if (!gl) return;
  const vs = compile(gl, gl.VERTEX_SHADER, VERTEX);
  const fs = compile(gl, gl.FRAGMENT_SHADER, FRAGMENT);
  if (!vs || !fs) return;
  const program = gl.createProgram()!;
  gl.attachShader(program, vs);
  gl.attachShader(program, fs);
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return;
  gl.useProgram(program);

  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  const position = gl.getAttribLocation(program, 'p');
  gl.enableVertexAttribArray(position);
  gl.vertexAttribPointer(position, 2, gl.FLOAT, false, 0, 0);
  const timeUniform = gl.getUniformLocation(program, 'time');
  const sizeUniform = gl.getUniformLocation(program, 'size');

  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let visible = false;
  let frame = 0;
  let origin = 0;

  const resize = () => {
    const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
    canvas.width = Math.max(1, Math.round(canvas.clientWidth * dpr * 0.6));
    canvas.height = Math.max(1, Math.round(canvas.clientHeight * dpr * 0.6));
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.uniform2f(sizeUniform, canvas.width, canvas.height);
  };

  const draw = (now: number) => {
    if (!origin) origin = now;
    gl.uniform1f(timeUniform, reduce ? 5 : (now - origin) / 1000);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    frame = visible && !reduce ? requestAnimationFrame(draw) : 0;
  };

  resize();
  canvas.hidden = false;
  new ResizeObserver(() => {
    resize();
    if (!frame) requestAnimationFrame(draw);
  }).observe(canvas);
  new IntersectionObserver((entries) => {
    visible = entries.some((entry) => entry.isIntersecting);
    if (visible && !frame) frame = requestAnimationFrame(draw);
  }).observe(canvas);
};

const marks = document.querySelectorAll<HTMLElement>('[data-brand-mark]');
if (marks.length > 0) {
  const observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        const mark = entry.target as HTMLElement;
        if (entry.isIntersecting) mark.dataset.in = '';
        else delete mark.dataset.in;
      }
    },
    { threshold: 0.35 },
  );
  for (const mark of marks) observer.observe(mark);
}

for (const canvas of document.querySelectorAll<HTMLCanvasElement>('[data-footer-shader]')) {
  try {
    start(canvas);
  } catch {
    canvas.hidden = true;
  }
}
