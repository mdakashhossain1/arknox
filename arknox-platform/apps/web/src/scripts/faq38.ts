for (const item of document.querySelectorAll<HTMLElement>('#faq li')) {
  const dialog = item.querySelector<HTMLDialogElement>('[data-faq-dialog]');
  if (!dialog) continue;
  item.querySelector('[data-faq-open]')?.addEventListener('click', () => dialog.showModal());
  item.querySelector('[data-faq-close]')?.addEventListener('click', () => dialog.close());
  dialog.addEventListener('click', (event) => {
    if (event.target === dialog) dialog.close();
  });
}
