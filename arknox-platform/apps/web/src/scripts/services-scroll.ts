const roots = document.querySelectorAll<HTMLElement>('[data-services-scroll]');

for (const root of roots) {
  const steps = root.querySelectorAll<HTMLElement>('[data-service-step]');
  const observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) root.dataset.step = (entry.target as HTMLElement).dataset.serviceStep ?? '0';
      }
    },
    { rootMargin: '0px 0px -60% 0px' },
  );
  for (const step of steps) observer.observe(step);
}
