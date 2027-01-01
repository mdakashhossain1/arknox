const section = document.querySelector<HTMLElement>('[data-story6]');
const track = section?.querySelector<HTMLElement>('[data-s6-track]');
if (section && track) {
  const count = track.children.length;
  const observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (!entry.isIntersecting) continue;
        const index = Number((entry.target as HTMLElement).dataset.s6Chapter);
        track.style.transform = `translateY(-${(index * 100) / count}%)`;
      }
    },
    { threshold: 0.1 },
  );
  section.querySelectorAll('[data-s6-chapter]').forEach((chapter) => observer.observe(chapter));
}
