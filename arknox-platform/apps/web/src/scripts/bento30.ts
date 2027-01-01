const numbers = document.querySelectorAll<HTMLElement>('[data-count]');
const reduced = matchMedia('(prefers-reduced-motion: reduce)').matches;
if (numbers.length && !reduced) {
  const locale = document.documentElement.lang || 'en';
  const observer = new IntersectionObserver((entries) => {
    for (const entry of entries) {
      if (!entry.isIntersecting) continue;
      observer.unobserve(entry.target);
      const node = entry.target as HTMLElement;
      const target = Number(node.dataset.count);
      const format = new Intl.NumberFormat(locale, { useGrouping: node.dataset.plain === undefined });
      const start = performance.now();
      const tick = (now: number) => {
        const progress = Math.min((now - start) / 1400, 1);
        node.textContent = format.format(Math.round(target * (1 - (1 - progress) ** 3)));
        if (progress < 1) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    }
  });
  numbers.forEach((node) => observer.observe(node));
}
