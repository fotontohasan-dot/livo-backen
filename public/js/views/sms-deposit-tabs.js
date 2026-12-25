// SMS ডিপোজিট পাতা: উপরের ট্যাব চাপলে শুধু ওই অংশ দেখায় (সব একসাথে নিচে নামে না)। নির্বাচনটা মনে রাখে।
(function () {
  'use strict';
  var nav = document.querySelector('.smsd-tabs');
  if (!nav) return;
  var panels = document.querySelectorAll('[data-tab-panel]');
  var KEY = 'smsdTab';
  function show(name) {
    var ok = false;
    panels.forEach(function (p) { var on = p.getAttribute('data-tab-panel') === name; p.hidden = !on; if (on) ok = true; });
    if (!ok) return false;
    nav.querySelectorAll('[data-tab-btn]').forEach(function (b) {
      var on = b.getAttribute('data-tab-btn') === name;
      b.classList.toggle('is-on', on);
      b.setAttribute('aria-selected', on ? 'true' : 'false');
    });
    try { sessionStorage.setItem(KEY, name); } catch (e) { /* ব্যক্তিগত মোডে উপেক্ষা */ }
    return true;
  }
  nav.addEventListener('click', function (e) {
    var b = e.target.closest('[data-tab-btn]');
    if (b) show(b.getAttribute('data-tab-btn'));
  });
  var saved;
  try { saved = sessionStorage.getItem(KEY); } catch (e) { saved = null; }
  if (saved) show(saved);
})();
