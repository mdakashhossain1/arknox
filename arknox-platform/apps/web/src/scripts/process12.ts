const section = document.querySelector<HTMLElement>('[data-process12]');
if (section) {
  const stages = [...section.querySelectorAll<HTMLElement>('[data-p12-stage]')];
  const track = section.querySelector<HTMLElement>('[data-p12-track]')!;
  const fill = section.querySelector<HTMLElement>('[data-p12-fill]')!;
  const reduced = matchMedia('(prefers-reduced-motion: reduce)').matches;

  const light = (count: number, fraction: number) => {
    stages.forEach((stage, index) => {
      const lit = reduced || index < count;
      stage.classList.toggle('p12-lit', lit);
    });
    fill.style.transform = `scaleY(${reduced ? 1 : fraction})`;
  };

  const measure = () => {
    const dots = stages.map((stage) => stage.getBoundingClientRect().top + 8);
    const length = Math.max(0, dots[dots.length - 1] - dots[0]);
    track.style.height = `${length}px`;
    track.style.bottom = 'auto';
    fill.style.height = `${length}px`;
    fill.style.bottom = 'auto';
    const trigger = innerHeight * 0.8;
    const count = Math.max(1, dots.filter((top) => top <= trigger).length);
    const span = Math.max(1, dots[dots.length - 1] - dots[0]);
    const line = Math.min(1, Math.max(0, (trigger - dots[0]) / span));
    const lit = (dots[count - 1] - dots[0]) / span;
    light(count, Math.max(line, lit));
  };

  addEventListener('scroll', measure, { passive: true });
  addEventListener('resize', measure);
  measure();
}
