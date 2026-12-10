// views/admin/users.ejs — একসাথে কয়েকজন ইউজার ব্লক।
// বাছাই করলে নিচে বার; নিশ্চিতকরণ ডিজাইন সিস্টেমের মডালে (AdminUI.confirm), সংখ্যাসহ।
// লেখাগুলো <script type="application/json" id="users-i18n"> থেকে — দুই ভাষাতেই।
(function () {
  'use strict';
  var L = {};
  try { L = JSON.parse((document.getElementById('users-i18n') || {}).textContent || '{}'); } catch (e) { L = {}; }
  var bar = document.getElementById('bulkActionBar');
  var countEl = document.getElementById('bulkSelectedCount');
  function ids() {
    return Array.prototype.map.call(document.querySelectorAll('.user-row-check:checked'), function (el) { return el.getAttribute('data-id'); });
  }
  function update() {
    var n = ids().length;
    var all = document.querySelectorAll('.user-row-check');
    document.querySelectorAll('[data-users-select-all]').forEach(function (cb) { cb.checked = all.length > 0 && n === all.length; });
    if (countEl) countEl.textContent = String(n);
    if (bar) bar.hidden = n === 0;
  }
  function toggleAll(cb) {
    document.querySelectorAll('.user-row-check').forEach(function (el) { el.checked = cb.checked; });
    update();
  }
  function clear() {
    document.querySelectorAll('.user-row-check').forEach(function (el) { el.checked = false; });
    update();
  }
  function bulkBan() {
    var list = ids();
    if (!list.length || !window.AdminUI) return;
    window.AdminUI.confirm({
      title: L.confirm_title, message: L.confirm_msg, danger: true, confirmLabel: L.ok,
      details: [{ label: L.count, value: String(list.length), amount: true }]
    }).then(function (ok) {
      if (!ok) return;
      fetch('/admin/users/bulk-ban', {
        method: 'POST', credentials: 'same-origin',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ ids: list })
      }).then(function (r) { return r.json(); }).then(function (d) {
        if (d && d.success) {
          window.AdminUI.toast(String(L.done || '').replace('{ok}', d.succeeded).replace('{fail}', d.failed), d.failed ? 'warning' : 'success');
          setTimeout(function () { window.location.reload(); }, 900);
        } else window.AdminUI.toast((d && d.error) || L.failed, 'error');
      }).catch(function () { window.AdminUI.toast(L.failed, 'error'); });
    });
  }
  document.addEventListener('change', function (e) {
    if (!e.target.matches) return;
    if (e.target.matches('[data-users-check]')) update();
    else if (e.target.matches('[data-users-select-all]')) toggleAll(e.target);
  });
  document.querySelectorAll('[data-users-action]').forEach(function (btn) {
    btn.addEventListener('click', function () {
      var a = btn.getAttribute('data-users-action');
      if (a === 'clear') clear(); else if (a === 'bulk-ban') bulkBan();
    });
  });
})();
