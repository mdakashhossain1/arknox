const nav = document.querySelector<HTMLElement>('[data-nav]');

if (nav) {
  const viewport = nav.querySelector<HTMLElement>('[data-viewport]')!;
  const triggers = [...nav.querySelectorAll<HTMLElement>('[data-trigger]')];
  const panels = [...nav.querySelectorAll<HTMLElement>('[data-panel]')];
  let active: string | null = null;
  let timer = 0;

  const show = (key: string | null) => {
    window.clearTimeout(timer);
    if (key === active) return;
    const previous = active;
    active = key;
    viewport.classList.toggle('hidden', key === null);
    viewport.classList.toggle('flex', key !== null);
    viewport.dataset.state = key === null ? 'closed' : 'open';
    for (const trigger of triggers) {
      const open = trigger.dataset.trigger === key;
      trigger.dataset.state = open ? 'open' : 'closed';
      trigger.setAttribute('aria-expanded', String(open));
    }
    const from = previous === null ? -1 : triggers.findIndex((trigger) => trigger.dataset.trigger === previous);
    const to = triggers.findIndex((trigger) => trigger.dataset.trigger === key);
    for (const panel of panels) {
      panel.hidden = panel.dataset.panel !== key;
      if (from >= 0 && to >= 0) panel.dataset.motion = to > from ? 'from-end' : 'from-start';
      else delete panel.dataset.motion;
    }
  };
  const later = () => {
    window.clearTimeout(timer);
    timer = window.setTimeout(() => show(null), 160);
  };

  for (const trigger of triggers) {
    const key = trigger.dataset.trigger!;
    trigger.addEventListener('pointerenter', (event) => {
      if (event.pointerType === 'mouse') show(key);
    });
    trigger.addEventListener('click', () => show(active === key ? null : key));
    trigger.addEventListener('pointerleave', (event) => {
      if (event.pointerType === 'mouse') later();
    });
  }
  viewport.addEventListener('pointerenter', () => window.clearTimeout(timer));
  viewport.addEventListener('pointerleave', (event) => {
    if (event.pointerType === 'mouse') later();
  });
  nav.querySelector('ul')?.addEventListener('pointerenter', () => window.clearTimeout(timer));

  document.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape') return;
    const opener = triggers.find((trigger) => trigger.dataset.trigger === active);
    show(null);
    mobile(false);
    opener?.focus();
  });
  document.addEventListener('click', (event) => {
    if (event.target instanceof Node && !nav.contains(event.target)) show(null);
  });
  viewport.addEventListener('click', (event) => {
    if ((event.target as HTMLElement).closest('a')) show(null);
  });

  const drawer = nav.querySelector<HTMLElement>('[data-mobile]')!;
  const toggle = nav.querySelector<HTMLElement>('[data-mobile-toggle]')!;
  const back = nav.querySelector<HTMLElement>('[data-mobile-back]')!;
  const views = [...drawer.querySelectorAll<HTMLElement>('[data-view]')];

  const view = (name: string, direction: 'forward' | 'back' | 'none') => {
    drawer.dataset.dir = direction;
    for (const entry of views) entry.hidden = entry.dataset.view !== name;
    back.hidden = name === 'root';
  };
  function mobile(open: boolean) {
    drawer.hidden = !open;
    toggle.setAttribute('aria-expanded', String(open));
    document.documentElement.style.overflow = open ? 'hidden' : '';
    document.body.style.overflow = open ? 'hidden' : '';
    if (open) {
      drawer.style.top = `${nav!.closest('header')!.getBoundingClientRect().bottom}px`;
      view('root', 'none');
    }
  }
  toggle.addEventListener('click', () => mobile(drawer.hasAttribute('hidden')));
  for (const button of drawer.querySelectorAll<HTMLElement>('[data-open]')) button.addEventListener('click', () => view(button.dataset.open!, 'forward'));
  drawer.querySelector('[data-back]')?.addEventListener('click', () => view('root', 'back'));
  matchMedia('(min-width: 1024px)').addEventListener('change', (event) => {
    if (event.matches) mobile(false);
  });
}
