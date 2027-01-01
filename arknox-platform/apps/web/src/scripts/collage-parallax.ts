const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;

document.querySelectorAll<HTMLElement>('[data-collage]').forEach((stage) => {
  if (reduce) return;
  const layers = [...stage.querySelectorAll<HTMLElement>('[data-depth]')].map((el) => ({ el, depth: Number(el.dataset.depth) }));
  let tx = 0;
  let ty = 0;
  let x = 0;
  let y = 0;
  let frame = 0;

  const step = () => {
    x += (tx - x) * 0.08;
    y += (ty - y) * 0.08;
    for (const { el, depth } of layers) el.style.transform = `translate3d(${x * depth}px, ${y * depth}px, 0)`;
    frame = Math.abs(tx - x) > 0.001 || Math.abs(ty - y) > 0.001 ? requestAnimationFrame(step) : 0;
  };
  const run = () => {
    if (!frame) frame = requestAnimationFrame(step);
  };

  stage.addEventListener('pointermove', (event) => {
    if (event.pointerType !== 'mouse') return;
    const rect = stage.getBoundingClientRect();
    tx = (event.clientX - rect.left) / rect.width - 0.5;
    ty = (event.clientY - rect.top) / rect.height - 0.5;
    run();
  });
  stage.addEventListener('pointerleave', () => {
    tx = 0;
    ty = 0;
    run();
  });
});
