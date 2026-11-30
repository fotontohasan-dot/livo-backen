// Mission page tabs (design only): same tabs as before, new active-state styling.
document.querySelectorAll('.mtab').forEach(function (btn) {
  btn.addEventListener('click', function () {
    document.querySelectorAll('.mtab').forEach(function (b) { b.classList.remove('ms-on'); });
    btn.classList.add('ms-on');
    document.querySelectorAll('.mtab-panel').forEach(function (p) { p.style.display = 'none'; });
    var panel = document.querySelector('.mtab-panel[data-panel="' + btn.dataset.tab + '"]');
    if (panel) panel.style.display = 'block';
  });
});
