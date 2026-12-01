// views/profile/missions.ejs-এর ক্লায়েন্ট কোড (ট্যাব বদল — শুধু UI)।
(function () {
  var tabs = document.querySelectorAll('.mtab');
  if (tabs.length) tabs[0].classList.add('active');
  tabs.forEach(function (btn) {
    btn.addEventListener('click', function () {
      tabs.forEach(function (b) { b.classList.remove('active'); });
      btn.classList.add('active');
      document.querySelectorAll('.mtab-panel').forEach(function (p) { p.style.display = 'none'; });
      var panel = document.querySelector('.mtab-panel[data-panel="' + btn.dataset.tab + '"]');
      if (panel) panel.style.display = 'block';
    });
  });
})();
