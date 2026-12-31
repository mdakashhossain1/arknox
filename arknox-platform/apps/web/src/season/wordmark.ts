const bar = document.querySelector<SVGElement>('[data-wordmark]');

if (bar) {
  bar.querySelectorAll<SVGElement>('[data-x]').forEach((dot) => dot.style.setProperty('animation-delay', `${Number(dot.dataset.x) * 28}ms`));
  if ('IntersectionObserver' in window) {
    const watcher = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) {
        bar.classList.add('dm-go');
        watcher.disconnect();
      }
    }, { threshold: 0.6 });
    watcher.observe(bar);
  }
}
