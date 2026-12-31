const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
const fine = matchMedia('(hover: hover) and (pointer: fine)').matches;

if (fine && !calm) {
  let frame = 0;
  addEventListener('pointermove', (event) => {
    const card = (event.target as Element).closest<HTMLElement>('.spot');
    if (!card || frame) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      const box = card.getBoundingClientRect();
      card.style.setProperty('--mx', `${event.clientX - box.left}px`);
      card.style.setProperty('--my', `${event.clientY - box.top}px`);
    });
  }, { passive: true });
}

const tickers = document.querySelectorAll<HTMLElement>('[data-ticker]');
if (tickers.length && !calm && 'IntersectionObserver' in window) {
  const format = (node: HTMLElement) => new Intl.NumberFormat(document.documentElement.lang, { useGrouping: node.dataset.grouped === 'true' });
  const seen = new IntersectionObserver((entries) => {
    for (const entry of entries) {
      if (!entry.isIntersecting) continue;
      seen.unobserve(entry.target);
      const node = entry.target as HTMLElement;
      const target = Number(node.dataset.value);
      const out = format(node);
      const start = performance.now();
      const tick = (now: number) => {
        const t = Math.min((now - start) / 1400, 1);
        node.textContent = out.format(Math.round(target * (1 - (1 - t) ** 3)));
        if (t < 1) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    }
  }, { threshold: 0.6 });
  tickers.forEach((node) => seen.observe(node));
}

for (const root of document.querySelectorAll<HTMLElement>('[data-tabs]')) {
  const list = root.querySelector<HTMLElement>('[role=tablist]')!;
  const tabs = [...list.querySelectorAll<HTMLElement>('[role=tab]')];
  const panels = [...root.querySelectorAll<HTMLElement>('[role=tabpanel]')];
  const mark = root.querySelector<HTMLElement>('.tab-ind');
  const show = (active: number) => {
    tabs.forEach((tab, index) => {
      tab.setAttribute('aria-selected', String(index === active));
      tab.tabIndex = index === active ? 0 : -1;
    });
    panels.forEach((panel, index) => (panel.hidden = index !== active));
    const box = tabs[active].getBoundingClientRect();
    const base = list.getBoundingClientRect();
    mark?.style.setProperty('--x', `${box.left - base.left}px`);
    mark?.style.setProperty('--w', `${box.width}px`);
  };
  const flip = document.documentElement.dir === 'rtl' ? -1 : 1;
  let current = Math.max(0, tabs.findIndex((tab) => tab.getAttribute('aria-selected') === 'true'));
  tabs.forEach((tab, index) => {
    tab.addEventListener('click', () => show((current = index)));
    tab.addEventListener('keydown', (event) => {
      const step = { ArrowRight: flip, ArrowDown: 1, ArrowLeft: -flip, ArrowUp: -1 }[event.key] ?? 0;
      const next = event.key === 'Home' ? 0 : event.key === 'End' ? tabs.length - 1 : (index + step + tabs.length) % tabs.length;
      if (!step && event.key !== 'Home' && event.key !== 'End') return;
      event.preventDefault();
      show((current = next));
      tabs[next].focus();
    });
  });
  show(current);
  root.dataset.ready = '';
  addEventListener('resize', () => show(current), { passive: true });
}
