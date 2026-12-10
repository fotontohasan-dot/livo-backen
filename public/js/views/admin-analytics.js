// views/admin/analytics.ejs-এর ক্লায়েন্ট কোড।
// docs/CSP.md ধাপ ৩: সার্ভার-সাইড মানগুলো এখন JSON ডেটা ব্লক থেকে আসে,
// স্ক্রিপ্টের ভেতরে ইনজেক্ট হয় না।

(function(){
  var cfg = {};
  var el = document.getElementById('admin-analyticsConfig');
  if (el) { try { cfg = JSON.parse(el.textContent) || {}; } catch (e) { cfg = {}; } }

  // Chart.js CDN থেকে আসে — লোড না হলে চার্ট বাদ, বাকি পেজ চলবে (uncaught ReferenceError নয়)।
  if (typeof Chart === 'undefined') return;
  // রং ডিজাইন টোকেন থেকে (লাইট/ডার্ক দুই থিমেই ঠিক থাকে)
  function cssVar(n) { return getComputedStyle(document.documentElement).getPropertyValue(n).trim(); }
  const revenueLabels = cfg.revenueLabels || [];
          const revenueDeposit = cfg.revenueDeposit || [];
          const revenueWithdraw = cfg.revenueWithdraw || [];
          new Chart(document.getElementById('revenueChart'), {
            type: 'line',
            data: { labels: revenueLabels, datasets: [
              { label: 'Deposit', data: revenueDeposit, borderColor: cssVar('--success'), tension: 0.3 },
              { label: 'Withdraw', data: revenueWithdraw, borderColor: cssVar('--danger'), tension: 0.3 }
            ]},
            options: { plugins: { legend: { labels: { color: cssVar('--text-1') } } }, scales: { x: { ticks: { color: cssVar('--text-2') } }, y: { ticks: { color: cssVar('--text-2') } } } }
          });

          const growthLabels = cfg.growthLabels || [];
          const growthVals = cfg.growthVals || [];
          new Chart(document.getElementById('growthChart'), {
            type: 'bar',
            data: { labels: growthLabels, datasets: [{ label: 'New Users', data: growthVals, backgroundColor: cssVar('--gold') }] },
            options: { plugins: { legend: { labels: { color: cssVar('--text-1') } } }, scales: { x: { ticks: { color: cssVar('--text-2') } }, y: { ticks: { color: cssVar('--text-2') } } } }
          });

          let autoRefreshTimer = null;
          function startAutoRefresh() {
            autoRefreshTimer = setInterval(() => { window.location.reload(); }, 30000);
          }
          document.getElementById('autoRefreshToggle').addEventListener('change', function () {
            if (this.checked) startAutoRefresh(); else clearInterval(autoRefreshTimer);
          });
          startAutoRefresh();
          document.getElementById('lastUpdated').textContent = 'Last updated: ' + new Date().toLocaleTimeString('bn-BD');
})();
