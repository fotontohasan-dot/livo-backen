// public/js/admin-ui.js
// ---------------------------------------------------------------------------
// অ্যাডমিন কম্পোনেন্টের ক্লায়েন্ট আচরণ — views/admin/partials/ui/*.ejs-এর সঙ্গী।
//
//   AdminUI.confirm(opts)  → Promise<boolean>   নিশ্চিতকরণ মডাল (alert/confirm নয়)
//   AdminUI.ask(opts)      → Promise<string|null> কারণ লেখার ঘরসহ মডাল (যেমন বাতিল)
//   AdminUI.toast(msg, type)                     টোস্ট (success|error|warning|info)
//   AdminUI.flash(el) / AdminUI.pulse(el)        নতুন সারির ঝলক / ব্যাজের পালস
//   AdminUI.money(n, dir)                        ৳ ফরম্যাট (+/− চিহ্নসহ)
//
// ডিক্লারেটিভ হুক (অ্যাট্রিবিউট দিয়ে, কোনো ইনলাইন হ্যান্ডলার নয় — CSP):
//   [data-ui-table]        সর্ট / সার্চ / চিপ ফিল্টার
//   [data-countup]         KPI অঙ্ক ৫০০ms-এ গুনে ওঠে
//   [data-copy]            এক চাপে কপি (TrxID)
//   [data-secret-toggle]   key/পাসওয়ার্ড দেখানো/লুকানো
//   [data-reltime]         "৩ মিনিট আগে" প্রতি মিনিটে হালনাগাদ
//   [data-ui-modal-open] / [data-ui-modal-close]
//   [data-ui-menu-toggle]  ড্রপডাউন মেনু
//   [data-ui-theme-toggle] ডার্ক/লাইট থিম (localStorage-এ মনে থাকে)
//   [data-ui-reload]       পেজ আবার লোড
//
// prefers-reduced-motion চালু থাকলে count-up/ঝলক/পালস হয় না।
// ---------------------------------------------------------------------------
(function () {
  'use strict';

  var doc = document;
  var reduceMotion = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  var MINUS = '−';

  // ------------------------------ অনুবাদ ------------------------------
  // লেআউট <script type="application/json" id="aui-i18n">-এ লেবেলগুলো দেয়;
  // না পেলে ভাষা অনুযায়ী ফলব্যাক।
  var isBn = (doc.documentElement.getAttribute('lang') || 'bn').toLowerCase().indexOf('en') !== 0;
  var FALLBACK = isBn ? {
    ok: 'নিশ্চিত করুন', cancel: 'বাতিল', close: 'বন্ধ করুন', copied: 'কপি হয়েছে',
    copy_failed: 'কপি করা যায়নি', reason: 'কারণ', reason_required: 'কারণ লিখুন',
    show: 'দেখান', hide: 'লুকান', confirm_title: 'আপনি কি নিশ্চিত?'
  } : {
    ok: 'Confirm', cancel: 'Cancel', close: 'Close', copied: 'Copied',
    copy_failed: 'Could not copy', reason: 'Reason', reason_required: 'Please enter a reason',
    show: 'Show', hide: 'Hide', confirm_title: 'Are you sure?'
  };
  var I18N = (function () {
    var el = doc.getElementById('aui-i18n');
    var out = {};
    for (var k in FALLBACK) out[k] = FALLBACK[k];
    if (el) {
      try { var d = JSON.parse(el.textContent || '{}'); for (var j in d) if (d[j]) out[j] = d[j]; } catch (e) { /* ফলব্যাকই চলে */ }
    }
    return out;
  })();

  // পেজ-স্ক্রিপ্টের লেখা (ajs_* কী) — লেআউটের #admin-js-i18n থেকে, ইউজারের ভাষায়।
  // t('ajs_x', { n: 3 }) → {n} বদলায়। কী না পেলে কী-টাই ফেরে (টেস্টে ধরা পড়ে)।
  var JS_LABELS = (function () {
    var node = doc.getElementById('admin-js-i18n');
    try { return node ? (JSON.parse(node.textContent || '{}') || {}) : {}; } catch (e) { return {}; }
  })();
  function tr(key, vars) {
    var s = Object.prototype.hasOwnProperty.call(JS_LABELS, key) ? JS_LABELS[key] : key;
    if (vars) for (var k in vars) s = s.split('{' + k + '}').join(String(vars[k]));
    return s;
  }

  function el(tag, cls, text) {
    var n = doc.createElement(tag);
    if (cls) n.className = cls;
    if (text != null) n.textContent = text;
    return n;
  }
  function icon(name) {
    var i = el('i', 'fas ' + name);
    i.setAttribute('aria-hidden', 'true');
    return i;
  }

  // ------------------------------ টাকা ------------------------------
  function fmtNumber(n, digits) {
    var v = Number(n) || 0;
    var d = digits == null ? (Math.round(v) === v ? 0 : 2) : digits;
    return v.toLocaleString('en-US', { minimumFractionDigits: d, maximumFractionDigits: d });
  }
  function money(n, dir) {
    var v = Number(n) || 0;
    var abs = fmtNumber(Math.abs(v));
    var sign = dir === 'in' ? '+' : dir === 'out' ? MINUS : dir === 'auto' ? (v > 0 ? '+' : v < 0 ? MINUS : '') : (v < 0 ? MINUS : '');
    return sign + '৳' + abs;
  }

  // ------------------------------ টোস্ট ------------------------------
  function toastRoot() {
    var root = doc.getElementById('ui-toast-root');
    if (!root) {
      root = el('div', 'ui-toast-root');
      root.id = 'ui-toast-root';
      root.setAttribute('aria-live', 'polite');
      root.setAttribute('role', 'status');
      doc.body.appendChild(root);
    }
    return root;
  }
  var TOAST_ICON = { success: 'fa-circle-check', error: 'fa-circle-xmark', warning: 'fa-triangle-exclamation', info: 'fa-circle-info' };
  function toast(message, type, opts) {
    if (!message) return;
    type = TOAST_ICON[type] ? type : 'info';
    opts = opts || {};
    var t = el('div', 'ui-toast ui-toast--' + type);
    t.appendChild(icon(TOAST_ICON[type]));
    t.appendChild(el('span', null, String(message)));
    toastRoot().appendChild(t);
    var gone = false;
    function dismiss() {
      if (gone) return; gone = true;
      t.classList.add('is-leaving');
      setTimeout(function () { if (t.parentNode) t.parentNode.removeChild(t); }, reduceMotion ? 0 : 240);
    }
    t.addEventListener('click', dismiss);
    setTimeout(dismiss, opts.duration || (type === 'error' ? 6000 : 3500));
    return dismiss;
  }

  // ------------------------------ মডাল ভিত্তি ------------------------------
  var FOCUSABLE = 'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';
  function trapFocus(container, e) {
    if (e.key !== 'Tab') return;
    var items = Array.prototype.filter.call(container.querySelectorAll(FOCUSABLE), function (n) { return n.offsetParent !== null; });
    if (!items.length) return;
    var first = items[0], last = items[items.length - 1];
    if (e.shiftKey && doc.activeElement === first) { e.preventDefault(); last.focus(); }
    else if (!e.shiftKey && doc.activeElement === last) { e.preventDefault(); first.focus(); }
  }
  function openOverlay(overlay) {
    overlay.hidden = false;
    // পরের ফ্রেমে ক্লাস — যাতে ট্রানজিশন চলে
    requestAnimationFrame(function () { overlay.classList.add('is-open'); });
    doc.documentElement.classList.add('is-modal-open');
  }
  function closeOverlay(overlay, remove) {
    overlay.classList.remove('is-open');
    doc.documentElement.classList.remove('is-modal-open');
    setTimeout(function () {
      if (remove) { if (overlay.parentNode) overlay.parentNode.removeChild(overlay); }
      else overlay.hidden = true;
    }, reduceMotion ? 0 : 230);
  }

  // ------------------------------ নিশ্চিতকরণ ------------------------------
  // opts: { title, message, details: [{label, value, amount?}], confirmLabel, cancelLabel,
  //         danger, tone ('success'|'danger'), icon, input: { label, placeholder, required } }
  var dialogOpen = false;
  function buildDialog(opts, withInput) {
    return new Promise(function (resolve) {
      if (dialogOpen) { resolve(withInput ? null : false); return; }
      dialogOpen = true;
      var prev = doc.activeElement;
      var tone = opts.tone || (opts.danger ? 'danger' : '');
      var overlay = el('div', 'ui-modal-overlay');
      var box = el('div', 'ui-modal');
      box.setAttribute('role', 'alertdialog');
      box.setAttribute('aria-modal', 'true');
      var titleId = 'ui-dlg-' + Date.now();
      box.setAttribute('aria-labelledby', titleId);

      var head = el('div', 'ui-modal__head');
      var ic = el('span', 'ui-modal__icon' + (tone ? ' ui-modal__icon--' + tone : ''));
      ic.setAttribute('aria-hidden', 'true');
      ic.appendChild(icon(opts.icon || (tone === 'danger' ? 'fa-triangle-exclamation' : tone === 'success' ? 'fa-circle-check' : 'fa-circle-question')));
      head.appendChild(ic);
      var txt = el('div', 'u-grow');
      var h = el('h2', 'ui-modal__title', opts.title || I18N.confirm_title);
      h.id = titleId;
      txt.appendChild(h);
      if (opts.message) txt.appendChild(el('p', 'ui-modal__text', opts.message));
      head.appendChild(txt);
      box.appendChild(head);

      var body = el('div', 'ui-modal__body');
      var hasBody = false;
      // পরিমাণ আর ইউজারের নাম — টাকা অনুমোদন/ব্লক/মুছে ফেলার আগে দেখা যায়
      if (opts.details && opts.details.length) {
        var dl = el('dl', 'ui-summary');
        opts.details.forEach(function (d) {
          if (d == null || d.value == null || d.value === '') return;
          dl.appendChild(el('dt', null, d.label));
          var dd = el('dd', d.amount ? 'is-amount' : null, String(d.value));
          dl.appendChild(dd);
        });
        body.appendChild(dl);
        hasBody = true;
      }
      var input = null, err = null;
      if (withInput) {
        var field = el('div', 'ui-field u-mt-4');
        var inId = titleId + '-in';
        var lab = el('label', 'ui-label', (opts.input && opts.input.label) || I18N.reason);
        lab.setAttribute('for', inId);
        input = el('textarea', 'ui-textarea');
        input.id = inId;
        input.rows = 3;
        input.maxLength = (opts.input && opts.input.maxLength) || 500;
        if (opts.input && opts.input.placeholder) input.placeholder = opts.input.placeholder;
        if (opts.input && opts.input.value) input.value = opts.input.value;
        err = el('p', 'ui-error-text u-hidden', (opts.input && opts.input.requiredText) || I18N.reason_required);
        field.appendChild(lab); field.appendChild(input); field.appendChild(err);
        body.appendChild(field);
        hasBody = true;
      }
      if (hasBody) box.appendChild(body);

      var foot = el('div', 'ui-modal__foot');
      var cancel = el('button', 'ui-btn ui-btn--secondary', opts.cancelLabel || I18N.cancel);
      cancel.type = 'button';
      var ok = el('button', 'ui-btn ' + (tone === 'danger' ? 'ui-btn--danger' : tone === 'success' ? 'ui-btn--success' : 'ui-btn--primary'), opts.confirmLabel || I18N.ok);
      ok.type = 'button';
      foot.appendChild(cancel); foot.appendChild(ok);
      if (!hasBody) foot.classList.add('u-mt-4');
      box.appendChild(foot);
      overlay.appendChild(box);
      doc.body.appendChild(overlay);

      function done(val) {
        dialogOpen = false;
        doc.removeEventListener('keydown', onKey, true);
        closeOverlay(overlay, true);
        if (prev && prev.focus) { try { prev.focus(); } catch (e) { /* noop */ } }
        resolve(val);
      }
      function accept() {
        if (withInput) {
          var v = (input.value || '').trim();
          var required = !opts.input || opts.input.required !== false;
          if (required && !v) { err.classList.remove('u-hidden'); input.focus(); return; }
          done(v);
        } else done(true);
      }
      function onKey(e) {
        if (e.key === 'Escape') { e.preventDefault(); done(withInput ? null : false); }
        else if (e.key === 'Enter' && !withInput && doc.activeElement !== cancel) { e.preventDefault(); accept(); }
        else trapFocus(box, e);
      }
      ok.addEventListener('click', accept);
      cancel.addEventListener('click', function () { done(withInput ? null : false); });
      overlay.addEventListener('click', function (e) { if (e.target === overlay) done(withInput ? null : false); });
      doc.addEventListener('keydown', onKey, true);
      openOverlay(overlay);
      setTimeout(function () { (input || (tone === 'danger' ? cancel : ok)).focus(); }, 30);
    });
  }
  function confirmDialog(opts) {
    if (typeof opts === 'string') opts = { message: opts };
    return buildDialog(opts || {}, false);
  }
  function askDialog(opts) {
    return buildDialog(opts || {}, true);
  }

  // ------------------------------ সার্ভার-রেন্ডার মডাল ------------------------------
  function bindModals() {
    doc.addEventListener('click', function (e) {
      var opener = e.target.closest && e.target.closest('[data-ui-modal-open]');
      if (opener) {
        var m = doc.getElementById(opener.getAttribute('data-ui-modal-open'));
        if (m) { e.preventDefault(); m._opener = opener; openOverlay(m); var f = m.querySelector(FOCUSABLE); if (f) setTimeout(function () { f.focus(); }, 30); }
        return;
      }
      var closer = e.target.closest && e.target.closest('[data-ui-modal-close]');
      if (closer) {
        var ov = closer.closest('[data-ui-modal]');
        if (ov) { e.preventDefault(); closeOverlay(ov, false); if (ov._opener) ov._opener.focus(); }
        return;
      }
      if (e.target.matches && e.target.matches('[data-ui-modal].is-open')) closeOverlay(e.target, false);
    });
    doc.addEventListener('keydown', function (e) {
      var open = doc.querySelector('[data-ui-modal].is-open');
      if (!open) return;
      if (e.key === 'Escape') { closeOverlay(open, false); if (open._opener) open._opener.focus(); }
      else trapFocus(open, e);
    });
  }

  // ------------------------------ টেবিল ------------------------------
  function initTable(wrap) {
    var table = wrap.querySelector('table');
    if (!table || table._uiBound) return;
    table._uiBound = true;
    var tbody = table.tBodies[0];
    var search = wrap.querySelector('[data-ui-table-search]');
    var chips = wrap.querySelectorAll('[data-ui-table-chip]');
    var empty = wrap.querySelector('[data-ui-table-empty]');
    var chipValue = '';
    (Array.prototype.find.call(chips, function (c) { return c.getAttribute('aria-pressed') === 'true'; }) || {}).getAttribute &&
      (chipValue = Array.prototype.find.call(chips, function (c) { return c.getAttribute('aria-pressed') === 'true'; }).getAttribute('data-ui-table-chip') || '');

    function apply() {
      var q = search ? (search.value || '').trim().toLowerCase() : '';
      var shown = 0;
      Array.prototype.forEach.call(tbody.rows, function (tr) {
        var okQ = !q || (tr.textContent || '').toLowerCase().indexOf(q) !== -1;
        var okC = !chipValue || (tr.getAttribute('data-chip') || '') === chipValue;
        var vis = okQ && okC;
        tr.classList.toggle('is-hidden', !vis);
        if (vis) shown++;
      });
      if (empty) empty.classList.toggle('is-shown', shown === 0);
    }
    if (search) search.addEventListener('input', apply);
    Array.prototype.forEach.call(chips, function (c) {
      c.addEventListener('click', function () {
        chipValue = c.getAttribute('data-ui-table-chip') || '';
        Array.prototype.forEach.call(chips, function (o) {
          var on = o === c;
          o.classList.toggle('is-active', on);
          o.setAttribute('aria-pressed', on ? 'true' : 'false');
        });
        apply();
      });
    });
    if (chipValue) apply();

    // সর্ট
    Array.prototype.forEach.call(table.querySelectorAll('th[data-sort-col]'), function (th) {
      var btn = th.querySelector('[data-ui-sort]');
      if (!btn) return;
      btn.addEventListener('click', function () {
        var col = parseInt(th.getAttribute('data-sort-col'), 10);
        var dir = th.getAttribute('aria-sort') === 'ascending' ? 'descending' : 'ascending';
        Array.prototype.forEach.call(table.querySelectorAll('th[data-sort-col]'), function (o) { o.setAttribute('aria-sort', 'none'); });
        th.setAttribute('aria-sort', dir);
        var rows = Array.prototype.slice.call(tbody.rows);
        rows.sort(function (a, b) {
          var av = a.cells[col] ? a.cells[col].getAttribute('data-sort-value') : '';
          var bv = b.cells[col] ? b.cells[col].getAttribute('data-sort-value') : '';
          var an = parseFloat(av), bn = parseFloat(bv);
          var cmp = (!isNaN(an) && !isNaN(bn) && String(an) === String(av).trim() && String(bn) === String(bv).trim())
            ? an - bn : String(av).localeCompare(String(bv), undefined, { numeric: true, sensitivity: 'base' });
          return dir === 'ascending' ? cmp : -cmp;
        });
        rows.forEach(function (r) { tbody.appendChild(r); });
      });
    });
  }

  // ------------------------------ count-up ------------------------------
  function countUp(node) {
    var target = parseFloat(node.getAttribute('data-countup'));
    if (!isFinite(target) || node._counted) return;
    node._counted = true;
    var fmt = node.getAttribute('data-countup-format') || 'int';
    function render(v) {
      if (fmt === 'money') return money(v);
      if (fmt === 'pct') return fmtNumber(v, 1) + '%';
      return fmtNumber(Math.round(v), 0);
    }
    if (reduceMotion || target === 0) { node.textContent = render(target); return; }
    var start = null, dur = 500;
    function step(ts) {
      if (start === null) start = ts;
      var p = Math.min(1, (ts - start) / dur);
      var eased = 1 - Math.pow(1 - p, 3);
      node.textContent = render(p < 1 ? target * eased : target);
      if (p < 1) requestAnimationFrame(step);
    }
    requestAnimationFrame(step);
  }

  // ------------------------------ কপি ------------------------------
  function copyText(text) {
    if (navigator.clipboard && window.isSecureContext) return navigator.clipboard.writeText(text);
    return new Promise(function (resolve, reject) {
      var ta = el('textarea', 'sr-only');
      ta.value = text;
      doc.body.appendChild(ta);
      ta.select();
      try { doc.execCommand('copy') ? resolve() : reject(); } catch (e) { reject(e); }
      doc.body.removeChild(ta);
    });
  }

  // ------------------------------ সময় ------------------------------
  var rtf = (window.Intl && Intl.RelativeTimeFormat) ? new Intl.RelativeTimeFormat(isBn ? 'bn' : 'en', { numeric: 'auto', style: 'short' }) : null;
  function relTime(d) {
    var sec = Math.round((d.getTime() - Date.now()) / 1000);
    var abs = Math.abs(sec);
    if (!rtf) return d.toLocaleString();
    if (abs < 45) return rtf.format(0, 'second');
    if (abs < 3600) return rtf.format(Math.round(sec / 60), 'minute');
    if (abs < 86400) return rtf.format(Math.round(sec / 3600), 'hour');
    if (abs < 86400 * 30) return rtf.format(Math.round(sec / 86400), 'day');
    return d.toISOString().slice(0, 10);
  }
  function refreshTimes(root) {
    Array.prototype.forEach.call((root || doc).querySelectorAll('time[data-reltime]'), function (t) {
      var d = new Date(t.getAttribute('datetime'));
      if (!isNaN(d.getTime())) {
        t.textContent = relTime(d);
        if (!t.title) t.title = d.toLocaleString(isBn ? 'bn-BD' : 'en-US');
      }
    });
  }

  // ------------------------------ থিম ------------------------------
  var THEME_KEY = 'bet420AdminTheme';
  function setTheme(theme) {
    doc.documentElement.setAttribute('data-theme', theme);
    try { localStorage.setItem(THEME_KEY, theme); } catch (e) { /* private mode */ }
    Array.prototype.forEach.call(doc.querySelectorAll('[data-ui-theme-toggle]'), function (b) {
      b.setAttribute('aria-pressed', theme === 'light' ? 'true' : 'false');
    });
    doc.dispatchEvent(new CustomEvent('admin:theme', { detail: { theme: theme } }));
  }

  // ------------------------- মোবাইল কার্ডের লেবেল -------------------------
  // .ui-table--cards মোবাইলে প্রতিটা সারিকে কার্ড বানায়, লেবেল আসে td[data-label] থেকে।
  // পুরোনো পেজের টেবিলে (আর স্ক্রিপ্টে পরে বসানো সারিতে) data-label নেই — তাই
  // thead-এর শিরোনাম থেকে বসিয়ে দেওয়া হয়; tbody বদলালে আবার।
  function labelTable(table) {
    var heads = Array.prototype.map.call(table.querySelectorAll('thead th'), function (th) {
      return (th.getAttribute('data-label') || th.textContent || '').replace(/\s+/g, ' ').trim();
    });
    if (!heads.length) return;
    Array.prototype.forEach.call(table.querySelectorAll('tbody tr'), function (tr) {
      var i = 0;
      Array.prototype.forEach.call(tr.children, function (td) {
        if (td.tagName === 'TD' && !td.hasAttribute('data-label') && heads[i] && !td.hasAttribute('colspan')) td.setAttribute('data-label', heads[i]);
        i += Number(td.getAttribute('colspan') || 1);
      });
    });
  }
  function initCardTables(root) {
    Array.prototype.forEach.call(root.querySelectorAll('table.ui-table--cards'), function (table) {
      labelTable(table);
      if (table.__uiLabelObs || !window.MutationObserver) return;
      table.__uiLabelObs = new MutationObserver(function () { labelTable(table); });
      Array.prototype.forEach.call(table.tBodies, function (tb) { table.__uiLabelObs.observe(tb, { childList: true }); });
    });
  }

  // ------------------------------ init ------------------------------
  function init(root) {
    root = root || doc;
    initCardTables(root);
    Array.prototype.forEach.call(root.querySelectorAll('[data-ui-table]'), initTable);
    Array.prototype.forEach.call(root.querySelectorAll('[data-countup]'), countUp);
    refreshTimes(root);
  }

  doc.addEventListener('click', function (e) {
    var t = e.target;
    if (!t.closest) return;
    var copy = t.closest('[data-copy]');
    if (copy) {
      e.preventDefault();
      var val = copy.getAttribute('data-copy');
      copyText(val).then(function () {
        copy.classList.add('is-copied');
        setTimeout(function () { copy.classList.remove('is-copied'); }, 1400);
        toast(I18N.copied + ': ' + val, 'success', { duration: 1800 });
      }, function () { toast(I18N.copy_failed, 'error'); });
      return;
    }
    var sec = t.closest('[data-secret-toggle]');
    if (sec) {
      var input = doc.getElementById(sec.getAttribute('data-secret-toggle'));
      if (input) {
        var show = input.type === 'password';
        input.type = show ? 'text' : 'password';
        sec.setAttribute('aria-pressed', show ? 'true' : 'false');
        sec.setAttribute('aria-label', show ? (sec.getAttribute('data-label-hide') || I18N.hide) : (sec.getAttribute('data-label-show') || I18N.show));
        var ic = sec.querySelector('i');
        if (ic) { ic.classList.toggle('fa-eye', !show); ic.classList.toggle('fa-eye-slash', show); }
      }
      return;
    }
    var menuBtn = t.closest('[data-ui-menu-toggle]');
    if (menuBtn) {
      var menu = doc.getElementById(menuBtn.getAttribute('data-ui-menu-toggle'));
      if (menu) {
        var open = !menu.classList.contains('is-open');
        Array.prototype.forEach.call(doc.querySelectorAll('.ui-menu.is-open'), function (m) { m.classList.remove('is-open'); });
        menu.classList.toggle('is-open', open);
        menuBtn.setAttribute('aria-expanded', open ? 'true' : 'false');
        if (open) { var first = menu.querySelector(FOCUSABLE); if (first) setTimeout(function () { first.focus(); }, 20); }
      }
      return;
    }
    if (!t.closest('.ui-menu')) {
      Array.prototype.forEach.call(doc.querySelectorAll('.ui-menu.is-open'), function (m) {
        m.classList.remove('is-open');
        var b = doc.querySelector('[data-ui-menu-toggle="' + m.id + '"]');
        if (b) b.setAttribute('aria-expanded', 'false');
      });
    }
    if (t.closest('[data-ui-theme-toggle]')) {
      setTheme(doc.documentElement.getAttribute('data-theme') === 'light' ? 'dark' : 'light');
      return;
    }
    if (t.closest('[data-ui-reload]')) { window.location.reload(); }
  });
  // [data-ui-busy] ফর্ম জমা পড়লে বোতামে ঘূর্ণায়মান চিহ্ন (যেমন "এখনই sync") — দুবার চাপা যায় না।
  // data-confirm থাকলে ui-hooks.js আগে নিশ্চিত করে; নিশ্চিত হলে আবার submit হয় আর তখন এটা চলে।
  doc.addEventListener('submit', function (e) {
    var form = e.target;
    if (!form.matches || !form.matches('[data-ui-busy]') || e.defaultPrevented) return;
    var btn = form.querySelector('button[type="submit"], button:not([type])');
    if (btn) { btn.classList.add('is-loading'); btn.setAttribute('aria-busy', 'true'); setTimeout(function () { btn.disabled = true; }, 0); }
  });

  doc.addEventListener('keydown', function (e) {
    if (e.key !== 'Escape') return;
    var m = doc.querySelector('.ui-menu.is-open');
    if (m) {
      m.classList.remove('is-open');
      var b = doc.querySelector('[data-ui-menu-toggle="' + m.id + '"]');
      if (b) { b.setAttribute('aria-expanded', 'false'); b.focus(); }
    }
  });

  bindModals();
  if (doc.readyState === 'loading') doc.addEventListener('DOMContentLoaded', function () { init(); });
  else init();
  setInterval(function () { refreshTimes(); }, 60000);

  window.AdminUI = {
    confirm: confirmDialog,
    ask: askDialog,
    toast: toast,
    money: money,
    formatNumber: fmtNumber,
    relTime: relTime,
    setTheme: setTheme,
    init: init,
    open: function (id) { var m = doc.getElementById(id); if (m) openOverlay(m); },
    close: function (id) { var m = doc.getElementById(id); if (m) closeOverlay(m, false); },
    flash: function (node) {
      if (!node || reduceMotion) return;
      node.classList.remove('is-flash'); void node.offsetWidth; node.classList.add('is-flash');
    },
    pulse: function (node) {
      if (!node || reduceMotion) return;
      node.classList.remove('is-pulse'); void node.offsetWidth; node.classList.add('is-pulse');
    },
    i18n: I18N,
    t: tr
  };
})();
