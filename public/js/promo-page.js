/* প্রমোশন পেজ: "বিস্তারিত" পপআপ খোলা/বন্ধ */
(function () {
  document.addEventListener('click', function (e) {
    var o = e.target.closest('[data-pc-open]');
    if (o) {
      var d = document.getElementById(o.getAttribute('data-pc-open'));
      if (d && d.showModal) d.showModal();
      return;
    }
    if (e.target.closest('[data-pc-close]')) { var p = e.target.closest('dialog'); if (p) p.close(); return; }
    if (e.target.classList && e.target.classList.contains('pc-dlg')) e.target.close(); // backdrop ক্লিক
  });
})();
