// views/admin/dashboard.ejs-এর ক্লায়েন্ট কোড।
//   • বড় চার্ট: ডিপোজিট বনাম উত্তোলন আর নিট (Chart.js, নিজেদের সার্ভার থেকে)
//   • ছোট চার্ট: নতুন ইউজার
//   • রং টোকেন থেকে (CSS ভেরিয়েবল) — থিম বদলালে আবার আঁকা হয়
//   • টুলটিপে টাকার অঙ্ক ৳ চিহ্নসহ, গ্রিডলাইন খুব হালকা
//   • সর্বশেষ লেনদেনের তালিকা লাইভ: নতুন অ্যালার্ট এলে বা ৬০ সেকেন্ড পরপর হালনাগাদ
//   • "নিজের মতো" তারিখের ঘর দেখানো/লুকানো
(function () {
  'use strict';
  var doc = document;
  var dataEl = doc.getElementById('adash-chart-data');
  var data = {};
  try { data = JSON.parse((dataEl && dataEl.textContent) || '{}'); } catch (e) { data = {}; }
  var reduce = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  var charts = [];

  function cssVar(name) { return getComputedStyle(doc.documentElement).getPropertyValue(name).trim(); }
  function alpha(color, a) {
    // টোকেনের হেক্স রং থেকে স্বচ্ছ রং (চার্টের ভরাট অংশ)
    var m = /^#([0-9a-f]{6})$/i.exec(color);
    if (!m) return color;
    var n = parseInt(m[1], 16);
    return 'rgba(' + (n >> 16 & 255) + ',' + (n >> 8 & 255) + ',' + (n & 255) + ',' + a + ')';
  }
  function money(v) { return window.AdminUI ? window.AdminUI.money(v) : '৳' + v; }
  function shortDay(iso) {
    var d = new Date(iso + 'T12:00:00Z');
    return d.toLocaleDateString(data.lang === 'en' ? 'en-GB' : 'bn-BD', { day: 'numeric', month: 'short', timeZone: 'UTC' });
  }

  function draw() {
    if (typeof window.Chart === 'undefined' || !data.days) return;
    charts.forEach(function (c) { c.destroy(); });
    charts = [];
    var C = window.Chart;
    var text2 = cssVar('--text-2'), border = cssVar('--border'), success = cssVar('--success'), danger = cssVar('--danger'), brand = cssVar('--brand'), info = cssVar('--info');
    var font = cssVar('--font-sans');
    C.defaults.font.family = font;
    C.defaults.color = text2;
    var labels = data.days.map(shortDay);
    var net = data.days.map(function (_, i) { return (data.deposit[i] || 0) - (data.withdraw[i] || 0); });
    var grid = { color: border, drawTicks: false };
    var tooltip = {
      backgroundColor: cssVar('--bg-elevated'), borderColor: cssVar('--border-strong'), borderWidth: 1,
      titleColor: cssVar('--text-1'), bodyColor: cssVar('--text-1'), padding: 10, boxPadding: 4,
      callbacks: { label: function (ctx) { return ' ' + ctx.dataset.label + ': ' + money(ctx.parsed.y); } }
    };
    var rev = doc.getElementById('adash-revenue');
    if (rev) {
      charts.push(new C(rev, {
        data: {
          labels: labels,
          datasets: [
            { type: 'bar', label: data.labels.deposit, data: data.deposit, backgroundColor: alpha(success, 0.55), borderRadius: 4, maxBarThickness: 18, order: 2 },
            { type: 'bar', label: data.labels.withdraw, data: data.withdraw, backgroundColor: alpha(danger, 0.55), borderRadius: 4, maxBarThickness: 18, order: 2 },
            { type: 'line', label: data.labels.net, data: net, borderColor: brand, backgroundColor: alpha(brand, 0.12), fill: true, tension: 0.35, pointRadius: 0, pointHoverRadius: 4, borderWidth: 2, order: 1 }
          ]
        },
        options: {
          responsive: true, maintainAspectRatio: false, animation: reduce ? false : { duration: 400 },
          interaction: { mode: 'index', intersect: false },
          plugins: { legend: { position: 'bottom', labels: { boxWidth: 10, boxHeight: 10, usePointStyle: true } }, tooltip: tooltip },
          scales: {
            x: { grid: { display: false }, ticks: { maxRotation: 0, autoSkipPadding: 16 } },
            y: { grid: grid, border: { display: false }, ticks: { callback: function (v) { return money(v); }, maxTicksLimit: 5 } }
          }
        }
      }));
    }
    var users = doc.getElementById('adash-users');
    if (users) {
      charts.push(new C(users, {
        type: 'bar',
        data: { labels: labels, datasets: [{ label: data.labels.users, data: data.users, backgroundColor: alpha(info, 0.6), borderRadius: 4, maxBarThickness: 14 }] },
        options: {
          responsive: true, maintainAspectRatio: false, animation: reduce ? false : { duration: 400 },
          plugins: { legend: { display: false }, tooltip: Object.assign({}, tooltip, { callbacks: { label: function (ctx) { return ' ' + ctx.dataset.label + ': ' + ctx.parsed.y; } } }) },
          scales: { x: { grid: { display: false }, ticks: { maxRotation: 0, autoSkipPadding: 12 } }, y: { grid: grid, border: { display: false }, ticks: { precision: 0, maxTicksLimit: 4 } } }
        }
      }));
    }
  }
  draw();
  doc.addEventListener('admin:theme', draw);

  // "নিজের মতো" তারিখ
  var customBtn = doc.querySelector('[data-adash-custom]');
  var custom = doc.getElementById('adash-custom');
  if (customBtn && custom) {
    customBtn.addEventListener('click', function () {
      var open = custom.classList.toggle('u-hidden') === false;
      customBtn.setAttribute('aria-expanded', open ? 'true' : 'false');
      customBtn.classList.toggle('is-active', open);
      if (open) { var f = custom.querySelector('input'); if (f) f.focus(); }
    });
  }

  // সর্বশেষ লেনদেন — লাইভ
  var list = doc.getElementById('adash-recent');
  var I18N = (window.AdminUI && window.AdminUI.i18n) || {};
  function render(events) {
    var pays = events.filter(function (e) { return e.kind === 'deposit' || e.kind === 'withdraw'; }).slice(0, 8);
    if (!pays.length) return;
    var seen = {};
    Array.prototype.forEach.call(list.querySelectorAll('[data-pr-id]'), function (li) { seen[li.getAttribute('data-pr-id')] = true; });
    list.textContent = '';
    pays.forEach(function (e) {
      var li = doc.createElement('li'); li.className = 'ui-list__item'; li.setAttribute('data-pr-id', String(e.id));
      var av = doc.createElement('span'); av.className = 'ui-avatar'; av.setAttribute('aria-hidden', 'true'); av.textContent = String(e.user || '?').charAt(0).toUpperCase();
      var main = doc.createElement('div'); main.className = 'ui-list__main';
      var t1 = doc.createElement('div'); t1.className = 'ui-list__title'; t1.textContent = e.user || '—';
      var t2 = doc.createElement('div'); t2.className = 'ui-list__meta';
      t2.textContent = (e.kind === 'deposit' ? (I18N.dash_deposit || '') : (I18N.dash_withdraw || '')) + ' · ' + (window.AdminUI ? window.AdminUI.relTime(new Date(e.at)) : '');
      main.appendChild(t1); main.appendChild(t2);
      var right = doc.createElement('div'); right.className = 'u-right';
      var amt = doc.createElement('div'); var m = doc.createElement('span');
      m.className = 'ui-money ' + (e.kind === 'deposit' ? 'ui-money--in' : 'ui-money--out');
      m.textContent = window.AdminUI ? window.AdminUI.money(e.amount, e.kind === 'deposit' ? 'in' : 'out') : e.amount;
      amt.appendChild(m);
      var b = doc.createElement('span');
      var tone = e.status === 'approved' ? 'success' : e.status === 'rejected' ? 'danger' : 'warning';
      b.className = 'ui-badge ui-badge--sm ui-badge--' + tone;
      var dot = doc.createElement('span'); dot.className = 'ui-badge__dot'; dot.setAttribute('aria-hidden', 'true');
      var bt = doc.createElement('span'); bt.textContent = I18N['st_' + e.status] || e.status;
      b.appendChild(dot); b.appendChild(bt);
      right.appendChild(amt); right.appendChild(b);
      li.appendChild(av); li.appendChild(main); li.appendChild(right);
      list.appendChild(li);
      if (Object.keys(seen).length && !seen[String(e.id)] && window.AdminUI) window.AdminUI.flash(li);
    });
  }
  function refresh() {
    if (!list || list.getAttribute('data-can-payments') !== '1') return;
    fetch('/admin/api/notification-feed', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (d) { if (d && d.events) render(d.events); })
      .catch(function () { /* সার্ভারে রেন্ডার করা তালিকাই থাকে */ });
  }
  doc.addEventListener('admin:alert', refresh);
  setInterval(function () { if (!doc.hidden) refresh(); }, 60000);
})();
