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
