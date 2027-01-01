const vertex = 'attribute vec2 p;void main(){gl_Position=vec4(p,0.,1.);}';

const invaderFragment = `
precision highp float;
uniform vec2 res;uniform float time;uniform vec3 ink;
float rand(float x){return fract(sin(x)*4358.5453123);}
float rand2(vec2 co){return fract(sin(dot(co.xy,vec2(12.9898,78.233)))*43758.5357);}
float invader(vec2 p,float n){p.x=abs(p.x);p.y=floor(p.y-5.);return step(p.x,2.)*step(1.,floor(mod(n/(exp2(floor(p.x-3.*p.y))),2.)));}
float ring(vec2 uv,float rnd){float t=.6*(time+.2*rnd);float i=floor(t/2.);vec2 pos=2.*vec2(rand(i*.123),rand(i*2.371))-1.;return smoothstep(.2,0.,abs(length(uv-pos)-mod(t,2.)));}
void main(){
  vec2 p=gl_FragCoord.xy;vec2 uv=p/res-.5;p.y+=20.*time;
  float r=rand2(floor(p/8.));vec2 ip=mod(p,8.)-4.;
  float a=invader(ip,809999.*r)*(.06+.3*ring(uv,r)+max(0.,.2*sin(10.*r*time)));
  a=clamp(a*1.6,0.,.5);
  gl_FragColor=vec4(ink*a,a);
}`;

const parse = (value: string) => {
  const found = value.match(/[\d.]+/g)?.slice(0, 3).map(Number) ?? [0, 0, 0];
  return found.map((channel) => channel / 255) as [number, number, number];
};
const readColour = (variable: string) => {
  const probe = document.createElement('span');
  probe.style.color = `var(${variable})`;
  probe.hidden = true;
  document.body.append(probe);
  const colour = parse(getComputedStyle(probe).color);
  probe.remove();
  return colour;
};

const compile = (gl: WebGLRenderingContext, fragment: string) => {
  const program = gl.createProgram()!;
  for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
    const shader = gl.createShader(type)!;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(shader));
    gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  return program;
};

const quad = (gl: WebGLRenderingContext) => {
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
};
const draw = (gl: WebGLRenderingContext, program: WebGLProgram) => {
  gl.useProgram(program);
  const location = gl.getAttribLocation(program, 'p');
  gl.enableVertexAttribArray(location);
  gl.vertexAttribPointer(location, 2, gl.FLOAT, false, 0, 0);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
};

const reduced = matchMedia('(prefers-reduced-motion: reduce)').matches;

const startInvaders = (section: HTMLElement) => {
  const canvas = document.createElement('canvas');
  canvas.setAttribute('aria-hidden', 'true');
  canvas.className = 'invaders-canvas pointer-events-none absolute inset-0 -z-10 size-full';
  section.prepend(canvas);
  const gl = canvas.getContext('webgl', { premultipliedAlpha: true, alpha: true, antialias: false });
  if (!gl) return;
  quad(gl);
  const program = compile(gl, invaderFragment);
  let ink = readColour('--ink');
  let visible = false;
  const size = () => {
    canvas.width = canvas.clientWidth;
    canvas.height = canvas.clientHeight;
    gl.viewport(0, 0, canvas.width, canvas.height);
  };
  size();
  addEventListener('resize', size);
  new MutationObserver(() => (ink = readColour('--ink'))).observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
  new IntersectionObserver(([entry]) => (visible = entry.isIntersecting)).observe(section);
  const render = (time: number) => {
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(program);
    gl.uniform2f(gl.getUniformLocation(program, 'res'), canvas.width, canvas.height);
    gl.uniform1f(gl.getUniformLocation(program, 'time'), (time / 1000) * 1.5);
    gl.uniform3fv(gl.getUniformLocation(program, 'ink'), ink);
    draw(gl, program);
  };
  if (reduced) {
    render(4000);
    return;
  }
  let last = 0;
  const loop = (time: number) => {
    requestAnimationFrame(loop);
    if (!visible || document.hidden || time - last < 40) return;
    last = time;
    render(time);
  };
  requestAnimationFrame(loop);
};

for (const section of document.querySelectorAll<HTMLElement>('.shader-invaders')) startInvaders(section);
export {};
