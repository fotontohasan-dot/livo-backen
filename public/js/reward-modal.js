/* RewardModal — reusable reward overlay. Countdown comes from server seconds, never the device clock. */
(function (w, d) {
  'use strict';
  var LABELS = {
    close: 'বন্ধ করুন', claim: 'ক্লেইম করুন', h: 'ঘণ্টা', m: 'মিনিট', s: 'সেকেন্ড',
    canClaimAgain: 'আবার ক্লেইম করা যাবে', remaining: 'অবশিষ্ট সময়'
  };
  var state = null;

  function lang() { return (d.documentElement.getAttribute('lang') || 'bn').toLowerCase(); }
  function loc() { return lang().indexOf('en') === 0 ? 'en-US' : 'bn-BD'; }
  function art() { return lang().indexOf('en') === 0 ? '-en' : ''; } // ছবির ভেতরের লেখা সাইটের ভাষায়
  function num(n) { return Number(n).toLocaleString(loc()); }
  function pad(n) { return Number(n).toLocaleString(loc(), { minimumIntegerDigits: 2 }); }
  function esc(s) { var e = d.createElement('div'); e.textContent = s == null ? '' : String(s); return e.innerHTML; }
  function focusables(root) {
    return Array.prototype.slice.call(root.querySelectorAll('button:not([disabled]),[href],input,select,textarea,[tabindex]:not([tabindex="-1"])'));
  }

  function renderCount(st) {
    var t = Math.max(0, st.remaining);
    var h = Math.floor(t / 3600), m = Math.floor((t % 3600) / 60), s = t % 60;
    st.countEl.innerHTML = '<span>' + pad(h) + '<small>' + esc(LABELS.h) + '</small></span><b class="rm-colon">:</b><span>' + pad(m) +
      '<small>' + esc(LABELS.m) + '</small></span><b class="rm-colon">:</b><span>' + pad(s) + '<small>' + esc(LABELS.s) + '</small></span>';
  }

  function stopTimer(st) { if (st.timer) { clearInterval(st.timer); st.timer = null; } }

  function startTimer(st) {
    stopTimer(st);
    if (st.remaining == null) return;
    renderCount(st);
    st.timer = setInterval(function () {
      st.remaining -= 1; // tick of 1s; value was synced from the server
      if (st.remaining <= 0) {
        st.remaining = 0; renderCount(st); stopTimer(st);
        st.noteEl.textContent = LABELS.canClaimAgain;
        if (typeof st.opts.onZero === 'function') st.opts.onZero(api);
        return;
      }
      renderCount(st);
    }, 1000);
  }

  function onVisibility() {
    if (!state) return;
    if (d.hidden) { stopTimer(state); return; }
    if (typeof state.opts.onResync === 'function') state.opts.onResync(api); // re-sync from server
    else startTimer(state);
  }

  function onKey(e) {
    if (!state) return;
    if (e.key === 'Escape') { e.preventDefault(); api.close(); return; }
    if (e.key !== 'Tab') return;
    var f = focusables(state.card); if (!f.length) return;
    var first = f[0], last = f[f.length - 1];
    if (e.shiftKey && d.activeElement === first) { e.preventDefault(); last.focus(); }
    else if (!e.shiftKey && d.activeElement === last) { e.preventDefault(); first.focus(); }
  }

  var api = {
    setLabels: function (l) { for (var k in l) if (Object.prototype.hasOwnProperty.call(l, k)) LABELS[k] = l[k]; },
    formatNumber: num,
    formatPadded: pad,
    open: function (o) {
      o = o || {};
      if (state) api.close();
      var st = { opts: o, prevFocus: d.activeElement, remaining: null, timer: null };
      var ov = d.createElement('div'); ov.className = 'rm-overlay';
      var theme = o.theme === 'gold' ? ' rm-theme-gold' : '';
      if (o.skin) {
        // ইউজারের নিজের ডিজাইন করা স্কিন (PNG) — লাইভ অংশগুলো (টাইমার, ডিম, বাটন, %) ওপরে বসে
        st.skin = true;
        ov.innerHTML = '<div class="rm-card rm-skin rm-skin-' + esc(o.skin) + '" role="dialog" aria-modal="true" aria-labelledby="rmTitle">' +
          '<div class="rm-skin-stage"><img class="rm-skin-img" src="/img/rewards/' + esc(o.skin) + '-skin' + art() + '.webp" alt="" draggable="false">' +
          '<h2 class="rm-sr" id="rmTitle">' + esc(o.title) + '</h2>' +
          '<button type="button" class="rm-close" aria-label="' + esc(LABELS.close) + '">&times;</button>' +
          '<div class="rm-count" data-rm="count" hidden></div>' +
          '<div class="rm-art" data-rm="art"></div>' +
          '<button type="button" class="rm-claim rm-claim-idle" data-rm="claim" disabled>' + esc(LABELS.claim) + '</button>' +
          '<div data-rm="progress" hidden><div class="rm-bar"><i></i><b class="rm-bar-pct"></b></div><div class="rm-bar-txt"></div></div></div>' +
          '<div class="rm-skin-msg"><div class="rm-body" data-rm="body"></div><div class="rm-reason" data-rm="note"></div><div class="rm-reason" data-rm="reason"></div></div></div>';
      } else {
      ov.innerHTML = '<div class="rm-card' + theme + '" role="dialog" aria-modal="true" aria-labelledby="rmTitle">' +
        '<button type="button" class="rm-close" aria-label="' + esc(LABELS.close) + '">&times;</button>' +
        '<img class="rm-head" src="/img/rewards/header' + art() + '.webp" alt="" draggable="false"><div class="rm-ribbon" id="rmTitle">' + esc(o.title) + '</div>' +
        '<div class="rm-art" data-rm="art"></div><div class="rm-body" data-rm="body"></div>' +
        '<div class="rm-count" data-rm="count" hidden></div><div class="rm-reason" data-rm="note"></div>' +
        '<div data-rm="progress" hidden><div class="rm-bar"><i></i><b class="rm-bar-pct"></b></div><div class="rm-bar-txt"></div></div>' +
        '<button type="button" class="rm-claim" data-rm="claim" disabled>' + esc(LABELS.claim) + '</button>' +
        '<div class="rm-reason" data-rm="reason"></div></div>';
      }
      st.overlay = ov; st.card = ov.firstChild;
      st.skin = !!o.skin;
      var hd = ov.querySelector('.rm-head'); if (hd) hd.addEventListener('error', function () { st.card.classList.add('rm-noimg'); }); // fallback: text ribbon
      st.artEl = ov.querySelector('[data-rm=art]'); st.bodyEl = ov.querySelector('[data-rm=body]');
      st.countEl = ov.querySelector('[data-rm=count]'); st.noteEl = ov.querySelector('[data-rm=note]');
      st.progEl = ov.querySelector('[data-rm=progress]'); st.claimEl = ov.querySelector('[data-rm=claim]');
      st.reasonEl = ov.querySelector('[data-rm=reason]');
      if (o.body) st.bodyEl.textContent = o.body;
      ov.addEventListener('click', function (e) { if (e.target === ov) api.close(); });
      ov.querySelector('.rm-close').addEventListener('click', function () { api.close(); });
      st.claimEl.addEventListener('click', function () {
        if (st.claimEl.disabled) return; // greyed button never calls the API
        if (typeof o.onClaim === 'function') o.onClaim(api);
      });
      d.body.appendChild(ov); d.body.classList.add('rm-lock');
      d.addEventListener('keydown', onKey); d.addEventListener('visibilitychange', onVisibility);
      state = st;
      if (o.countdownSeconds != null) api.setCountdown(o.countdownSeconds);
      if (o.progress) api.setProgress(o.progress); else if (o.skin) api.setProgress({ current: 0, total: 0 });
      requestAnimationFrame(function () { ov.classList.add('rm-show'); });
      st.card.querySelector('.rm-close').focus();
      return api;
    },
    setCountdown: function (sec) {
      if (!state) return; state.remaining = Math.max(0, parseInt(sec, 10) || 0);
      state.countEl.setAttribute('data-label', LABELS.remaining); state.countEl.hidden = false; if (state.noteEl.textContent === LABELS.canClaimAgain) state.noteEl.textContent = ''; startTimer(state);
    },
    setProgress: function (p) {
      if (!state || !p) return;
      var pct = p.total > 0 ? Math.min(100, Math.floor((p.current / p.total) * 100)) : 0;
      state.progEl.hidden = false;
      state.progEl.querySelector('.rm-bar-txt').textContent = num(p.current) + ' / ' + num(p.total) + ' (' + num(pct) + '%)';
      var pe = state.progEl.querySelector('.rm-bar-pct'); if (pe) pe.textContent = (p.total > 0 ? Math.min(100, (p.current / p.total) * 100) : 0).toFixed(2) + '%';
      var bar = state.progEl.querySelector('i');
      requestAnimationFrame(function () { bar.style.width = pct + '%'; });
    },
    setClaimVisible: function (v) {
      if (!state) return;
      if (state.skin) { state.claimEl.hidden = false; state.claimEl.classList.toggle('rm-claim-idle', !v); if (!v) state.reasonEl.textContent = ''; return; }
      state.claimEl.hidden = !v; if (!v) state.reasonEl.textContent = '';
    },
    setNote: function (t) { if (state) state.noteEl.textContent = t || ''; },
    setArt: function (html) { if (state) state.artEl.innerHTML = html; },
    setBody: function (text) { if (state) state.bodyEl.textContent = text; },
    setClaim: function (enabled, reason, label) {
      if (!state) return;
      state.claimEl.disabled = !enabled;
      if (label) { state.claimEl.textContent = label; state.claimEl.classList.toggle('rm-claim-long', label.length > 12); }
      state.reasonEl.textContent = enabled ? '' : (reason || '');
    },
    isOpen: function () { return !!state; },
    close: function () {
      if (!state) return;
      var st = state; state = null; stopTimer(st);
      d.removeEventListener('keydown', onKey); d.removeEventListener('visibilitychange', onVisibility);
      d.body.classList.remove('rm-lock');
      if (st.overlay.parentNode) st.overlay.parentNode.removeChild(st.overlay);
      if (st.prevFocus && st.prevFocus.focus) { try { st.prevFocus.focus(); } catch (e) {} }
      if (typeof st.opts.onClose === 'function') st.opts.onClose();
    }
  };
  w.RewardModal = api;
})(window, document);
