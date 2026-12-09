// views/admin/partials/admin-layout.ejs-এর ফ্ল্যাশ টোস্ট।
// বার্তাগুলো JSON ডেটা ব্লক (admin-partials-flashConfig) থেকে আসে; দেখানো হয়
// ডিজাইন সিস্টেমের টোস্টে (public/js/admin-ui.js → AdminUI.toast)।
//
// টেমপ্লেটে Array.isArray() শর্তটা রাখা হয়েছে। কারণ কিছু অ্যাডমিন পেজ
// (backups, feature-flags, roles, sentry-status, notification-templates)
// render locals-এ `error` নামে একটা *স্ট্রিং* পাঠায় পেজের ভেতরে দেখানোর
// জন্য, যা ফ্ল্যাশ অ্যারেটাকে shadow করত।
//
// window.Bet420Toast পুরোনো পেজ-স্ক্রিপ্টগুলোর জন্য রাখা — show() এখন AdminUI-তে যায়।

(function () {
  var cfg = {};
  var el = document.getElementById('admin-partials-flashConfig');
  if (el) { try { cfg = JSON.parse(el.textContent) || {}; } catch (e) { cfg = {}; } }

  window.Bet420Toast = {
    show: function (message, type, duration) {
      if (!message) return;
      var tp = type === 'success' || type === 'error' || type === 'warning' ? type : 'info';
      if (window.AdminUI) window.AdminUI.toast(message, tp, { duration: duration });
    },
    setLoading: function (btn, loading, loadingText) {
      if (!btn) return;
      if (loading) {
        if (!btn.dataset.bet420OriginalHtml) btn.dataset.bet420OriginalHtml = btn.innerHTML;
        btn.disabled = true;
        btn.classList.add('is-loading');
        var sp = document.createElement('span');
        sp.className = 'ui-spinner';
        btn.textContent = '';
        btn.appendChild(sp);
        btn.appendChild(document.createTextNode(' ' + (loadingText || '…')));
      } else {
        btn.disabled = false;
        btn.classList.remove('is-loading');
        if (btn.dataset.bet420OriginalHtml) btn.innerHTML = btn.dataset.bet420OriginalHtml;
      }
    }
  };
  document.addEventListener('DOMContentLoaded', function () {
    (cfg.success || []).forEach(function (msg) { window.Bet420Toast.show(msg, 'success'); });
    (cfg.error || []).forEach(function (msg) { window.Bet420Toast.show(msg, 'error'); });
  });
})();
