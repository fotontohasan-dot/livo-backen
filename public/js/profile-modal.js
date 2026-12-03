/* ProfileModal — প্রোফাইল ফিচারের আধুনিক পপআপ (RewardModal-এর মতো ডিজাইন)।
 * ডেটা/লেবেল সার্ভার-রেন্ডার করা ফ্র্যাগমেন্ট থেকে (GET /profile/modal/:name; EJS অটো-এস্কেপ)।
 * href ফলব্যাক: JS বন্ধ বা ফ্র্যাগমেন্ট ফেল করলে পুরনো পেজেই যায়। ব্রাউজার ইতিহাসে নতুন এন্ট্রি যোগ করে না।
 * ESC, ওভারলে-ক্লিক, ফোকাস-ট্র্যাপ, ফোকাস ফেরত। */
(function (w, d) {
  'use strict';
  var L = { close: 'Close', loading: '…', error: 'Error', filterBad: 'Inappropriate content', done: 'Done' };
  var cfg = d.getElementById('pm-labels');
  if (cfg) { try { var j = JSON.parse(cfg.textContent) || {}; for (var k in j) if (j[k]) L[k] = j[k]; } catch (e) {} }
  var state = null;

  // pm-js: এই স্ক্রিপ্ট লোড হলে <html>-এ বসে; CSS শুধু তখনই মডালে-আসা পুরনো ইনলাইন ফর্ম লুকায়।
  // JS বন্ধ বা স্ক্রিপ্ট লোড-ফেল হলে ক্লাস থাকে না → পুরনো ফর্ম আগের মতোই দৃশ্যমান।
  // ফ্র্যাগমেন্ট লোড ফেল হলে ক্লাস সরে যায়; ফলব্যাক পেজে '#pm-off' থাকলে ক্লাস বসানোই হয় না।
  var root = d.documentElement;
  function pmOffHash() { return /(^|[#&])pm-off$/.test(w.location.hash || ''); }
  if (root && !pmOffHash()) root.classList.add('pm-js');
  function unhideOld() { if (root) root.classList.remove('pm-js'); }
  function goFallback(href) {
    var a = d.createElement('a'); a.href = href;
    // ফলব্যাক = বর্তমান পেজ হলে রিলোড নয় (লুপ এড়াতে); পুরনো ফর্ম এখন দৃশ্যমান
    if (!a.hash && a.pathname === w.location.pathname && a.search === w.location.search) return;
    w.location.href = href + (a.hash ? '' : '#pm-off');
  }

  function focusables(root) {
    return Array.prototype.slice.call(root.querySelectorAll('a[href],button:not([disabled]),input:not([disabled]),select,textarea,summary,[tabindex]:not([tabindex="-1"])'))
      .filter(function (el) { return el.offsetParent !== null || el === d.activeElement; });
  }
  function onKey(e) {
    if (!state || e.defaultPrevented) return;
    if (d.querySelector('.uc-overlay') || d.querySelector('.rm-overlay')) return; // উপরে অন্য মডাল থাকলে সেটাই আগে
    if (e.key === 'Escape') { e.preventDefault(); close(); return; }
    if (e.key !== 'Tab') return;
    var f = focusables(state.card); if (!f.length) return;
    var first = f[0], last = f[f.length - 1];
    if (!state.card.contains(d.activeElement)) { e.preventDefault(); first.focus(); }
    else if (e.shiftKey && d.activeElement === first) { e.preventDefault(); last.focus(); }
    else if (!e.shiftKey && d.activeElement === last) { e.preventDefault(); first.focus(); }
  }

  function build() {
    var ov = d.createElement('div'); ov.className = 'pm-overlay';
    var card = d.createElement('div'); card.className = 'pm-card';
    card.setAttribute('role', 'dialog'); card.setAttribute('aria-modal', 'true'); card.setAttribute('aria-labelledby', 'pmTitle');
    var head = d.createElement('div'); head.className = 'pm-head';
    var title = d.createElement('h2'); title.className = 'pm-title'; title.id = 'pmTitle';
    var x = d.createElement('button'); x.type = 'button'; x.className = 'pm-close'; x.setAttribute('aria-label', L.close); x.textContent = '\u00D7';
    head.appendChild(title); head.appendChild(x);
    var body = d.createElement('div'); body.className = 'pm-body';
    card.appendChild(head); card.appendChild(body); ov.appendChild(card);
    ov.addEventListener('click', function (e) { if (e.target === ov) close(); });
    x.addEventListener('click', close);
    card.addEventListener('click', onInner);
    d.body.appendChild(ov); d.body.classList.add('pm-lock');
    d.addEventListener('keydown', onKey);
    requestAnimationFrame(function () { ov.classList.add('pm-show'); });
    state = { overlay: ov, card: card, body: body, titleEl: title, prev: d.activeElement, seq: 0 };
    x.focus();
  }

  function setContent(html) {
    if (!state) return;
    state.inline = null; // পপআপ লোড হয়েছে — ইনলাইন ফলব্যাক আর লাগবে না
    state.body.innerHTML = html; // সার্ভার-রেন্ডার (EJS এস্কেপড) ফ্র্যাগমেন্ট; ইউজার-ইনপুট এখানে কাঁচা ঢোকে না
    var frag = state.body.querySelector('.pm-frag');
    state.titleEl.textContent = (frag && frag.getAttribute('data-pm-title')) || '';
    var bars = state.body.querySelectorAll('[data-pm-w]');
    for (var i = 0; i < bars.length; i++) { (function (b) { requestAnimationFrame(function () { b.style.width = b.getAttribute('data-pm-w') + '%'; }); })(bars[i]); }
    state.body.scrollTop = 0;
    var fl = state.body.querySelectorAll('[data-pm-filter]');
    for (var q = 0; q < fl.length; q++) {
      if (typeof w.attachContentFilter === 'function') { var sb = fl[q].form && fl[q].form.querySelector('button[type="submit"]'); w.attachContentFilter(fl[q], { submitButton: sb }); }
    }
    if (typeof w.ProfileModal.onContent === 'function') w.ProfileModal.onContent(state.body);
  }

  function setMessage(cls, text) {
    if (!state) return;
    state.body.textContent = '';
    var p = d.createElement('p'); p.className = cls; p.textContent = text; state.body.appendChild(p);
  }

  // ফ্র্যাগমেন্ট লোড ফেল হলে পেজের আগে থেকে থাকা ইনলাইন ফর্ম (data-pm-inline="<id>") দেখায়
  function showInline(id) {
    var f = d.getElementById(id); if (!f) return;
    f.style.display = 'flex';
    if (f.scrollIntoView) { try { f.scrollIntoView({ block: 'center' }); } catch (e) {} }
    var i = f.querySelector('input:not([type="hidden"])'); if (i && i.focus) { try { i.focus(); } catch (e) {} }
  }

  // url থেকে ফ্র্যাগমেন্ট নিয়ে আসে; ব্যর্থ হলে fallback (পুরনো পেজ) খোলে
  function load(url, fallback) {
    if (!state) return;
    var my = ++state.seq;
    setMessage('pm-empty', L.loading);
    fetch(url, { credentials: 'same-origin', headers: { 'X-Requested-With': 'XMLHttpRequest', Accept: 'text/html' } })
      .then(function (r) { if (!r.ok) throw new Error('http ' + r.status); return r.text(); })
      .then(function (html) { if (state && my === state.seq) setContent(html); })
      .catch(function () {
        if (!state || my !== state.seq) return;
        unhideOld(); // লোড-ফেলে পুরনো ইনলাইন ফর্ম আগের মতো দৃশ্যমান
        if (fallback) { close(); goFallback(fallback); return; }
        if (state.inline) { var id = state.inline; close(); showInline(id); return; } // পেজেই থাকা ইনলাইন ফর্মে ফেরা
        setMessage('pm-error', L.error);
      });
  }

  function openUrl(name, opts) {
    opts = opts || {};
    if (state) close();
    build();
    state.onClose = opts.onClose;
    state.inline = opts.inline || null;
    load('/profile/modal/' + encodeURIComponent(name) + (opts.query || ''), opts.fallback);
    return api;
  }

  function close() {
    if (!state) return;
    var st = state; state = null;
    d.removeEventListener('keydown', onKey);
    d.body.classList.remove('pm-lock');
    if (st.overlay.parentNode) st.overlay.parentNode.removeChild(st.overlay);
    if (st.prev && st.prev.focus) { try { st.prev.focus(); } catch (e) {} }
    if (typeof st.onClose === 'function') st.onClose();
  }

  function toast(msg, type) {
    if (!msg) return;
    if (w.Bet420UI && w.Bet420UI.notify) w.Bet420UI.notify(msg, type || 'success');
    else if (w.Bet420Toast && w.Bet420Toast.show) w.Bet420Toast.show(msg, type || 'success');
  }
  function copyText(text, okMsg) {
    var done = function () { toast(okMsg, 'success'); };
    if (w.navigator.clipboard && w.navigator.clipboard.writeText) { w.navigator.clipboard.writeText(text).then(done, function () {}); return; }
    var ta = d.createElement('textarea'); ta.value = text; ta.setAttribute('readonly', ''); ta.className = 'pm-sr';
    d.body.appendChild(ta); ta.select();
    try { if (d.execCommand('copy')) done(); } catch (e) {}
    d.body.removeChild(ta);
  }

  // ---- ফর্ম (form[data-pm-form]): action/method/name/_csrf হুবহু ফ্র্যাগমেন্টের ফর্মেই; জমা fetch দিয়ে ----
  // সার্ভারের রিডাইরেক্ট-করা পেজ থেকে ফ্ল্যাশ (সফল/ব্যর্থ) বার্তা পড়ে মডালের ভেতরে দেখায়।
  function stripEmoji(s) { return String(s || '').replace(/^[\s\u2600-\u27BF\uFE0F\u{1F300}-\u{1FAFF}]+/u, '').trim(); }
  function parseFlash(html) {
    try {
      var doc = new w.DOMParser().parseFromString(html, 'text/html');
      var ok = doc.querySelector('.alert-success'), er = doc.querySelector('.alert-error');
      if (er) return { kind: 'err', text: stripEmoji(er.textContent) };
      if (ok) return { kind: 'ok', text: stripEmoji(ok.textContent) };
    } catch (e) {}
    try { var j = JSON.parse(html); if (j && (j.message || j.error)) return { kind: j.success === false || j.ok === false ? 'err' : 'ok', text: String(j.message || j.error) }; } catch (e) {}
    return null;
  }
  function showMsg(kind, text) {
    if (!state || !text) return;
    var box = state.body.querySelector('[data-pm-msgs]');
    if (!box) { box = d.createElement('div'); box.setAttribute('data-pm-msgs', ''); state.body.insertBefore(box, state.body.firstChild); }
    box.textContent = '';
    var m = d.createElement('div'); m.className = 'pm-msg pm-msg-' + (kind === 'ok' ? 'ok' : 'err'); m.setAttribute('role', kind === 'ok' ? 'status' : 'alert');
    m.textContent = (kind === 'ok' ? '\u2705 ' : '\u274C ') + text;
    box.appendChild(m);
    state.body.scrollTop = 0;
  }
  d.addEventListener('submit', function (e) {
    var f = e.target;
    if (!state || !f || !f.matches || !f.matches('form[data-pm-form]') || !state.card.contains(f)) return;
    if (e.defaultPrevented) return; // data-confirm-এ "না" (নেটিভ confirm ফলব্যাক) হলে জমা নয়
    e.preventDefault();
    if (f.__pmBusy) return;
    var filt = f.querySelector('[data-pm-filter]');
    if (filt && typeof w.contentFilterIsBad === 'function' && w.contentFilterIsBad(filt.value)) { showMsg('err', L.filterBad); return; }
    f.__pmBusy = true;
    var btns = f.querySelectorAll('button[type="submit"]'); for (var i = 0; i < btns.length; i++) btns[i].disabled = true;
    var done = function () { f.__pmBusy = false; for (var k = 0; k < btns.length; k++) btns[k].disabled = false; };
    var body = new w.URLSearchParams(new w.FormData(f)).toString();
    var reload = f.getAttribute('data-pm-reload'), resetIt = f.hasAttribute('data-pm-reset'), my = state.seq;
    fetch(f.getAttribute('action'), { method: (f.getAttribute('method') || 'POST').toUpperCase(), credentials: 'same-origin', headers: { 'X-Requested-With': 'XMLHttpRequest', 'Content-Type': 'application/x-www-form-urlencoded' }, body: body })
      .then(function (r) { return r.text().then(function (t) { return { ok: r.ok, status: r.status, text: t }; }); })
      .then(function (res) {
        done();
        if (!state || my !== state.seq) return;
        var fl = parseFlash(res.text);
        var kind = fl ? fl.kind : (res.ok ? 'ok' : 'err');
        var text = fl ? fl.text : (res.ok ? stripEmoji(L.done) : L.error);
        // রেট-লিমিটারের 429 বডি প্লেইন টেক্সট (ফ্ল্যাশ/JSON নয়): ট্রিম করে ≤200 অক্ষর; ফাঁকা হলে L.error। showMsg textContent ব্যবহার করে, তাই HTML রেন্ডার হয় না।
        if (!fl && res.status === 429) { var rl = String(res.text || '').trim().slice(0, 200); if (rl) text = rl; }
        if (kind === 'ok' && resetIt) f.reset();
        if (kind === 'ok' && reload) {
          load('/profile/modal/' + encodeURIComponent(reload), null);
          var wait = setInterval(function () { if (!state) { clearInterval(wait); return; } if (state.body.querySelector('.pm-frag')) { clearInterval(wait); showMsg(kind, text); } }, 60);
          setTimeout(function () { clearInterval(wait); }, 8000);
          return;
        }
        showMsg(kind, text);
      })
      .catch(function () { done(); showMsg('err', L.error); });
  });

  // মডালের ভেতরের ক্লিক: পেজিং, ট্যাব, কপি/শেয়ার, অন্য পপআপ, রিওয়ার্ড মডাল
  function onInner(e) {
    var t = e.target; if (!t || !t.closest) return;
    var nav = t.closest('[data-pm-nav]');
    if (nav) { e.preventDefault(); load(nav.getAttribute('href'), null); return; }
    var tab = t.closest('[data-pm-tab]');
    if (tab) {
      e.preventDefault();
      var key = tab.getAttribute('data-pm-tab');
      var tabs = state.body.querySelectorAll('[data-pm-tab]');
      for (var i = 0; i < tabs.length; i++) {
        var on = tabs[i].getAttribute('data-pm-tab') === key;
        tabs[i].classList.toggle('pm-on', on); tabs[i].setAttribute('aria-selected', on ? 'true' : 'false');
      }
      var panels = state.body.querySelectorAll('[data-pm-panel]');
      for (var j = 0; j < panels.length; j++) panels[j].hidden = panels[j].getAttribute('data-pm-panel') !== key;
      return;
    }
    var cp = t.closest('[data-pm-copy]');
    if (cp) { e.preventDefault(); copyText(cp.getAttribute('data-pm-copy'), cp.getAttribute('data-pm-copied')); return; }
    var sh = t.closest('[data-pm-share]');
    if (sh) {
      e.preventDefault();
      var url = sh.getAttribute('data-pm-share');
      if (w.navigator.share) { w.navigator.share({ title: sh.getAttribute('data-pm-share-title') || '', text: sh.getAttribute('data-pm-share-text') || '', url: url }).catch(function () {}); }
      else copyText(url, sh.getAttribute('data-pm-copied'));
      return;
    }
    var sub = t.closest('[data-pm]');
    if (sub) { e.preventDefault(); openUrl(sub.getAttribute('data-pm'), { fallback: sub.getAttribute('href') }); return; }
    if (t.closest('[data-reward-modal]')) close(); // রিওয়ার্ড মডাল (reward-flows.js) উপরে খুলবে
  }

  // পেজের [data-pm] ট্রিগার (a বা button); মডিফায়ার-ক্লিকে (নতুন ট্যাব) হস্তক্ষেপ নয়
  d.addEventListener('click', function (e) {
    if (e.defaultPrevented || e.button > 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
    var el = e.target && e.target.closest ? e.target.closest('[data-pm]') : null;
    if (!el || (state && state.card.contains(el))) return;
    e.preventDefault();
    openUrl(el.getAttribute('data-pm'), { fallback: el.getAttribute('href'), inline: el.getAttribute('data-pm-inline') });
  });

  // সারির বিস্তারিত (কোনো নেটওয়ার্ক নয়): data-pm-row = {title, tone, rows:[[লেবেল, মান],...]}; DOM textContent দিয়ে
  function openDetail(data) {
    if (!data || !data.rows) return;
    if (state) close();
    build();
    var frag = d.createElement('div'); frag.className = 'pm-frag';
    var dl = d.createElement('dl'); dl.className = 'pm-kv' + (data.tone ? ' pm-tone-' + String(data.tone).replace(/[^a-z]/g, '') : '');
    for (var i = 0; i < data.rows.length; i++) {
      var r = data.rows[i], row = d.createElement('div'), dt = d.createElement('dt'), dd = d.createElement('dd');
      dt.textContent = String(r[0]); dd.textContent = String(r[1]);
      row.appendChild(dt); row.appendChild(dd); dl.appendChild(row);
    }
    frag.appendChild(dl);
    state.body.textContent = ''; state.body.appendChild(frag);
    state.titleEl.textContent = String(data.title || '');
    return api;
  }
  function rowData(el) { try { return JSON.parse(el.getAttribute('data-pm-row')); } catch (e) { return null; } }
  d.addEventListener('click', function (e) {
    var el = e.target && e.target.closest ? e.target.closest('[data-pm-row]') : null;
    if (!el || e.defaultPrevented) return;
    if (e.target.closest('a,button,form,input,select,textarea,label')) return; // সারির ভেতরের নিজস্ব কন্ট্রোল আগে
    var data = rowData(el); if (data) { e.preventDefault(); openDetail(data); }
  });
  d.addEventListener('keydown', function (e) {
    if ((e.key !== 'Enter' && e.key !== ' ') || state) return;
    var el = e.target && e.target.hasAttribute && e.target.hasAttribute('data-pm-row') ? e.target : null;
    if (!el) return;
    var data = rowData(el); if (data) { e.preventDefault(); openDetail(data); }
  });

  var api = { open: openUrl, detail: openDetail, close: close, isOpen: function () { return !!state; }, load: load, onContent: null };
  w.ProfileModal = api;
})(window, document);
