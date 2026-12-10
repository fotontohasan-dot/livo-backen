// views/admin/queues.ejs-এর ক্লায়েন্ট কোড।
// আগে টেমপ্লেটের ভেতরে ইনলাইন ব্লক ছিল; docs/CSP.md ধাপ ৩ অনুযায়ী বাইরে
// আনা হয়েছে যাতে CSP-র script-src থেকে unsafe-inline সরানো যায়।
// এই ব্লকে কোনো সার্ভার-সাইড মান ছিল না, তাই ফাইলটা স্ট্যাটিক।

// প্রতি ৫ সেকেন্ডে লাইভ স্ট্যাটাস রিফ্রেশ
    async function refreshQueueStats() {
      try {
        const res = await fetch('/admin/queues/api/stats');
        const j = await res.json();
        if (!j.success) return;
        const health = j.health;

        const banner = document.getElementById('redisBanner');
        const bannerText = document.getElementById('redisBannerText');
        banner.className = 'redis-banner ' + (health.redisConnected ? 'up' : 'down');
        bannerText.textContent = health.redisConnected
          ? T('ajs_q_redis_up')
          : T('ajs_q_redis_down');

        const cards = document.querySelectorAll('.queue-card');
        health.queues.forEach((q, i) => {
          const card = cards[i];
          if (!card) return;
          const nums = card.querySelectorAll('.queue-stat-num');
          nums[0].textContent = q.counts.waiting || 0;
          nums[1].textContent = q.counts.active || 0;
          nums[2].textContent = q.counts.delayed || 0;
          nums[3].textContent = q.counts.completed || 0;
          nums[4].textContent = q.counts.failed || 0;
        });
      } catch (e) { /* silent */ }
    }
    setInterval(function () { if (!document.hidden) refreshQueueStats(); }, 15000); // ট্যাব লুকানো থাকলে থামে; প্রতিটা পোল Redis কমান্ড খায়

    // লেখা ইউজারের ভাষায় — লেআউটের #admin-js-i18n (AdminUI.t)
    function T(k, v) { return window.AdminUI ? window.AdminUI.t(k, v) : k; }
    function toast(m, ty) { if (window.AdminUI) window.AdminUI.toast(m, ty || 'success'); }
    async function retryDlq(id) {
      const res = await fetch('/admin/queues/dead-letter/' + id + '/retry', { method: 'POST' });
      const j = await res.json();
      if (j.success) {
        toast(T('ajs_q_requeued'));
        const row = document.getElementById('dlq-row-' + id);
        if (row) row.remove();
      } else {
        toast(T('ajs_failed') + ': ' + (j.error || T('ajs_unknown_problem')), 'error');
      }
    }

    async function deleteDlq(id) {
      // আধুনিক কনফার্ম মডাল (ui-hooks.js); স্টাইলশিট না থাকলে Bet420UI.confirm
      // নিজেই নেটিভ confirm()-এ ফলব্যাক করে, তাই আচরণ কখনোই হারায় না।
      var dlqOk = window.AdminUI
        ? await window.AdminUI.confirm({ title: T('ajs_q_delete_title'), message: T('ajs_q_delete_msg'), danger: true, confirmLabel: T('ajs_delete'),
            details: [{ label: 'ID', value: String(id) }] })
        : false;
      if (!dlqOk) return;
      const res = await fetch('/admin/queues/dead-letter/' + id + '/delete', { method: 'POST' });
      const j = await res.json();
      if (j.success) {
        toast(T('ajs_deleted'));
        const row = document.getElementById('dlq-row-' + id);
        if (row) row.remove();
      } else {
        toast(T('ajs_failed') + ': ' + (j.error || T('ajs_unknown_problem')), 'error');
      }
    }
  
document.addEventListener('DOMContentLoaded', function () {
  document.querySelectorAll('[data-dlq-retry]').forEach(function (btn) {
    btn.addEventListener('click', function () { retryDlq(Number(btn.getAttribute('data-dlq-retry'))); });
  });
  document.querySelectorAll('[data-dlq-delete]').forEach(function (btn) {
    btn.addEventListener('click', function () { deleteDlq(Number(btn.getAttribute('data-dlq-delete'))); });
  });
});
