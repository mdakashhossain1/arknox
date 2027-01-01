for (const section of document.querySelectorAll<HTMLElement>('[data-cta232]')) {
  const observer = new IntersectionObserver(
    ([entry]) => {
      if (!entry.isIntersecting) return;
      section.dataset.in = '';
      observer.disconnect();
    },
    { threshold: 0.2 },
  );
  observer.observe(section);
}
