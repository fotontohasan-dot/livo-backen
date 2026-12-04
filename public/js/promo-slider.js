/* হোম প্রোমো ব্যানার স্লাইডার — প্রতি ৩ সেকেন্ডে অটো-স্লাইড (ডান→বাম), সোয়াইপ ও ডট সাপোর্টসহ */
(function () {
  var root = document.getElementById('promoSlider');
  if (!root) return;
  var track = root.querySelector('.ps-track');
  var slides = root.querySelectorAll('.ps-slide');
  var dots = root.querySelectorAll('.ps-dot');
  var n = slides.length, idx = 0, timer = null, INTERVAL = 3000;
  var reduce = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (n < 2) return;

  function go(i) {
    idx = (i + n) % n;
    track.style.transform = 'translateX(' + (-idx * 100) + '%)';
    for (var d = 0; d < dots.length; d++) dots[d].classList.toggle('active', d === idx);
  }
  function start() { if (reduce) return; stop(); timer = setInterval(function () { go(idx + 1); }, INTERVAL); }
  function stop() { if (timer) { clearInterval(timer); timer = null; } }

  for (var d = 0; d < dots.length; d++) (function (k) {
    dots[k].addEventListener('click', function () { go(k); start(); });
  })(d);

  var sx = 0, dx = 0, drag = false, moved = false;
  root.addEventListener('touchstart', function (e) { sx = e.touches[0].clientX; dx = 0; drag = true; moved = false; stop(); }, { passive: true });
  root.addEventListener('touchmove', function (e) { if (!drag) return; dx = e.touches[0].clientX - sx; if (Math.abs(dx) > 10) moved = true; }, { passive: true });
  root.addEventListener('touchend', function () {
    if (!drag) return; drag = false;
    if (Math.abs(dx) > 40) go(dx < 0 ? idx + 1 : idx - 1);
    start();
  });
  root.addEventListener('click', function (e) { if (moved) { e.preventDefault(); moved = false; } }, true);
  root.addEventListener('mouseenter', stop);
  root.addEventListener('mouseleave', start);
  document.addEventListener('visibilitychange', function () { document.hidden ? stop() : start(); });
  go(0); start();
})();
