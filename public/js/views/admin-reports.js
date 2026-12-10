// views/admin/reports.ejs-এর ক্লায়েন্ট কোড।
// docs/CSP.md ধাপ ৩: এই পেজের body একটা JS template literal, তাই সার্ভার
// মান ${...} দিয়ে আসত। এখন সেগুলো JSON ডেটা ব্লক থেকে পড়া হয়।

(function(){
  var cfg = {};
  var el = document.getElementById('admin-reportsConfig');
  if (el) { try { cfg = JSON.parse(el.textContent) || {}; } catch (e) { cfg = {}; } }

  // Chart.js CDN থেকে আসে — লোড না হলে চার্ট বাদ, বাকি পেজ চলবে (uncaught ReferenceError নয়)।
  if (typeof Chart === 'undefined') return;
  // রং ডিজাইন টোকেন থেকে (লাইট/ডার্ক দুই থিমেই ঠিক থাকে)
  function cssVar(n) { return getComputedStyle(document.documentElement).getPropertyValue(n).trim(); }
  Chart.defaults.color = cssVar('--text-2');
  Chart.defaults.borderColor = cssVar('--border');
  const ctx1 = document.getElementById('ggrChart');
  new Chart(ctx1, {
      type: 'line',
      data: {
          labels: cfg.ggrLabels,
          datasets: [{
              label: 'GGR (৳)',
              data: cfg.ggrData,
              borderColor: cssVar('--brand'),
              tension: 0.4,
              fill: true,
              backgroundColor: cssVar('--brand-soft')
          }]
      },
      options: { plugins: { legend: { display: false } }, scales: { y: { beginAtZero: true } } }
  });

  const ctx2 = document.getElementById('userChart');
  new Chart(ctx2, {
      type: 'bar',
      data: {
          labels: cfg.userLabels,
          datasets: [{
              label: 'New Users',
              data: cfg.userData,
              backgroundColor: cssVar('--success')
          }]
      },
      options: { plugins: { legend: { display: false } } }
  });
})();
