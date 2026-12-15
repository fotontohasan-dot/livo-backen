// Game card images: if a provider image fails to load (404, blocked, bad link), swap it for the
// card's placeholder instead of showing a broken-image icon. Display only — nothing is stored.
(function () {
  document.addEventListener('error', function (e) {
    var img = e.target;
    if (!img || img.tagName !== 'IMG') return;
    var card = img.closest && img.closest('.game-card, .cs-card');
    if (!card) return;
    var ph = document.createElement('div');
    ph.className = card.classList.contains('cs-card') ? 'cs-thumb-fallback' : 'game-thumb-fallback';
    ph.textContent = '\uD83C\uDFB2';
    img.replaceWith(ph);
  }, true);
})();
