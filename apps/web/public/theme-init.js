(function () {
  var root = document.documentElement;
  var pick = null;
  try { pick = localStorage.getItem('pandu-tema'); } catch (e) {}
  var dark = pick === 'gelap' || (pick !== 'terang' && matchMedia('(prefers-color-scheme: dark)').matches);
  root.classList.toggle('dark', dark);
  root.setAttribute('data-theme', dark ? 'dark' : 'light');
})();
