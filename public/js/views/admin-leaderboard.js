// views/admin/leaderboard.ejs-এর ক্লায়েন্ট কোড।
// আগে টেমপ্লেটের ভেতরে ইনলাইন ব্লক ছিল; docs/CSP.md ধাপ ৩ অনুযায়ী বাইরে
// আনা হয়েছে যাতে CSP-র script-src থেকে unsafe-inline সরানো যায়।
// এই ব্লকে কোনো সার্ভার-সাইড মান ছিল না, তাই ফাইলটা স্ট্যাটিক।

    function esc(str) {
      return String(str == null ? '' : str)
        .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;').replace(/'/g, '&#39;');
    }

    // লেখা ইউজারের ভাষায় — লেআউটের #admin-js-i18n (AdminUI.t)
    function T(k, v) { return window.AdminUI ? window.AdminUI.t(k, v) : k; }
    async function loadContestHistory() {
      const box = document.getElementById('contestHistory');
      box.innerHTML = '<p class="u-text-2 u-small">' + esc(T('ajs_loading')) + '</p>';
      try {
        const res = await fetch('/admin/leaderboard/contest/history?months=3');
        const data = await res.json();
        if (!data.success || !data.past || !data.past.length) {
          box.innerHTML = '<p class="u-text-2 u-small">' + esc(T('ajs_lb_no_history')) + '</p>';
          return;
        }
        box.innerHTML = data.past.map(function (m) {
          const rows = m.leaders.map(function (l) {
            return '<tr><td class="lb-rank">#' + esc(l.rank) + '</td><td>@' + esc(l.username) + '</td><td>' + esc(l.referrals) + '</td><td>' + esc(l.prize || '—') + '</td></tr>';
          }).join('');
          return '<div class="u-mt-4"><div class="u-strong u-text-2 u-mb-2">' + esc(m.monthName) + '</div>' +
            '<table class="ui-table ui-table--cards"><thead><tr><th>' + esc(T('ajs_lb_rank')) + '</th><th>' + esc(T('ajs_lb_user')) + '</th><th>' + esc(T('ajs_lb_referrals')) + '</th><th>' + esc(T('ajs_lb_prize')) + '</th></tr></thead><tbody>' + rows + '</tbody></table></div>';
        }).join('');
      } catch (e) {
        box.innerHTML = '<p class="u-danger u-small">' + esc(T('ajs_load_failed')) + ': ' + esc(e.message) + '</p>';
      }
    }
  
// আগে ইনলাইন onclick ছিল (docs/CSP.md ধাপ ২)।
document.addEventListener('DOMContentLoaded', function () {
  document.querySelectorAll('[data-load-history]').forEach(function (el) {
    el.addEventListener('click', loadContestHistory);
  });
});
