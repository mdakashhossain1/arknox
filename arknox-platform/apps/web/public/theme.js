try {
  const saved = localStorage.getItem('arknox.theme');
  if (saved === 'dark' || saved === 'light') document.documentElement.dataset.theme = saved;
} catch {}
