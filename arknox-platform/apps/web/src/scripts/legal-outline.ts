const root = document.querySelector('[data-legal-outline]');

if (root) {
  const links = [...root.querySelectorAll<HTMLAnchorElement>('.outline-link')];
  const targets = links
    .map((link) => document.getElementById(decodeURIComponent(link.hash.slice(1))))
    .filter((node): node is HTMLElement => node !== null);

  const activate = (id: string) => {
    for (const link of links) {
      const on = decodeURIComponent(link.hash.slice(1)) === id;
      link.classList.toggle('is-active', on);
      if (on) link.setAttribute('aria-current', 'location');
      else link.removeAttribute('aria-current');
    }
  };

  const observer = new IntersectionObserver(
    (entries) => {
      const visible = entries.filter((entry) => entry.isIntersecting).sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top);
      if (visible[0]) activate(visible[0].target.id);
    },
    { rootMargin: '0px 0px -70% 0px' },
  );
  for (const node of targets) observer.observe(node);
  if (targets[0]) activate(targets[0].id);
}
