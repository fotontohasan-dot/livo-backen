// views/profile/missions.ejs-এর ক্লায়েন্ট কোড (শুধু ট্যাব ও প্রোগ্রেস বার অ্যানিমেশন; ডাটা সার্ভার থেকে)
(function () {
  var tabs = document.querySelectorAll('.mtab');
  var panels = document.querySelectorAll('.mtab-panel');
  function paint(panel) {
    panel.querySelectorAll('.ms-bar i').forEach(function (b) {
      var w = Math.max(0, Math.min(100, Number(b.getAttribute('data-w')) || 0));
      requestAnimationFrame(function () { b.style.width = w + '%'; });
    });
  }
  tabs.forEach(function (btn) {
    btn.addEventListener('click', function () {
      tabs.forEach(function (b) { b.classList.remove('ms-on'); b.setAttribute('aria-selected', 'false'); });
      btn.classList.add('ms-on'); btn.setAttribute('aria-selected', 'true');
      panels.forEach(function (p) { p.hidden = true; });
      var p = document.querySelector('.mtab-panel[data-panel="' + btn.dataset.tab + '"]');
      if (p) { p.hidden = false; paint(p); }
    });
  });
  var first = document.querySelector('.mtab-panel:not([hidden])');
  if (first) paint(first);
})();
