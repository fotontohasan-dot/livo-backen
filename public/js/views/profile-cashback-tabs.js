// রিবেট পেজের ট্যাব (শুধু UI)
(function () {
  var tabs = document.querySelectorAll('.rb-tabs .mtab');
  if (!tabs.length) return;
  function show(key) {
    tabs.forEach(function (b) { b.classList.toggle('active', b.dataset.tab === key); b.setAttribute('aria-selected', b.dataset.tab === key ? 'true' : 'false'); });
    document.querySelectorAll('.mtab-panel').forEach(function (p) { p.style.display = p.dataset.panel === key ? 'block' : 'none'; });
  }
  tabs.forEach(function (b) { b.addEventListener('click', function () { show(b.dataset.tab); }); });
  show('mine');
})();
// ভাসমান বোতাম (শুধু UI): × লুকায়, ↑ উপরে যায়
(function () {
  var f = document.querySelector('.rb-fabs'); if (!f) return;
  var x = f.querySelector('.rb-x'), up = f.querySelector('.rb-up');
  if (x) x.addEventListener('click', function () { f.classList.add('rb-off'); });
  if (up) up.addEventListener('click', function () { window.scrollTo({ top: 0, behavior: 'smooth' }); });
})();
