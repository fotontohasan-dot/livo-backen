// public/js/db-gaming-return.js
// Panda Sports / DB eSports / DB Slots (transfer wallet): bring the game balance back to the
// main wallet when the player returns.
//   • the provider sends the player to /games?from=<provider>  → sweep that provider
//   • any later lobby / wallet visit after a launch               → sweep all (safety net)
// Loaded from views/partials/head.ejs (no inline script, CSP-safe).
(function () {
  'use strict';
  var PROVIDERS = ['panda-sports', 'db-esports', 'db-slots'];
  var FLAG = 'dbGamingLaunched';
  var script = document.currentScript;
  var AUTH = !!(script && script.getAttribute('data-auth') === '1');
  if (!AUTH) return;

  function csrf() { var m = document.querySelector('meta[name="csrf-token"]'); return m ? m.getAttribute('content') : ''; }
  function lang() { return (document.documentElement.getAttribute('lang') || 'en').slice(0, 2); }
  function t(en, bn) { return lang() === 'bn' ? bn : en; }
  function setFlag(on) { try { on ? sessionStorage.setItem(FLAG, '1') : sessionStorage.removeItem(FLAG); } catch (e) { /* private mode */ } }
  function hasFlag() { try { return sessionStorage.getItem(FLAG) === '1'; } catch (e) { return false; } }

  function toast(msg) {
    var el = document.createElement('div');
    el.setAttribute('role', 'status');
    el.textContent = msg;
    var s = el.style;
    s.position = 'fixed'; s.left = '50%'; s.bottom = '84px'; s.transform = 'translateX(-50%)'; s.zIndex = '100000';
    s.padding = '12px 18px'; s.borderRadius = '10px'; s.fontSize = '14px'; s.fontWeight = '600'; s.color = '#fff'; s.background = '#15803d';
    document.body.appendChild(el);
    setTimeout(function () { if (el.parentNode) el.parentNode.removeChild(el); }, 3800);
  }

  function refreshBalance() {
    return fetch('/coins/balance', { headers: { Accept: 'application/json' }, credentials: 'same-origin' })
      .then(function (r) { return r.json(); })
      .then(function (d) {
        if (!d || !d.success || d.coins == null) return;
        var shown = Number(d.coins).toLocaleString(lang() === 'bn' ? 'bn-BD' : 'en-US');
        document.querySelectorAll('.js-balance').forEach(function (el) { el.textContent = shown; });
      }).catch(function () { /* keep the old figure */ });
  }

  function sweep(provider) {
    return fetch('/api/db-gaming/' + (provider ? encodeURIComponent(provider) + '/' : '') + 'sweep', {
      method: 'POST', credentials: 'same-origin',
      headers: { 'Content-Type': 'application/json', Accept: 'application/json', 'X-CSRF-Token': csrf() },
      body: '{}'
    }).then(function (r) { return r.json().then(function (j) { return { status: r.status, body: j }; }); })
      .then(function (res) {
        var b = res.body || {};
        if (res.status === 200 && b.success) setFlag(false);
        if (b.swept > 0) toast(t('Game balance returned to your wallet', 'গেমের ব্যালেন্স আপনার ওয়ালেটে ফেরত এসেছে'));
        else if (res.status === 202) toast(t('Returning your game balance — this can take up to a minute.', 'গেমের ব্যালেন্স ফেরত আসছে — এক মিনিট পর্যন্ত লাগতে পারে।'));
        return refreshBalance();
      }).catch(function () { /* flag stays: next lobby visit retries */ });
  }

  document.addEventListener('click', function (e) {
    var el = e.target && e.target.closest ? e.target.closest('a[href^="/games/launch/"]') : null;
    if (!el) return;
    var p = el.getAttribute('href').split('/')[3];
    if (PROVIDERS.indexOf(p) !== -1) setFlag(true);
  }, true);

  function onArrive() {
    var params = new URLSearchParams(window.location.search);
    var from = params.get('from');
    var returning = PROVIDERS.indexOf(from) !== -1;
    if (returning) {
      params.delete('from');
      var qs = params.toString();
      history.replaceState(null, '', window.location.pathname + (qs ? '?' + qs : '') + window.location.hash);
      sweep(from);
      return;
    }
    if (hasFlag() && /^\/(games\/?$|payment\/wallet|payment\/withdraw|coins)/.test(window.location.pathname)) sweep(null);
  }

  window.addEventListener('pageshow', function (e) { if (e.persisted && hasFlag()) sweep(null); });
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', onArrive);
  else onArrive();
})();
