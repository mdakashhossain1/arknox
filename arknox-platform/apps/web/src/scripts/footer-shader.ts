const VERTEX = `attribute vec2 p; varying vec2 v; void main() { v = p * 0.5 + 0.5; gl_Position = vec4(p, 0.0, 1.0); }`;

const FRAGMENT = `
precision highp float;
varying vec2 v;
uniform sampler2D mask;
uniform float time;
uniform float progress;
uniform float bounds[9];
uniform float count;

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
  float idx = 0.0;
  for (int i = 0; i < 8; i++) {
    if (float(i) < count && v.x >= bounds[i]) idx = float(i);
  }
  float local = clamp(progress * (count * 0.35 + 1.0) - idx * 0.35, 0.0, 1.0);
  float e = 1.0 - pow(1.0 - local, 3.0);
  vec2 uv = vec2(v.x, v.y - (1.0 - e) * 1.05);
  float m = 0.0;
  if (uv.y >= 0.0 && uv.y <= 1.0) m = texture2D(mask, uv).a;
  vec2 q = vec2(v.x * 3.2, v.y * 1.6);
  float n = fbm(q + vec2(time * 0.12, -time * 0.07) + fbm(q * 1.3 - time * 0.09) * 1.6);
  vec3 deep = vec3(0.62, 0.20, 0.05);
  vec3 mid = vec3(1.0, 0.48, 0.14);
  vec3 light = vec3(1.0, 0.78, 0.5);
  vec3 col = mix(deep, mid, smoothstep(0.25, 0.62, n));
  col = mix(col, light, smoothstep(0.62, 0.92, n));
  gl_FragColor = vec4(col * m, m);
}`;

const compile = (gl: WebGLRenderingContext, type: number, source: string) => {
  const shader = gl.createShader(type)!;
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  return gl.getShaderParameter(shader, gl.COMPILE_STATUS) ? shader : null;
};

const build = (canvas: HTMLCanvasElement, fallback: HTMLElement | null) => {
  const gl = canvas.getContext('webgl', { premultipliedAlpha: true, alpha: true });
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

  const buffer = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  const position = gl.getAttribLocation(program, 'p');
  gl.enableVertexAttribArray(position);
  gl.vertexAttribPointer(position, 2, gl.FLOAT, false, 0, 0);

  const uniform = (name: string) => gl.getUniformLocation(program, name);
  const text = canvas.dataset.text ?? '';
  const family = getComputedStyle(canvas).fontFamily;
  const texture = gl.createTexture();
  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let start = 0;
  let visible = false;
  let frame = 0;

  const layout = () => {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const width = Math.max(1, Math.round(canvas.clientWidth * dpr));
    const height = Math.max(1, Math.round(canvas.clientHeight * dpr));
    canvas.width = width;
    canvas.height = height;
    gl.viewport(0, 0, width, height);

    const paint = document.createElement('canvas');
    paint.width = width;
    paint.height = height;
    const ctx = paint.getContext('2d')!;
    ctx.font = `700 100px ${family}`;
    const measured = ctx.measureText(text).width;
    const size = Math.min((100 * width * 0.98) / measured, height * 0.84);
    ctx.font = `700 ${size}px ${family}`;
    ctx.textBaseline = 'alphabetic';
    const total = ctx.measureText(text).width;
    const left = (width - total) / 2;
    const metrics = ctx.measureText(text);
    const baseline = (height + metrics.actualBoundingBoxAscent - metrics.actualBoundingBoxDescent) / 2;
    ctx.fillStyle = '#fff';
    ctx.fillText(text, left, baseline);

    const bounds = new Float32Array(9);
    for (let i = 0; i < text.length && i < 8; i += 1) {
      bounds[i] = i === 0 ? 0 : (left + ctx.measureText(text.slice(0, i)).width) / width;
    }
    bounds[text.length] = 1;

    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, paint);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.uniform1i(uniform('mask'), 0);
    gl.uniform1fv(uniform('bounds[0]'), bounds);
    gl.uniform1f(uniform('count'), Math.min(text.length, 8));
  };

  const draw = (now: number) => {
    if (!start) start = now;
    const elapsed = (now - start) / 1000;
    gl.uniform1f(uniform('time'), reduce ? 4 : elapsed);
    gl.uniform1f(uniform('progress'), reduce ? 1 : Math.min(elapsed / 1.6, 1));
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    frame = visible && !reduce ? requestAnimationFrame(draw) : 0;
  };

  layout();
  canvas.hidden = false;
  fallback?.setAttribute('hidden', '');
  layout();

  new IntersectionObserver((entries) => {
    visible = entries.some((entry) => entry.isIntersecting);
    if (visible && !frame) {
      start = 0;
      frame = requestAnimationFrame(draw);
    }
  }).observe(canvas);

  let resizing = 0;
  new ResizeObserver(() => {
    cancelAnimationFrame(resizing);
    resizing = requestAnimationFrame(() => {
      layout();
      if (!frame) requestAnimationFrame(draw);
    });
  }).observe(canvas);
};

const canvases = document.querySelectorAll<HTMLCanvasElement>('[data-footer-shader]');
if (canvases.length > 0) {
  document.fonts.ready.then(() => {
    for (const canvas of canvases) build(canvas, canvas.parentElement?.querySelector<HTMLElement>('[data-footer-fallback]') ?? null);
  });
}
