// /admin/games/providers/setup — "Fill from DB 260908" fills the empty fields of one
// provider form with the values from the whitelisting email (data-suggested).
// Nothing is saved until the admin presses Save. Secrets are never suggested.
(function () {
  document.querySelectorAll('[data-fill-suggested]').forEach(function (btn) {
    btn.addEventListener('click', function () {
      var form = btn.closest('form');
      if (!form) return;
      form.querySelectorAll('[data-suggested]').forEach(function (el) {
        var v = el.getAttribute('data-suggested');
        if (v && !el.value) el.value = v;
      });
    });
  });
})();
