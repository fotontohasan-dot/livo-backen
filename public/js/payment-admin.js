// views/payment/admin.ejs — পেমেন্ট অনুমোদনের আচরণ।
//
//   • অনুমোদন: মডালে ইউজার, পরিমাণ, মেথড, TrxID দেখিয়ে নিশ্চিত করা (alert/confirm নয়)
//   • বাতিল: কারণ লেখার ছোট ঘর (AdminUI.ask) — কারণ ফর্মের `reason` ঘরে যায়
//   • একসাথে কয়েকটা: বেছে নিলে নিচে বার; নিশ্চিতকরণে সংখ্যা আর মোট পরিমাণ
//   • স্ট্যাটাস চিপ (অপেক্ষায়/অনুমোদিত/বাতিল/সব) আর ইউজার/TrxID খোঁজা
//   • নতুন অনুরোধ: পেজ রিফ্রেশ ছাড়াই উপরে যোগ হয়, হালকা ঝলকসহ
//     (socket অ্যালার্ট এলে বা ২০ সেকেন্ড পরপর ?format=json থেকে)
//
// সার্ভারের মান আসে <script type="application/json" id="apay-config"> থেকে; CSP-তে
// কোনো ইনলাইন কোড নেই। নতুন কার্ড DOM API দিয়ে বানানো হয় — ইউজারের নাম/TrxID
// কখনো innerHTML-এ যায় না।

(function start() {
  'use strict';
  var doc = document;
  // admin-ui.js এই ফাইলের পরে লোড হয় (views/admin/partials/admin-layout.ejs), তাই পাতা পুরো পড়া হলে তবেই শুরু
  if (doc.readyState === 'loading') { doc.addEventListener('DOMContentLoaded', start); return; }
  var cfg = {};
  try { cfg = JSON.parse((doc.getElementById('apay-config') || {}).textContent || '{}'); } catch (e) { cfg = {}; }
  var L = cfg.i18n || {};
  var list = doc.getElementById('apay-list');
  if (!list) return;
  var UI = window.AdminUI;
  var filter = 'pending';
  var query = '';

  function money(n) { return UI ? UI.money(n, cfg.dir) : String(n); }
  function cards() { return Array.prototype.slice.call(list.querySelectorAll('.apay-card')); }

  // ------------------------------ ফিল্টার ও খোঁজা ------------------------------
  function apply() {
    var shown = 0;
    cards().forEach(function (c) {
      var okS = !filter || c.getAttribute('data-status') === filter;
      var okQ = !query || (c.getAttribute('data-search') || '').indexOf(query) !== -1;
      c.hidden = !(okS && okQ);
      if (!c.hidden) shown++;
    });
    var empty = doc.getElementById('apay-empty');
    if (empty) empty.hidden = shown > 0;
    var pc = doc.getElementById('apay-count-pending');
    if (pc) pc.textContent = String(cards().filter(function (c) { return c.getAttribute('data-status') === 'pending'; }).length);
  }
  doc.querySelectorAll('[data-apay-filter]').forEach(function (chip) {
    chip.addEventListener('click', function () {
      filter = chip.getAttribute('data-apay-filter');
      doc.querySelectorAll('[data-apay-filter]').forEach(function (o) {
        var on = o === chip;
        o.classList.toggle('is-active', on);
        o.setAttribute('aria-pressed', on ? 'true' : 'false');
      });
      apply();
    });
  });
  var q = doc.getElementById('apay-q');
  if (q) q.addEventListener('input', function () { query = (q.value || '').trim().toLowerCase(); apply(); });

  // ------------------------------ একক অনুমোদন / বাতিল ------------------------------
  function detailsOf(card) {
    var out = [
      { label: L.user, value: card.getAttribute('data-user') },
      { label: L.amount, value: money(card.getAttribute('data-amount')), amount: true }
    ];
    var trx = card.querySelector('[data-copy]');
    if (trx) out.push({ label: L.trx, value: trx.getAttribute('data-copy') });
    return out;
  }
  doc.addEventListener('submit', function (e) {
    var form = e.target;
    if (!form.matches) return;
    var approve = form.matches('[data-apay-approve]');
    var reject = form.matches('[data-apay-reject]');
    if (!approve && !reject) return;
    if (!UI) return; // মডাল না থাকলে সাধারণ ফর্ম হিসেবেই যায়
    e.preventDefault();
    if (form.__busy) return;
    var card = form.closest('.apay-card');
    var btn = form.querySelector('button[type="submit"]');
    function busy(on) {
      form.__busy = on;
      if (btn) { btn.classList.toggle('is-loading', on); btn.disabled = on; }
    }
    // fetch: ৫ মিনিটের বেশি আগে 2FA হয়ে থাকলে admin-stepup.js এখানেই কোড চেয়ে একই কাজ আবার পাঠায়
    function go(reason) {
      busy(true);
      fetch(form.getAttribute('action'), {
        method: 'POST', credentials: 'same-origin',
        headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
        body: JSON.stringify({ reason: reason || undefined })
      }).then(function (r) { return r.json(); }).then(function (d) {
        if (d && d.success) {
          UI.toast(d.message, 'success');
          setTimeout(function () { window.location.reload(); }, 900);
        } else { busy(false); UI.toast((d && d.error) || L.network, 'error'); }
      }).catch(function () { busy(false); UI.toast(L.network, 'error'); });
    }
    if (approve) {
      UI.confirm({ title: L.approve_title, message: L.approve_msg, details: detailsOf(card), tone: 'success', confirmLabel: L.approve })
        .then(function (ok) { if (ok) go(); });
    } else {
      UI.ask({ title: L.reject_title, message: L.reject_msg, details: detailsOf(card), tone: 'danger', confirmLabel: L.reject,
               input: { label: L.reason, placeholder: L.reason_ph, required: false } })
        .then(function (reason) {
          if (reason === null) return;
          go(reason);
        });
    }
  }, true);

  // ------------------------------ একসাথে কয়েকটা ------------------------------
  var bulk = doc.getElementById('apay-bulk');
  function selected() {
    return Array.prototype.slice.call(list.querySelectorAll('[data-apay-select]:checked')).map(function (cb) {
      return cb.closest('.apay-card');
    }).filter(Boolean);
  }
  function paintBulk() {
    var sel = selected();
    var total = sel.reduce(function (a, c) { return a + (Number(c.getAttribute('data-amount')) || 0); }, 0);
    if (bulk) bulk.hidden = sel.length === 0;
    var n = doc.getElementById('apay-bulk-count'); if (n) n.textContent = String(sel.length);
    var t = doc.getElementById('apay-bulk-total'); if (t) t.textContent = money(total);
    cards().forEach(function (c) {
      var cb = c.querySelector('[data-apay-select]');
      c.classList.toggle('is-selected', !!(cb && cb.checked));
    });
    return { sel: sel, total: total };
  }
  list.addEventListener('change', function (e) { if (e.target.matches('[data-apay-select]')) paintBulk(); });
  function bulkAction(action) {
    var st = paintBulk();
    if (!st.sel.length || !UI) return;
    var ids = st.sel.map(function (c) { return c.getAttribute('data-pr-id'); });
    var details = [
      { label: L.count, value: String(ids.length) },
      { label: L.total, value: money(st.total), amount: true }
    ];
    var run = function (reason) {
      fetch('/payment/admin/payments/bulk-' + action, {
        method: 'POST', credentials: 'same-origin',
        headers: { 'Content-Type': 'application/json', 'X-CSRF-Token': cfg.csrf || '' },
        body: JSON.stringify({ ids: ids, reason: reason || undefined })
      }).then(function (r) { return r.json(); }).then(function (d) {
        if (d && d.success) {
          UI.toast(L.bulk_done.replace('{ok}', d.succeeded).replace('{fail}', d.failed), d.failed ? 'warning' : 'success');
          setTimeout(function () { window.location.reload(); }, 900);
        } else UI.toast((d && d.error) || L.network, 'error');
      }).catch(function () { UI.toast(L.network, 'error'); });
    };
    if (action === 'approve') {
      UI.confirm({ title: L.bulk_approve_title, message: L.bulk_msg, details: details, tone: 'success', confirmLabel: L.approve })
        .then(function (ok) { if (ok) run(); });
    } else {
      UI.ask({ title: L.bulk_reject_title, message: L.bulk_msg, details: details, tone: 'danger', confirmLabel: L.reject,
               input: { label: L.reason, placeholder: L.reason_ph, required: false } })
        .then(function (reason) { if (reason !== null) run(reason); });
    }
  }
  doc.querySelectorAll('[data-apay-bulk]').forEach(function (b) {
    b.addEventListener('click', function () {
      var a = b.getAttribute('data-apay-bulk');
      if (a === 'clear') {
        list.querySelectorAll('[data-apay-select]').forEach(function (cb) { cb.checked = false; });
        paintBulk();
      } else bulkAction(a);
    });
  });

  // ------------------------------ নতুন অনুরোধ — লাইভ ------------------------------
  function el(tag, cls, text) { var n = doc.createElement(tag); if (cls) n.className = cls; if (text != null) n.textContent = text; return n; }
  function hidden(name, value) { var i = doc.createElement('input'); i.type = 'hidden'; i.name = name; i.value = value; return i; }
  function buildCard(r) {
    var m = String(r.method || '').toLowerCase();
    var card = el('article', 'ui-card apay-card is-pending');
    card.setAttribute('data-pr-id', String(r.id));
    card.setAttribute('data-status', 'pending');
    card.setAttribute('data-amount', String(Number(r.amount) || 0));
    card.setAttribute('data-user', r.username || '');
    card.setAttribute('data-search', ((r.username || '') + ' ' + (r.transaction_id || '') + ' ' + (r.account_number || '') + ' ' + m).toLowerCase());
    var head = el('header', 'apay-card__head');
    var lab = el('label', 'apay-card__check'); var cb = doc.createElement('input'); cb.type = 'checkbox'; cb.setAttribute('data-apay-select', String(r.id)); lab.appendChild(cb); head.appendChild(lab);
    var av = el('span', 'ui-avatar', String(r.username || '?').charAt(0).toUpperCase()); av.setAttribute('aria-hidden', 'true'); head.appendChild(av);
    var who = el('div', 'u-grow');
    var a = el('a', 'apay-card__user', r.username || '—'); a.href = '/admin/users/' + encodeURIComponent(r.user_id); who.appendChild(a);
    var meta = el('div', 'u-small u-text-2');
    var time = el('time', null, UI ? UI.relTime(new Date(r.created_at)) : ''); time.setAttribute('datetime', r.created_at); time.setAttribute('data-reltime', '');
    meta.appendChild(time); meta.appendChild(doc.createTextNode(' · #' + r.id)); who.appendChild(meta);
    head.appendChild(who);
    var badge = el('span', 'ui-badge ui-badge--warning ui-badge--sm'); var dot = el('span', 'ui-badge__dot'); dot.setAttribute('aria-hidden', 'true');
    badge.appendChild(dot); badge.appendChild(el('span', null, L.pending)); head.appendChild(badge);
    card.appendChild(head);
    var amt = el('div', 'apay-card__amount'); amt.appendChild(el('span', 'ui-money ui-money--lg ' + (cfg.dir === 'out' ? 'ui-money--out' : 'ui-money--in'), money(r.amount)));
    card.appendChild(amt);
    var dl = el('dl', 'apay-card__meta');
    function row(dt, ddNode) { var d = el('div'); d.appendChild(el('dt', null, dt)); var dd = el('dd', 'u-row'); dd.appendChild(ddNode); d.appendChild(dd); dl.appendChild(d); }
    var mm = el('span', 'u-row');
    if (cfg.logos[m]) { var img = doc.createElement('img'); img.className = 'apay-logo'; img.src = '/' + String(cfg.logos[m]).replace(/^\/+/, '').replace(/[<>"']/g, encodeURIComponent); img.alt = ''; img.width = 20; img.height = 20; mm.appendChild(img); }
    mm.appendChild(el('span', null, cfg.names[m] || r.method || '—'));
    row(L.method, mm);
    if (r.transaction_id) {
      var trx = el('button', 'ui-trx'); trx.type = 'button'; trx.setAttribute('data-copy', r.transaction_id); trx.setAttribute('aria-label', L.copy + ': ' + r.transaction_id);
      trx.appendChild(el('span', null, r.transaction_id)); var ci = el('i', 'far fa-copy'); ci.setAttribute('aria-hidden', 'true'); trx.appendChild(ci);
      row(L.trx, trx);
    }
    if (r.account_number) row(L.account, el('span', 'u-mono', r.account_number));
    if (r.sms) row(L.sms, el('b', r.sms.ok ? 'u-success' : 'u-warning', r.sms.text));
    card.appendChild(dl);
    if (r.sms && r.sms.checks.length) {
      var ul = el('ul', 'smsd-checks u-small');
      r.sms.checks.forEach(function (c) { ul.appendChild(el('li', c.ok ? 'is-ok' : 'is-no', (c.ok ? '✓ ' : '✗ ') + c.label)); });
      card.appendChild(ul);
    }
    var foot = el('footer', 'apay-card__actions');
    [['approve', 'ui-btn ui-btn--success ui-btn--lg ui-btn--block', 'fa-check', L.approve], ['reject', 'ui-btn ui-btn--soft-danger ui-btn--lg ui-btn--block', 'fa-xmark', L.reject]].forEach(function (x) {
      var f = doc.createElement('form'); f.method = 'POST'; f.action = '/payment/admin/' + x[0] + '/' + r.id;
      f.setAttribute(x[0] === 'approve' ? 'data-apay-approve' : 'data-apay-reject', '');
      f.appendChild(hidden('_csrf', cfg.csrf || ''));
      if (x[0] === 'reject') f.appendChild(hidden('reason', ''));
      var b = el('button', x[1]); b.type = 'submit'; var ic = el('i', 'fas ' + x[2]); ic.setAttribute('aria-hidden', 'true'); b.appendChild(ic); b.appendChild(el('span', null, x[3]));
      f.appendChild(b); foot.appendChild(f);
    });
    card.appendChild(foot);
    return card;
  }
  function poll() {
    fetch('/payment/admin/payments?tab=' + encodeURIComponent(cfg.tab) + '&format=json', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (d) {
        if (!d || !d.requests) return;
        var have = {};
        cards().forEach(function (c) { have[c.getAttribute('data-pr-id')] = true; });
        var added = 0;
        d.requests.slice().reverse().forEach(function (r) {
          if (have[String(r.id)]) return;
          var card = buildCard(r);
          list.insertBefore(card, list.firstChild);
          if (UI) UI.flash(card);
          added++;
        });
        if (added) { apply(); if (UI) UI.toast(L.new_one.replace('{n}', added), 'info'); }
      })
      .catch(function () { /* পরের বার আবার */ });
  }
  doc.addEventListener('admin:alert', function (e) {
    var tp = e.detail && e.detail.type;
    if (!tp || tp === cfg.tab) poll();
  });
  setInterval(function () { if (!doc.hidden) poll(); }, 20000);

  apply();
})();
