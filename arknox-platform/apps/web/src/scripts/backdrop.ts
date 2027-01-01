const vertex = 'attribute vec2 p;void main(){gl_Position=vec4(p,0.,1.);}';

const bufferFragment = `
precision highp float;
uniform sampler2D prev;uniform vec2 res;uniform vec3 pts[3];uniform float grid;
void main(){
  vec2 uv=gl_FragCoord.xy/res;float ar=res.y/res.x;uv.y*=ar;
  vec2 cell=(floor(uv*grid)+.5)/grid;
  vec4 s=texture2D(prev,gl_FragCoord.xy/res);float age=s.r;float on=s.g;float hit=0.;
  for(int i=0;i<3;i++){ if(pts[i].z>0.){ vec2 m=pts[i].xy;m.y*=ar; hit=max(hit,1.-step(.045,distance(cell,m))); } }
  if(hit>0.){age=0.;on=1.;}
  else if(on>.5){age=min(age+.05,1.);if(age>=1.){age=0.;on=0.;}}
  else{age=0.;on=0.;}
  gl_FragColor=vec4(age,on,0.,1.);
}`;

const gridFragment = `
precision highp float;
uniform sampler2D state;uniform vec2 res;uniform float grid;uniform vec3 ink;uniform vec3 accent;
float sdBox(vec2 p,vec2 a,vec2 b,float th){float l=length(b-a);vec2 d=(b-a)/l;vec2 q=p-(a+b)*.5;q=mat2(d.x,-d.y,d.y,d.x)*q;q=abs(q)-vec2(l*.5,th);return length(max(q,0.))+min(max(q.x,q.y),0.);}
void main(){
  vec2 uv=gl_FragCoord.xy/res;float ar=res.y/res.x;uv.y*=ar;
  vec2 f=fract(uv*grid);
  vec4 d=texture2D(state,gl_FragCoord.xy/res);
  float shape=0.;
  if(d.g>.5){
    float sq=1.-step(.33,d.r);
    float cr=step(.33,d.r)*(1.-step(.66,d.r));
    float ln=step(.66,d.r);
    vec2 c=f-.5;
    float square=step(abs(c.x),.4)*step(abs(c.y),.4);
    float cross=max(1.-step(.01,sdBox(f,vec2(.32,.68),vec2(.68,.32),.028)),1.-step(.01,sdBox(f,vec2(.32,.32),vec2(.68,.68),.028)));
    float line=1.-step(.01,sdBox(f,vec2(.32,.32),vec2(.68,.68),.028));
    shape=sq*square+cr*cross+ln*line;
  }
  float dots=step(.94,f.x)*step(.94,f.y);
  float a=max(shape*.10,dots*.22);
  vec3 col=shape>.5?accent:ink;
  gl_FragColor=vec4(col*a,a);
}`;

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

const startGrid = (canvas: HTMLCanvasElement) => {
  const gl = canvas.getContext('webgl', { premultipliedAlpha: true, alpha: true, antialias: false });
  if (!gl) return;
  quad(gl);
  const buffer = compile(gl, bufferFragment);
  const image = compile(gl, gridFragment);
  const textures: WebGLTexture[] = [];
  const targets: WebGLFramebuffer[] = [];
  let width = 0;
  let height = 0;
  let ink = readColour('--ink');
  let accent = readColour('--accent');
  const pointer = { x: -1, y: -1, live: false };

  const allocate = () => {
    width = canvas.clientWidth;
    height = canvas.clientHeight;
    canvas.width = width;
    canvas.height = height;
    for (let i = 0; i < 2; i++) {
      const texture = textures[i] ?? gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, texture);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
      for (const [name, value] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, name, value);
      const target = targets[i] ?? gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, target);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
      gl.clearColor(0, 0, 0, 1);
      gl.clear(gl.COLOR_BUFFER_BIT);
      textures[i] = texture;
      targets[i] = target;
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  };

  let read = 0;
  const frame = (time: number) => {
    const grid = width / 34;
    const wander = [0.5 + 0.42 * Math.sin(time / 3100), 0.5 + 0.38 * Math.sin(time / 2300 + 1)];
    const points = [pointer.live ? pointer.x : 0, pointer.live ? pointer.y : 0, pointer.live ? 1 : 0, wander[0], wander[1], 1, 0, 0, 0];
    const write = 1 - read;
    gl.bindFramebuffer(gl.FRAMEBUFFER, targets[write]);
    gl.viewport(0, 0, width, height);
    gl.useProgram(buffer);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, textures[read]);
    gl.uniform1i(gl.getUniformLocation(buffer, 'prev'), 0);
    gl.uniform2f(gl.getUniformLocation(buffer, 'res'), width, height);
    gl.uniform1f(gl.getUniformLocation(buffer, 'grid'), grid);
    gl.uniform3fv(gl.getUniformLocation(buffer, 'pts'), points);
    draw(gl, buffer);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindTexture(gl.TEXTURE_2D, textures[write]);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(image);
    gl.uniform1i(gl.getUniformLocation(image, 'state'), 0);
    gl.uniform2f(gl.getUniformLocation(image, 'res'), width, height);
    gl.uniform1f(gl.getUniformLocation(image, 'grid'), grid);
    gl.uniform3fv(gl.getUniformLocation(image, 'ink'), ink);
    gl.uniform3fv(gl.getUniformLocation(image, 'accent'), accent);
    draw(gl, image);
    read = write;
  };

  allocate();
  addEventListener('resize', allocate);
  addEventListener('pointermove', (event) => {
    pointer.x = event.clientX / width;
    pointer.y = 1 - event.clientY / height;
    pointer.live = event.pointerType === 'mouse';
  }, { passive: true });
  document.addEventListener('pointerleave', () => (pointer.live = false));
  new MutationObserver(() => {
    ink = readColour('--ink');
    accent = readColour('--accent');
  }).observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });

  if (reduced) {
    frame(0);
    return;
  }
  let last = 0;
  const loop = (time: number) => {
    requestAnimationFrame(loop);
    if (document.hidden || time - last < 33) return;
    last = time;
    frame(time);
  };
  requestAnimationFrame(loop);
};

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

const backdrop = document.querySelector<HTMLCanvasElement>('[data-backdrop]');
if (backdrop) startGrid(backdrop);
for (const section of document.querySelectorAll<HTMLElement>('.shader-invaders')) startInvaders(section);
export {};
