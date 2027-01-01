export {};

const radius = 1.2;
const gap = 6;
const speedMin = 0.2;
const speedMax = 5;
const speedScale = 1;
const opacity = 0.6;
const glowColor = 'rgba(0, 170, 255, 0.85)';

interface Dot {
  x: number;
  y: number;
  phase: number;
  speed: number;
}

const isDark = () => {
  const theme = document.documentElement.dataset.theme;
  if (theme) return theme === 'dark';
  return matchMedia('(prefers-color-scheme: dark)').matches;
};

const start = (container: HTMLElement) => {
  const canvas = container.querySelector('canvas');
  const ctx = canvas?.getContext('2d');
  if (!canvas || !ctx) return;

  const reduced = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const dpr = Math.min(Math.max(1, devicePixelRatio || 1), 2);
  let dots: Dot[] = [];
  let visible = true;

  const build = () => {
    const { width, height } = container.getBoundingClientRect();
    canvas.width = Math.max(1, Math.floor(width * dpr));
    canvas.height = Math.max(1, Math.floor(height * dpr));
    canvas.style.width = `${Math.floor(width)}px`;
    canvas.style.height = `${Math.floor(height)}px`;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    dots = [];
    const cols = Math.ceil(width / gap) + 2;
    const rows = Math.ceil(height / gap) + 2;
    const span = Math.max(speedMax - speedMin, 0);
    for (let i = -1; i < cols; i++) {
      for (let j = -1; j < rows; j++) {
        dots.push({ x: i * gap + (j % 2 === 0 ? 0 : gap * 0.5), y: j * gap, phase: Math.random() * Math.PI * 2, speed: speedMin + Math.random() * span });
      }
    }
  };

  const draw = (now: number) => {
    if (visible) {
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      ctx.save();
      ctx.fillStyle = isDark() ? 'rgba(255, 255, 255, 0.7)' : 'rgba(0,0,0,0.7)';
      const time = (now / 1000) * speedScale;
      for (const dot of dots) {
        const mod = (time * dot.speed + dot.phase) % 2;
        const lin = mod < 1 ? mod : 2 - mod;
        const alpha = 0.25 + 0.55 * lin;
        if (alpha > 0.6) {
          ctx.shadowColor = glowColor;
          ctx.shadowBlur = 6 * ((alpha - 0.6) / 0.4);
        } else {
          ctx.shadowColor = 'transparent';
          ctx.shadowBlur = 0;
        }
        ctx.globalAlpha = alpha * opacity;
        ctx.beginPath();
        ctx.arc(dot.x, dot.y, radius, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.restore();
    }
    if (!reduced) requestAnimationFrame(draw);
  };

  build();
  new ResizeObserver(() => {
    build();
    if (reduced) requestAnimationFrame(draw);
  }).observe(container);
  new IntersectionObserver((entries) => { visible = entries[0]?.isIntersecting ?? true; }, { threshold: 0.1 }).observe(container);
  requestAnimationFrame(draw);
};

document.querySelectorAll<HTMLElement>('[data-dotted-glow]').forEach(start);
