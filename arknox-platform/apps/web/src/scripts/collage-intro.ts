const sections = document.querySelectorAll<HTMLElement>('[data-collage-intro]');

if (sections.length > 0) {
  const observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (!entry.isIntersecting) continue;
        (entry.target as HTMLElement).dataset.in = '';
        observer.unobserve(entry.target);
      }
    },
    { threshold: 0.25 },
  );
  for (const section of sections) observer.observe(section);
}
