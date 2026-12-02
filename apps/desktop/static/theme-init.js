(() => {
  try {
    const saved = localStorage.getItem('vfs-observatory-theme');
    if (saved === 'light' || saved === 'dark') {
      document.documentElement.dataset.theme = saved;
    }
  } catch {
    // Storage can be unavailable in hardened webviews; dark remains the default.
  }
})();
