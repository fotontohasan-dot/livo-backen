// public/js/db-live-launcher.js
// DB Live Casino — launch from any game card / lobby button, loading overlay,
// error toasts, telling the server the player is back, and balance refresh on return.
//
// Hooks (no inline script, CSP-safe; loaded from views/partials/head.ejs):
//   <a href="/games/launch/db-live/<lobby|type-2001|table-B01>">   lobby & home game cards
//   <button data-db-live-launch="lobby|type-2001|table-B01">      any custom button
// Return path: DB Live sends players back to /games?from=db-live (DB_LIVE_RETURN_URL).
(function () {
  'use strict';
  var LAUNCH_PREFIX = '/games/launch/db-live/';
  var FLAG = 'dbLiveLaunched';
  var busy = false;
  var script = document.currentScript;
  var AUTH = !!(script && script.getAttribute('data-auth') === '1');

  function csrf() {
    var m = document.querySelector('meta[name="csrf-token"]');
    return m ? m.getAttribute('content') : '';
  }
  function lang() { return (document.documentElement.getAttribute('lang') || 'en').slice(0, 2); }
  function t(en, bn) { return lang() === 'bn' ? bn : en; }
  function isMobile() { return /Mobi|Android|iPhone|iPad/i.test(navigator.userAgent); }
  function loggedIn() { return AUTH; }
  function idemKey() {
    var a = new Uint8Array(12);
    (window.crypto || window.msCrypto).getRandomValues(a);
    return 'web-' + Array.prototype.map.call(a, function (b) { return ('0' + b.toString(16)).slice(-2); }).join('');
  }
  function setFlag(on) { try { on ? sessionStorage.setItem(FLAG, '1') : sessionStorage.removeItem(FLAG); } catch (e) { /* private mode */ } }
  function hasFlag() { try { return sessionStorage.getItem(FLAG) === '1'; } catch (e) { return false; } }

  // ---------- overlay ----------
  var overlay = null;
  function showOverlay(text) {
    if (!overlay) {
      overlay = document.createElement('div');
      overlay.setAttribute('role', 'status');
      overlay.setAttribute('aria-live', 'polite');
      var s = overlay.style;
      s.position = 'fixed'; s.inset = '0'; s.zIndex = '99999'; s.display = 'flex';
      s.flexDirection = 'column'; s.alignItems = 'center'; s.justifyContent = 'center'; s.gap = '14px';
      s.background = 'rgba(8,10,20,0.82)'; s.color = '#fff'; s.fontSize = '15px'; s.fontWeight = '600';
      var spin = document.createElement('div');
      var ss = spin.style;
      ss.width = '44px'; ss.height = '44px'; ss.borderRadius = '50%';
      ss.border = '4px solid rgba(255,255,255,0.25)'; ss.borderTopColor = '#f5c518';
      if (spin.animate) spin.animate([{ transform: 'rotate(0deg)' }, { transform: 'rotate(360deg)' }], { duration: 800, iterations: Infinity });
      var label = document.createElement('div');
      label.className = 'db-live-overlay-text';
      overlay.appendChild(spin); overlay.appendChild(label);
      document.body.appendChild(overlay);
    }
    overlay.querySelector('.db-live-overlay-text').textContent = text;
    overlay.style.display = 'flex';
  }
  function hideOverlay() { if (overlay) overlay.style.display = 'none'; }

  // ---------- toast ----------
  function toast(msg, kind) {
    var el = document.createElement('div');
    el.setAttribute('role', 'alert');
    el.textContent = msg;
    var s = el.style;
    s.position = 'fixed'; s.left = '50%'; s.bottom = '84px'; s.transform = 'translateX(-50%)';
    s.zIndex = '100000'; s.maxWidth = '90vw'; s.padding = '12px 18px'; s.borderRadius = '10px';
    s.fontSize = '14px'; s.fontWeight = '600'; s.color = '#fff'; s.boxShadow = '0 6px 24px rgba(0,0,0,.35)';
    s.background = kind === 'ok' ? '#15803d' : '#b91c1c';
    document.body.appendChild(el);
    setTimeout(function () { el.style.transition = 'opacity .3s'; el.style.opacity = '0'; }, 3500);
    setTimeout(function () { if (el.parentNode) el.parentNode.removeChild(el); }, 3900);
  }

  // ---------- balance ----------
  function refreshBalance() {
    if (!loggedIn()) return Promise.resolve();
    return fetch('/coins/balance', { headers: { Accept: 'application/json' }, credentials: 'same-origin' })
      .then(function (r) { return r.json(); })
      .then(function (d) {
        if (!d || !d.success || d.coins == null) return;
        var shown = Number(d.coins).toLocaleString(lang() === 'bn' ? 'bn-BD' : 'en-US');
        document.querySelectorAll('.js-balance').forEach(function (el) { el.textContent = shown; });
      })
      .catch(function () { /* keep the old figure */ });
  }

  function post(path, body) {
    return fetch('/api/live-casino' + path, {
      method: 'POST',
      credentials: 'same-origin',
      headers: { 'Content-Type': 'application/json', Accept: 'application/json', 'X-CSRF-Token': csrf(), 'Idempotency-Key': idemKey() },
      body: JSON.stringify(body || {})
    }).then(function (r) {
      if (r.redirected && /\/login/.test(r.url)) return { status: 401, body: {} };
      return r.json().then(function (j) { return { status: r.status, body: j }; }, function () { return { status: r.status, body: {} }; });
    });
  }

  // ---------- back from the game (transfer wallet) ----------
  // Page load only reports "the player is back"; the server decides whether money may move now
  // (services/gameBalanceReturn.js). What stays in the game is shown with a "return now" button.
  function arrived() {
    if (!loggedIn()) return Promise.resolve();
    return post('/arrived').then(function (res) {
      var b = res.body || {};
      if (res.status !== 200) return;
      if (b.state === 'done' || b.state === 'idle' || b.state === 'returned') setFlag(false);
      if (b.state === 'returned') toast(t('Live casino balance returned to your wallet', 'লাইভ ক্যাসিনোর ব্যালেন্স আপনার ওয়ালেটে ফেরত এসেছে'), 'ok');
      if (window.GameReturnBar) window.GameReturnBar.show('db-live', b, sweep);
    }).catch(function () { /* reported again on the next page */ }).then(refreshBalance);
  }

  // ---------- "return now" button ----------
  function sweep() {
    if (!loggedIn()) return Promise.resolve();
    return post('/sweep').then(function (res) {
      var b = res.body || {};
      if (window.GameReturnBar) window.GameReturnBar.hide('db-live');
      if (res.status === 200 && b.transfer && b.transfer.status === 'success') {
        setFlag(false);
        if (b.swept > 0) toast(t('Live casino balance returned to your wallet', 'লাইভ ক্যাসিনোর ব্যালেন্স আপনার ওয়ালেটে ফেরত এসেছে'), 'ok');
      } else if (res.status === 200 && !b.transfer) {
        setFlag(false);                                   // nothing to bring back
      } else if (res.status === 202) {
        toast(t('Returning your live casino balance — this can take up to a minute.', 'লাইভ ক্যাসিনোর ব্যালেন্স ফেরত আসছে — এক মিনিট পর্যন্ত লাগতে পারে।'), 'ok');
      } else if (b.transfer && b.transfer.note) {
        toast(b.transfer.note);                           // e.g. 97788 bonus turnover not completed
      } else if (b.error && res.status !== 401) {
        toast(b.error);
      }
    }).catch(function () { /* retried on the next visit */ }).then(refreshBalance);
  }

  // top-level navigation (the provider page refuses to be framed); overridable for tests
  function navigate(url) { (window.__dbLiveNavigate || function (u) { window.location.assign(u); })(url); }

  // ---------- launch ----------
  function launch(gameId) {
    if (busy) return;
    if (!loggedIn()) { window.location.href = '/login'; return; }
    busy = true;
    var body = { device: isMobile() ? 'mobile' : 'pc' };
    if (gameId && gameId.indexOf('type-') === 0) body.gameTypeId = gameId.slice(5);
    else if (gameId && gameId.indexOf('table-') === 0) body.tableId = gameId.slice(6);
    showOverlay(t('Opening live casino…', 'লাইভ ক্যাসিনো খোলা হচ্ছে…'));

    post('/launch', body).then(function (res) {
      if (res.status === 401) { window.location.href = '/login'; return; }
      if (res.body && res.body.success && res.body.url) {
        setFlag(res.body.walletMode !== 'single');
        navigate(res.body.url);
        return; // overlay stays until navigation
      }
      busy = false;
      hideOverlay();
      var b = res.body || {};
      if (b.transfer && b.transfer.status === 'refunded') refreshBalance();
      toast(b.error || t('Could not open the game. Please try again.', 'গেম খোলা যায়নি। আবার চেষ্টা করুন।'));
    }).catch(function () {
      busy = false;
      hideOverlay();
      toast(t('Network error. Please check your connection.', 'নেটওয়ার্ক সমস্যা। ইন্টারনেট সংযোগ দেখুন।'));
    });
  }

  document.addEventListener('click', function (e) {
    var el = e.target && e.target.closest ? e.target.closest('a[href^="' + LAUNCH_PREFIX + '"], [data-db-live-launch]') : null;
    if (!el || el.getAttribute('aria-disabled') === 'true') return;
    if (e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey) return;
    e.preventDefault();
    var id = el.hasAttribute('data-db-live-launch')
      ? el.getAttribute('data-db-live-launch')
      : decodeURIComponent(el.getAttribute('href').slice(LAUNCH_PREFIX.length).split(/[?#]/)[0]);
    launch(id || 'lobby');
  });

  // ---------- return from game / lobby & wallet visits ----------
  function onArrive() {
    var params = new URLSearchParams(window.location.search);
    var returning = params.get('from') === 'db-live';
    // any page of our site (except the launch route itself) means the player has left the game
    var walletOrLobby = !/^\/games\/launch\//.test(window.location.pathname);
    if (returning) {
      params.delete('from');
      var qs = params.toString();
      history.replaceState(null, '', window.location.pathname + (qs ? '?' + qs : '') + window.location.hash);
    }
    if (returning || (walletOrLobby && hasFlag())) arrived();
  }

  // bfcache: coming "back" from the provider page restores this page without reloading
  window.addEventListener('pageshow', function (e) {
    if (e.persisted) { busy = false; hideOverlay(); if (hasFlag()) arrived(); else refreshBalance(); }
  });

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', onArrive);
  else onArrive();

  window.DbLiveLauncher = { launch: launch, sweep: sweep, arrived: arrived, refreshBalance: refreshBalance };
})();
