// views/admin/partials/admin-layout.ejs-এর ক্লায়েন্ট কোড — অ্যাডমিন শেল।
// CSP: কোনো ইনলাইন স্ক্রিপ্ট/হ্যান্ডলার নেই; সার্ভারের মান আসে
// <script type="application/json"> ব্লক থেকে (aui-i18n, admin-palette-data)।
//
//   • মোবাইল ড্রয়ার (openMobileSidebar/closeMobileSidebar — বটম-বারের "মেনু" ডাকে)
//   • ডেস্কটপে সাইডবার 260 ↔ 72px (localStorage-এ মনে থাকে)
//   • মেনু গ্রুপ ভাঁজ করা (খোলা পেজের গ্রুপ সবসময় খোলা)
//   • লাইভ ব্যাজ — /admin/api/notification-counts, socket অথবা ৩০ সেকেন্ড পরপর
//   • নোটিফিকেশনের ঘণ্টা — শেষ ২০টা ঘটনা
//   • সিস্টেম স্ট্যাটাসের বিন্দু — সবুজ/হলুদ/লাল
//   • কমান্ড প্যালেট — Ctrl+K / ⌘K, বাংলা-ইংরেজি দুই নামে, ইউজার ও TrxID খোঁজা

function openMobileSidebar() {
  var sb = document.getElementById('adminSidebar');
  var bd = document.getElementById('adminSidebarBackdrop');
  if (sb) sb.classList.add('is-open');
  if (bd) bd.classList.add('is-open');
  document.documentElement.classList.add('is-drawer-open');
  document.querySelectorAll('[aria-controls="adminSidebar"]').forEach(function (b) { b.setAttribute('aria-expanded', 'true'); });
  var first = sb && sb.querySelector('.adm-nav__link.is-active, .adm-search');
  if (first) setTimeout(function () { first.focus(); }, 60);
}
function closeMobileSidebar() {
  var sb = document.getElementById('adminSidebar');
  var bd = document.getElementById('adminSidebarBackdrop');
  if (sb) sb.classList.remove('is-open');
  if (bd) bd.classList.remove('is-open');
  document.documentElement.classList.remove('is-drawer-open');
  document.querySelectorAll('[aria-controls="adminSidebar"]').forEach(function (b) { b.setAttribute('aria-expanded', 'false'); });
}
function toggleMobileSidebar() {
  var sb = document.getElementById('adminSidebar');
  if (!sb) return;
  if (sb.classList.contains('is-open')) closeMobileSidebar(); else openMobileSidebar();
}
// পুরোনো পেজগুলোর কোড এই নামে ডাকে
function showAdminToast(msg, type) {
  if (window.AdminUI) window.AdminUI.toast(msg, type || 'info');
}

(function () {
  'use strict';
  var doc = document;
  var I18N = (window.AdminUI && window.AdminUI.i18n) || {};
  function tr(k, fb) { return I18N[k] || fb || k; }
  var mobileMq = window.matchMedia ? window.matchMedia('(max-width: 699.98px)') : { matches: false };

  // ------------------------------ ড্রয়ার / সাইডবার ------------------------------
  doc.addEventListener('click', function (e) {
    var el = e.target.closest && e.target.closest('[data-admin-nav]');
    if (!el) return;
    var act = el.getAttribute('data-admin-nav');
    if (act === 'toggle-sidebar') { e.preventDefault(); toggleMobileSidebar(); }
    else if (act === 'close-sidebar') { e.preventDefault(); closeMobileSidebar(); }
    else if (act === 'collapse') {
      var mini = doc.documentElement.classList.toggle('adm-sidebar-mini');
      el.setAttribute('aria-pressed', mini ? 'true' : 'false');
      try { localStorage.setItem('bet420AdminSidebarMini', mini ? '1' : '0'); } catch (err) { /* private mode */ }
    }
  });
  var collapseBtn = doc.querySelector('[data-admin-nav="collapse"]');
  if (collapseBtn) collapseBtn.setAttribute('aria-pressed', doc.documentElement.classList.contains('adm-sidebar-mini') ? 'true' : 'false');
  doc.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && doc.documentElement.classList.contains('is-drawer-open')) closeMobileSidebar();
  });
  // ড্রয়ারের লিংক চাপলে ড্রয়ার বন্ধ (মোবাইলে পেজ বদলের আগে)
  doc.addEventListener('click', function (e) {
    var a = e.target.closest && e.target.closest('#adminSidebar a[href]');
    if (a && mobileMq.matches) closeMobileSidebar();
  });

  // ------------------------------ গ্রুপ ভাঁজ ------------------------------
  var GROUP_KEY = 'bet420AdminNavOpen';
  var groupState = {};
  try { groupState = JSON.parse(localStorage.getItem(GROUP_KEY) || '{}') || {}; } catch (e) { groupState = {}; }
  doc.querySelectorAll('[data-nav-group]').forEach(function (g) {
    var id = g.getAttribute('data-nav-group');
    var btn = g.querySelector('.adm-nav__group-btn');
    var body = g.querySelector('.adm-nav__items');
    if (!btn || !body) return;
    var current = btn.hasAttribute('data-nav-current');
    if (!current && groupState[id] === true) { body.hidden = false; btn.setAttribute('aria-expanded', 'true'); }
    btn.addEventListener('click', function () {
      var open = body.hidden;
      body.hidden = !open;
      btn.setAttribute('aria-expanded', open ? 'true' : 'false');
      groupState[id] = open;
      try { localStorage.setItem(GROUP_KEY, JSON.stringify(groupState)); } catch (e) { /* noop */ }
    });
  });

  // ------------------------------ লাইভ ব্যাজ ------------------------------
  var lastCounts = null;
  function paintBadges(c) {
    doc.querySelectorAll('[data-live-badge]').forEach(function (el) {
      // গ্রুপের শিরোনামে একটাই ব্যাজ — ভেতরের আইটেমগুলোর যোগফল ("chats+support")
      var key = el.getAttribute('data-live-badge');
      var n = key.split('+').reduce(function (sum, k) { return sum + (Number(c[k]) || 0); }, 0);
      c[key] = n;
      el.textContent = n > 99 ? '99+' : String(n);
      el.classList.toggle('is-shown', n > 0);
      // নতুন পেমেন্ট অনুরোধ এলে মেনুর ব্যাজে একবার হালকা পালস
      if (lastCounts && n > (Number(lastCounts[key]) || 0) && window.AdminUI) window.AdminUI.pulse(el);
    });
    lastCounts = c;
    doc.dispatchEvent(new CustomEvent('admin:counts', { detail: c }));
  }
  function loadCounts() {
    return fetch('/admin/api/notification-counts', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (d) { if (d && d.success !== false) paintBadges(d); })
      .catch(function () { /* ব্যাজ না এলেও নেভিগেশন কাজ করে */ });
  }
  loadCounts();
  setInterval(function () { if (!doc.hidden) loadCounts(); }, 30000);
  doc.addEventListener('admin:alert', function () { loadCounts(); loadFeed(true); });

  // ------------------------------ নোটিফিকেশনের ঘণ্টা ------------------------------
  var SEEN_KEY = 'bet420AdminFeedSeen';
  var feedList = doc.getElementById('adminFeedList');
  var bellBadge = doc.getElementById('adminBellBadge');
  var bell = doc.getElementById('adminBell');
  function money(n, dir) { return window.AdminUI ? window.AdminUI.money(n, dir) : n; }
  function rel(at) { return window.AdminUI && at ? window.AdminUI.relTime(new Date(at)) : ''; }
  function eventView(ev) {
    if (ev.kind === 'deposit') return { icon: 'fa-arrow-down', cls: 'deposit', title: tr('feed_deposit').replace('{user}', ev.user || '—'), meta: money(ev.amount, 'in') };
    if (ev.kind === 'withdraw') return { icon: 'fa-arrow-up', cls: 'withdraw', title: tr('feed_withdraw').replace('{user}', ev.user || '—'), meta: money(ev.amount, 'out') };
    if (ev.kind === 'provider-sync') return { icon: 'fa-plug-circle-exclamation', cls: 'provider', title: tr('feed_provider_sync').replace('{name}', ev.name || ''), meta: ev.detail || '' };
    return { icon: 'fa-plug-circle-xmark', cls: 'provider', title: tr('feed_provider').replace('{name}', ev.name || ''), meta: ev.detail || '' };
  }
  function renderFeed(events) {
    if (!feedList) return;
    feedList.textContent = '';
    if (!events.length) {
      var p = doc.createElement('p'); p.className = 'adm-feed__empty'; p.textContent = tr('feed_empty');
      feedList.appendChild(p); return;
    }
    events.forEach(function (ev) {
      var v = eventView(ev);
      var a = doc.createElement('a'); a.className = 'adm-feed__item'; a.href = ev.href || '#';
      var ic = doc.createElement('span'); ic.className = 'adm-feed__icon adm-feed__icon--' + v.cls; ic.setAttribute('aria-hidden', 'true');
      var i = doc.createElement('i'); i.className = 'fas ' + v.icon; ic.appendChild(i);
      var body = doc.createElement('span'); body.className = 'adm-feed__body';
      var t1 = doc.createElement('span'); t1.className = 'adm-feed__title'; t1.textContent = v.title;
      var t2 = doc.createElement('span'); t2.className = 'adm-feed__meta';
      t2.textContent = [v.meta, rel(ev.at)].filter(Boolean).join(' · ');
      body.appendChild(t1); body.appendChild(doc.createElement('br')); body.appendChild(t2);
      a.appendChild(ic); a.appendChild(body);
      feedList.appendChild(a);
    });
  }
  // প্রথমবার খুললে পুরোনো সব ঘটনা "নতুন" দেখানো হয় না — এখন থেকে গোনা শুরু
  function seenAt() {
    try {
      var v = Number(localStorage.getItem(SEEN_KEY));
      if (!v) { v = Date.now(); localStorage.setItem(SEEN_KEY, String(v)); }
      return v;
    } catch (e) { return Date.now(); }
  }
  var feedEvents = [];
  function paintBell() {
    if (!bellBadge) return;
    var since = seenAt();
    var n = feedEvents.filter(function (e) { return new Date(e.at).getTime() > since; }).length;
    bellBadge.textContent = n > 19 ? '20' : String(n);
    bellBadge.classList.toggle('is-shown', n > 0);
  }
  function loadFeed() {
    return fetch('/admin/api/notification-feed', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (d) {
        if (!d || d.success === false) { if (feedList && !feedEvents.length) { feedList.textContent = ''; var p = doc.createElement('p'); p.className = 'adm-feed__empty'; p.textContent = tr('feed_failed'); feedList.appendChild(p); } return; }
        feedEvents = d.events || [];
        renderFeed(feedEvents);
        paintBell();
      })
      .catch(function () { /* noop */ });
  }
  if (bell) {
    loadFeed();
    setInterval(function () { if (!doc.hidden) loadFeed(); }, 60000);
    bell.addEventListener('click', function () {
      try { localStorage.setItem(SEEN_KEY, String(Date.now())); } catch (e) { /* noop */ }
      setTimeout(paintBell, 0);
    });
  }

  // ------------------------------ সিস্টেম স্ট্যাটাস ------------------------------
  var dot = doc.getElementById('adminStatusDot');
  var statusEl = doc.getElementById('adminStatus');
  function loadStatus() {
    if (!dot) return;
    fetch('/admin/api/system-status', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (d) {
        var level = (d && d.level) || 'unknown';
        dot.classList.remove('is-ok', 'is-warn', 'is-down');
        if (level !== 'unknown') dot.classList.add('is-' + level);
        var summary = tr('status_' + level);
        var parts = ((d && d.components) || []).map(function (c) {
          return tr('comp_' + c.key, c.key) + ': ' + tr('status_' + c.level);
        });
        if (statusEl) {
          statusEl.setAttribute('aria-label', tr('system_status') + ': ' + summary);
          statusEl.setAttribute('title', tr('system_status') + ' — ' + summary + (parts.length ? '\n' + parts.join('\n') : ''));
        }
      })
      .catch(function () { /* noop */ });
  }
  loadStatus();
  setInterval(function () { if (!doc.hidden) loadStatus(); }, 60000);

  // ------------------------------ কমান্ড প্যালেট ------------------------------
  var palette = doc.getElementById('adminPalette');
  var input = doc.getElementById('adminPaletteInput');
  var list = doc.getElementById('adminPaletteList');
  var data = { items: [], actions: [] };
  try { data = JSON.parse((doc.getElementById('admin-palette-data') || {}).textContent || '{}') || data; } catch (e) { /* খালি */ }
  var results = [];
  var sel = 0;
  var lastFocus = null;
  var remoteTimer = null;
  var remoteSeq = 0;
  var remote = { users: [], tx: [], loading: false };

  function norm(s) { return String(s || '').toLowerCase().normalize('NFC').trim(); }
  function score(words, q) {
    if (!q) return 1;
    var parts = q.split(/\s+/).filter(Boolean);
    var total = 0;
    for (var i = 0; i < parts.length; i++) {
      var idx = words.indexOf(parts[i]);
      if (idx === -1) return 0;
      total += idx === 0 ? 3 : (words.charAt(idx - 1) === ' ' ? 2 : 1);
    }
    return total;
  }
  function localResults(q) {
    var out = [];
    var pages = data.items.map(function (it) { return { it: it, s: score(it.words, q) }; })
      .filter(function (x) { return x.s > 0; })
      .sort(function (a, b) { return b.s - a.s || (a.it.kind === 'page' ? -1 : 1); })
      .slice(0, q ? 12 : 40)
      .map(function (x) { return { section: 'pages', icon: x.it.icon, label: x.it.label, sub: x.it.group, href: x.it.href }; });
    var acts = data.actions.map(function (a) { return { a: a, s: score(a.words, q) }; })
      .filter(function (x) { return x.s > 0; })
      .map(function (x) { return { section: 'actions', icon: x.a.icon, label: x.a.label, action: x.a }; });
    // কিছু না লিখলে আগে দ্রুত কাজ, তারপর পেজ
    if (!q) return acts.concat(pages);
    return pages.concat(acts);
  }
  function remoteResults() {
    var out = [];
    remote.users.forEach(function (u) {
      out.push({ section: 'users', icon: 'fa-user', label: u.username, sub: [tr('pl_user_meta').replace('{id}', u.id), u.phone || '', u.is_banned ? tr('pl_banned') : ''].filter(Boolean).join(' · '), href: '/admin/users/' + u.id });
    });
    remote.tx.forEach(function (x) {
      out.push({ section: 'transactions', icon: x.type === 'withdraw' ? 'fa-arrow-up' : 'fa-arrow-down', label: x.trx, sub: [x.user || '', window.AdminUI ? window.AdminUI.money(x.amount, x.type === 'withdraw' ? 'out' : 'in') : x.amount, tr('st_' + x.status, x.status)].filter(Boolean).join(' · '), href: x.status === 'pending' ? '/payment/admin/payments?tab=' + (x.type === 'withdraw' ? 'withdraw' : 'deposit') : (x.userId ? '/admin/users/' + x.userId + '?tab=transactions' : '/admin/transactions') });
    });
    return out;
  }
  var SECTION_LABEL = { pages: 'pl_pages', actions: 'pl_actions', users: 'pl_users', transactions: 'pl_transactions' };
  function render() {
    var q = norm(input.value);
    results = localResults(q).concat(remoteResults());
    if (sel >= results.length) sel = Math.max(0, results.length - 1);
    list.textContent = '';
    if (!results.length) {
      var empty = doc.createElement('li'); empty.className = 'adm-palette__empty'; empty.setAttribute('role', 'presentation');
      empty.textContent = remote.loading ? tr('pl_searching') : tr('pl_no_results');
      list.appendChild(empty);
      input.removeAttribute('aria-activedescendant');
      return;
    }
    var lastSection = null;
    results.forEach(function (r, i) {
      if (r.section !== lastSection) {
        lastSection = r.section;
        var h = doc.createElement('li'); h.className = 'adm-palette__section'; h.setAttribute('role', 'presentation');
        h.textContent = tr(SECTION_LABEL[r.section]);
        list.appendChild(h);
      }
      var li = doc.createElement('li');
      li.className = 'adm-palette__opt'; li.id = 'apl-opt-' + i; li.setAttribute('role', 'option');
      li.setAttribute('aria-selected', i === sel ? 'true' : 'false');
      li.setAttribute('data-index', String(i));
      var ic = doc.createElement('i'); ic.className = 'fas ' + (r.icon || 'fa-file'); ic.setAttribute('aria-hidden', 'true');
      var main = doc.createElement('span'); main.className = 'adm-palette__main';
      var l = doc.createElement('span'); l.className = 'adm-palette__label'; l.textContent = r.label;
      main.appendChild(l);
      if (r.sub) { var s = doc.createElement('span'); s.className = 'adm-palette__sub'; s.textContent = r.sub; main.appendChild(s); }
      li.appendChild(ic); li.appendChild(main);
      if (i === sel) { var hint = doc.createElement('span'); hint.className = 'adm-palette__hint'; hint.textContent = '↵'; hint.setAttribute('aria-hidden', 'true'); li.appendChild(hint); }
      list.appendChild(li);
    });
    input.setAttribute('aria-activedescendant', 'apl-opt-' + sel);
    var cur = doc.getElementById('apl-opt-' + sel);
    if (cur && cur.scrollIntoView) cur.scrollIntoView({ block: 'nearest' });
  }
  function searchRemote(q) {
    clearTimeout(remoteTimer);
    remote.users = []; remote.tx = [];
    if (q.length < 2) { remote.loading = false; return; }
    remote.loading = true;
    var seq = ++remoteSeq;
    remoteTimer = setTimeout(function () {
      var jobs = [];
      if (data.canSearchUsers) {
        jobs.push(fetch('/admin/users?format=json&search=' + encodeURIComponent(q), { credentials: 'same-origin', headers: { Accept: 'application/json' } })
          .then(function (r) { return r.ok ? r.json() : null; })
          .then(function (d) { if (seq === remoteSeq && d && d.users) remote.users = d.users.slice(0, 5); })
          .catch(function () {}));
      }
      if (data.canSearchTx && q.length >= 3) {
        jobs.push(fetch('/admin/api/palette/transactions?q=' + encodeURIComponent(q), { credentials: 'same-origin', headers: { Accept: 'application/json' } })
          .then(function (r) { return r.ok ? r.json() : null; })
          .then(function (d) { if (seq === remoteSeq && d && d.results) remote.tx = d.results.slice(0, 5); })
          .catch(function () {}));
      }
      Promise.all(jobs).then(function () { if (seq === remoteSeq) { remote.loading = false; render(); } });
    }, 220);
  }
  function postAction(a) {
    var go = function () {
      var form = doc.createElement('form');
      form.method = 'POST'; form.action = a.href; form.hidden = true;
      var tok = doc.querySelector('meta[name="csrf-token"]');
      var inp = doc.createElement('input'); inp.type = 'hidden'; inp.name = '_csrf'; inp.value = tok ? tok.getAttribute('content') : '';
      form.appendChild(inp);
      doc.body.appendChild(form);
      form.submit();
    };
    if (a.confirm && window.AdminUI) {
      window.AdminUI.confirm({ title: a.label, message: a.confirm, danger: !!a.danger, confirmLabel: a.label }).then(function (ok) { if (ok) go(); });
    } else go();
  }
  function choose(i) {
    var r = results[i];
    if (!r) return;
    closePalette(false);
    if (r.action) {
      if (r.action.type === 'post') postAction(r.action); else window.location.href = r.action.href;
    } else if (r.href) {
      window.location.href = r.href;
    }
  }
  function openPalette() {
    if (!palette) return;
    lastFocus = doc.activeElement;
    if (mobileMq.matches) closeMobileSidebar();
    palette.hidden = false;
    requestAnimationFrame(function () { palette.classList.add('is-open'); });
    doc.documentElement.classList.add('is-modal-open');
    input.value = ''; sel = 0; remote.users = []; remote.tx = []; remote.loading = false;
    render();
    setTimeout(function () { input.focus(); }, 20);
  }
  function closePalette(restore) {
    if (!palette || palette.hidden) return;
    palette.classList.remove('is-open');
    doc.documentElement.classList.remove('is-modal-open');
    setTimeout(function () { palette.hidden = true; }, 200);
    if (restore !== false && lastFocus && lastFocus.focus) lastFocus.focus();
  }
  if (palette && input && list) {
    doc.addEventListener('keydown', function (e) {
      if ((e.ctrlKey || e.metaKey) && !e.altKey && (e.key === 'k' || e.key === 'K')) {
        e.preventDefault();
        if (palette.hidden) openPalette(); else closePalette();
      }
    });
    doc.addEventListener('click', function (e) {
      if (e.target.closest && e.target.closest('[data-palette-open]')) { e.preventDefault(); openPalette(); }
    });
    palette.addEventListener('click', function (e) {
      if (e.target === palette) { closePalette(); return; }
      var opt = e.target.closest && e.target.closest('.adm-palette__opt');
      if (opt) choose(parseInt(opt.getAttribute('data-index'), 10));
    });
    input.addEventListener('input', function () {
      sel = 0;
      searchRemote(input.value.trim());
      render();
    });
    input.addEventListener('keydown', function (e) {
      if (e.key === 'ArrowDown') { e.preventDefault(); if (results.length) { sel = (sel + 1) % results.length; render(); } }
      else if (e.key === 'ArrowUp') { e.preventDefault(); if (results.length) { sel = (sel - 1 + results.length) % results.length; render(); } }
      else if (e.key === 'Enter') { e.preventDefault(); choose(sel); }
      else if (e.key === 'Escape') { e.preventDefault(); closePalette(); }
      else if (e.key === 'Tab') { e.preventDefault(); }
    });
  }
})();
