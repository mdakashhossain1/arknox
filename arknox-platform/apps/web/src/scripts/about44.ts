const stage = document.querySelector<HTMLElement>('[data-about44]');
if (stage && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
  let tx = 0;
  let ty = 0;
  let x = 0;
  let y = 0;
  stage.addEventListener('pointermove', (event) => {
    const rect = stage.getBoundingClientRect();
    tx = (event.clientX - rect.left) / rect.width - 0.5;
    ty = (event.clientY - rect.top) / rect.height - 0.5;
  });
  stage.addEventListener('pointerleave', () => {
    tx = 0;
    ty = 0;
  });
  const tick = () => {
    x += (tx - x) * 0.08;
    y += (ty - y) * 0.08;
    stage.style.setProperty('--mx', x.toFixed(4));
    stage.style.setProperty('--my', y.toFixed(4));
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
}
