// সাইটজুড়ে সাধারণ UI hook — partials/head.ejs (ইউজার পেজ) ও
// partials/admin-layout.ejs (অ্যাডমিন পেজ) দুটো লেআউট থেকেই লোড হয়,
// তাই কার্যত সব পেজ এগুলো বিনামূল্যে পায়।
//
// CSP মাইগ্রেশনে (docs/CSP.md ধাপ ২) দেখা গেল একই চারটে প্যাটার্ন পেজে পেজে
// বারবার ফিরে আসছে: মডাল খোলা, মডাল বন্ধ, বদলালেই ফর্ম সাবমিট, আর ডিলিটের
// আগে নিশ্চিতকরণ। প্রতিটা পেজে আলাদা করে লেখা মানে CSRF ইনজেক্টরের মতোই
// ধীরে ধীরে সংস্করণগুলো আলাদা হয়ে যাওয়া। তাই একটাই বাস্তবায়ন।
//
// পেজ-নির্দিষ্ট স্ক্রিপ্টগুলো এই চারটে আর নিজে বাঁধবে না — বাঁধলে হ্যান্ডলার
// দুবার চলত (confirm দুবার দেখাত, ফর্ম দুবার সাবমিট হত)।

(function () {
  'use strict';

  // ==================== আধুনিক কনফার্ম + নোটিফাই (শুধু UI) ====================
  // নেটিভ window.confirm()/alert()-এর বদলে RewardModal-এর মতো স্টাইলের মডাল ও টোস্ট।
  // ui-confirm.css না থাকলে (যেমন অ্যাডমিন লেআউট) আগের নেটিভ confirm-ই চলে।
  var confirmOpen = false;

  function confirmStyled() {
    // অ্যাডমিন প্যানেল: public/js/admin-ui.js-এর নিজস্ব নিশ্চিতকরণ মডাল (ডিজাইন সিস্টেম)
    if (window.AdminUI && typeof window.AdminUI.confirm === 'function') return true;
    return !!document.querySelector('link[href*="/css/ui-confirm.css"]');
  }

  // data-confirm-user / data-confirm-amount — টাকা অনুমোদন, ব্লক বা মুছে ফেলার আগে
  // মডালে ইউজারের নাম আর পরিমাণ দেখানোর জন্য (শুধু অ্যাডমিন মডালে দেখায়)।
  function confirmOpts(node) {
    var amount = node.getAttribute('data-confirm-amount');
    var dir = node.getAttribute('data-confirm-amount-dir') || null;
    var details = [];
    var user = node.getAttribute('data-confirm-user');
    if (user) details.push({ label: metaText('ui-confirm-user-label', isBn() ? 'ইউজার' : 'User'), value: user });
    if (amount !== null && amount !== '') {
      var money = window.AdminUI && window.AdminUI.money ? window.AdminUI.money(amount, dir) : amount;
      details.push({ label: metaText('ui-confirm-amount-label', isBn() ? 'পরিমাণ' : 'Amount'), value: money, amount: true });
    }
    return {
      danger: node.hasAttribute('data-confirm-danger'),
      okLabel: node.getAttribute('data-confirm-ok') || undefined,
      title: node.getAttribute('data-confirm-title') || undefined,
      details: details
    };
  }

  function metaText(name, fallback) {
    var m = document.querySelector('meta[name="' + name + '"]');
    var v = m && m.getAttribute('content');
    return v || fallback;
  }

  function isBn() {
    return (document.documentElement.getAttribute('lang') || 'bn').toLowerCase().indexOf('en') !== 0;
  }

  // Promise<boolean>; সব প্রস্থানই (ESC, ওভারলে, বাতিল) false দেয়।
  function askConfirm(message, opts) {
    opts = opts || {};
    if (window.AdminUI && typeof window.AdminUI.confirm === 'function') {
      return window.AdminUI.confirm({
        title: opts.title, message: message, details: opts.details,
        confirmLabel: opts.okLabel, danger: !!opts.danger
      });
    }
    if (!confirmStyled()) return Promise.resolve(window.confirm(message));
    if (confirmOpen) return Promise.resolve(false);
    confirmOpen = true;
    return new Promise(function (resolve) {
      var prev = document.activeElement;
      var overlay = document.createElement('div');
      overlay.className = 'uc-overlay';
      var card = document.createElement('div');
      card.className = 'uc-card';
      card.setAttribute('role', 'alertdialog');
      card.setAttribute('aria-modal', 'true');
      card.setAttribute('aria-describedby', 'uc-msg');
      var icon = document.createElement('div');
      icon.className = 'uc-icon';
      icon.setAttribute('aria-hidden', 'true');
      icon.textContent = opts.danger ? '\u26A0\uFE0F' : '\u2753';
      var msg = document.createElement('p');
      msg.className = 'uc-msg';
      msg.id = 'uc-msg';
      msg.textContent = message;
      var row = document.createElement('div');
      row.className = 'uc-actions';
      var cancel = document.createElement('button');
      cancel.type = 'button';
      cancel.className = 'uc-btn uc-cancel';
      cancel.textContent = opts.cancelLabel || metaText('ui-confirm-cancel', isBn() ? '\u09AC\u09BE\u09A4\u09BF\u09B2' : 'Cancel');
      var ok = document.createElement('button');
      ok.type = 'button';
      ok.className = 'uc-btn uc-ok' + (opts.danger ? ' uc-danger' : '');
      ok.textContent = opts.okLabel || metaText('ui-confirm-ok', isBn() ? '\u09A8\u09BF\u09B6\u09CD\u099A\u09BF\u09A4 \u0995\u09B0\u09C1\u09A8' : 'Confirm');
      row.appendChild(cancel);
      row.appendChild(ok);
      card.appendChild(icon);
      card.appendChild(msg);
      card.appendChild(row);
      overlay.appendChild(card);
      document.body.appendChild(overlay);

      function close(result) {
        document.removeEventListener('keydown', onKey, true);
        overlay.remove();
        confirmOpen = false;
        if (prev && prev.focus) { try { prev.focus(); } catch (e) {} }
        resolve(result);
      }
      function onKey(e) {
        if (e.key === 'Escape') { e.preventDefault(); close(false); return; }
        if (e.key === 'Tab') {
          // ফোকাস-ট্র্যাপ: শুধু দুটো বাটনের মধ্যে ঘোরে
          var first = cancel, last = ok;
          if (e.shiftKey && document.activeElement === first) { e.preventDefault(); last.focus(); }
          else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first.focus(); }
          else if (document.activeElement !== first && document.activeElement !== last) { e.preventDefault(); first.focus(); }
        }
      }
      document.addEventListener('keydown', onKey, true);
      overlay.addEventListener('click', function (e) { if (e.target === overlay) close(false); });
      cancel.addEventListener('click', function () { close(false); });
      ok.addEventListener('click', function () { close(true); });
      cancel.focus(); // ধ্বংসাত্মক কাজে ডিফল্ট ফোকাস "বাতিল"-এ
    });
  }

  // টোস্ট: Bet420Toast (head.ejs) থাকলে সেটা; type = success | error | info
  function notify(message, type, duration) {
    if (!message) return;
    if (window.Bet420Toast && typeof window.Bet420Toast.show === 'function') {
      window.Bet420Toast.show(message, type || 'info', duration);
    }
  }

  window.Bet420UI = { confirm: askConfirm, notify: notify };

  function init() {
    document.querySelectorAll('[data-modal-open]').forEach(function (btn) {
      btn.addEventListener('click', function () {
        var el = document.getElementById(btn.getAttribute('data-modal-open'));
        if (!el) return;
        // অ্যাডমিনের ডিজাইন-সিস্টেম মডাল (ui-modal-overlay) AdminUI খোলে — ফোকাস-ট্র্যাপ,
        // Esc, অ্যানিমেশনসহ। বাকিরা `hidden` ক্লাসে লুকায় বা `show` ক্লাসে দেখায়।
        if (window.AdminUI && el.classList.contains('ui-modal-overlay')) { window.AdminUI.open(el.id); return; }
        el.classList.remove('hidden');
        el.classList.add('show');
      });
    });

    document.querySelectorAll('[data-modal-close]').forEach(function (btn) {
      btn.addEventListener('click', function () {
        var el = document.getElementById(btn.getAttribute('data-modal-close'));
        if (!el) return;
        if (window.AdminUI && el.classList.contains('ui-modal-overlay')) { window.AdminUI.close(el.id); return; }
        el.classList.add('hidden');
        el.classList.remove('show');
      });
    });

    // সাবমিটের সময় নির্দিষ্ট বাটনে লোডিং স্টেট। Bet420Toast না থাকলে চুপচাপ
    // এড়িয়ে যায় — আগে ইনলাইন সংস্করণে `Bet420Toast.setLoading(...)` সরাসরি
    // ডাকা হত, ফলে স্ক্রিপ্টটা লোড না হলে TypeError-এ সাবমিটই আটকে যেত।
    document.querySelectorAll('form[data-loading-target]').forEach(function (form) {
      form.addEventListener('submit', function () {
        var btn = document.getElementById(form.getAttribute('data-loading-target'));
        if (btn && window.Bet420Toast) {
          window.Bet420Toast.setLoading(btn, true, form.getAttribute('data-loading-label') || '');
        }
      });
    });

    // বাটনে সরাসরি লোডিং লেবেল (ফর্ম নয়, বাটন নিজেই)
    document.querySelectorAll('[data-loading-label]:not(form)').forEach(function (btn) {
      btn.addEventListener('click', function () {
        if (window.Bet420Toast) {
          window.Bet420Toast.setLoading(btn, true, btn.getAttribute('data-loading-label'));
        }
      });
    });

    document.querySelectorAll('[data-auto-submit]').forEach(function (el) {
      el.addEventListener('change', function () { if (el.form) el.form.submit(); });
    });

    // "বন্ধ করুন" ধরনের বাটন — আগে অ্যাট্রিবিউটে সরাসরি
    // `this.parentElement.remove()` লেখা ছিল।
    document.querySelectorAll('[data-dismiss]').forEach(function (btn) {
      btn.addEventListener('click', function () {
        var sel = btn.getAttribute('data-dismiss');
        // খালি মান = নিকটতম প্যারেন্ট; নইলে CSS selector দিয়ে খোঁজা হয়
        var target = sel ? btn.closest(sel) : btn.parentElement;
        if (target) target.remove();
      });
    });

    document.querySelectorAll('[data-reload]').forEach(function (btn) {
      btn.addEventListener('click', function () { location.reload(); });
    });

    // নেভিগেশন — আগে `location.href='...'` অ্যাট্রিবিউটে বসত।
    // শুধু সাইট-অভ্যন্তরীণ পাথ মানা হয়: `//evil.com` বা `javascript:` দিলে
    // কিছুই হয় না, তাই এই hook দিয়ে বাইরের সাইটে পাঠানো যায় না।
    document.querySelectorAll('[data-href]').forEach(function (el) {
      el.addEventListener('click', function () {
        var href = el.getAttribute('data-href') || '';
        if (!/^\/(?![/\\])/.test(href)) return; // ব্রাউজার "/\\" কেও "//" ধরে
        location.href = '/' + href.slice(1).replace(/[<>"']/g, encodeURIComponent);
      });
    });

    // গেম পেজের বাজি-নির্বাচন বাটন। এগুলো ইনলাইন স্ক্রিপ্ট innerHTML দিয়ে
    // রানটাইমে বানায়, অর্থাৎ init() চলার সময় DOM-এ থাকেই না — তাই
    // querySelectorAll নয়, ডকুমেন্ট-লেভেল ডেলিগেশন।
    //
    // প্রতিটা গেম নিজের নির্বাচন-ফাংশনটা window.Bet420GameSelect-এ রেজিস্টার
    // করে (আগে ফাংশনগুলো গ্লোবাল ছিল বলেই অ্যাট্রিবিউট থেকে ডাকা যেত)।
    document.addEventListener('click', function (e) {
      if (!e.target || !e.target.closest) return;
      var el = e.target.closest('[data-game-select]');
      if (!el) return;
      if (typeof window.Bet420GameSelect === 'function') {
        window.Bet420GameSelect(el.getAttribute('data-game-select'), el);
      }
    });

    // ছবি লোড না হলে কী করতে হবে। আগে অ্যাট্রিবিউটে সরাসরি
    // `this.style.display='none'` জাতীয় কোড লেখা ছিল।
    // ডেলিগেশন কাজ করে না — error ইভেন্ট bubble করে না — তাই capture ধাপে।
    document.addEventListener('error', function (e) {
      var el = e.target;
      if (!el || el.tagName !== 'IMG' || !el.hasAttribute('data-img-fallback')) return;
      var mode = el.getAttribute('data-img-fallback');
      if (mode === 'remove') el.remove();
      else if (mode === 'fade') el.style.opacity = '0.3';
      else el.style.display = 'none';
    }, true);

    // নিশ্চিতকরণ ডেলিগেশনে — অনেক অ্যাডমিন টেবিল সারি রানটাইমে বানায়,
    // তাই প্রতি-ফর্ম bind করলে নতুন সারির ফর্ম বাদ পড়ত।
    document.addEventListener('submit', function (e) {
      var form = e.target;
      if (!form || !form.matches || !form.matches('form[data-confirm]')) return;
      if (form.__ucOk) { form.__ucOk = false; return; }
      var text = form.getAttribute('data-confirm');
      if (!confirmStyled()) {
        if (!window.confirm(text)) e.preventDefault();
        return;
      }
      // মডাল দেখিয়ে আটকে রাখি; অন্য সাবমিট-হ্যান্ডলার (লোডিং স্টেট ইত্যাদি) নিশ্চিতের পরে একবারই চলবে
      e.preventDefault();
      e.stopPropagation();
      var submitter = e.submitter || null;
      askConfirm(text, confirmOpts(form))
        .then(function (yes) {
          if (!yes) return;
          form.__ucOk = true;
          if (typeof form.requestSubmit === 'function') {
            try { form.requestSubmit(submitter || undefined); } catch (err) { form.requestSubmit(); }
          } else {
            form.submit();
          }
        });
    }, true);

    // ফর্ম নয় — বাটন বা লিংকে সরাসরি নিশ্চিতকরণ। আগে এগুলোয়
    // `onclick="return confirm(...)"` ছিল, যেখানে false ফিরলে ডিফল্ট
    // অ্যাকশন (সাবমিট বা নেভিগেশন) থেমে যেত। preventDefault() সেটাই করে।
    document.addEventListener('click', function (e) {
      if (!e.target || !e.target.closest) return;
      var el = e.target.closest('[data-confirm]');
      if (!el || el.tagName === 'FORM') return;
      if (el.__ucOk) { el.__ucOk = false; return; }
      var text = el.getAttribute('data-confirm');
      if (!confirmStyled()) {
        if (!window.confirm(text)) { e.preventDefault(); e.stopPropagation(); }
        return;
      }
      e.preventDefault();
      e.stopPropagation();
      askConfirm(text, confirmOpts(el))
        .then(function (yes) {
          if (!yes) return;
          el.__ucOk = true;
          el.click();
        });
    }, true);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
