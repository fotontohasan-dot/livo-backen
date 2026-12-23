// public/js/db-gaming-return.js
// Panda Sports / DB eSports / DB Slots (transfer wallet): tell the server the player is back.
//   • the provider sends the player to /games?from=<provider>  → that provider
//   • any later page after a launch                            → every provider
// The server decides whether money may move now (services/gameBalanceReturn.js); what stays in
// the game is shown with a "return now" button.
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

  function post(path, body) {
    return fetch('/api/db-gaming/' + path, {
      method: 'POST', credentials: 'same-origin',
      headers: { 'Content-Type': 'application/json', Accept: 'application/json', 'X-CSRF-Token': csrf() },
      body: JSON.stringify(body || {})
    }).then(function (r) { return r.json().then(function (j) { return { status: r.status, body: j }; }); });
  }

  function arrived(provider) {
    return post('arrived', provider ? { provider: provider } : {}).then(function (res) {
      var list = (res.body && res.body.results) || [];
      if (res.status !== 200) return;
      if (list.every(function (r) { return r.state === 'done' || r.state === 'idle' || r.state === 'returned'; })) setFlag(false);
      list.forEach(function (r) {
        if (r.state === 'returned') toast(t('Game balance returned to your wallet', 'গেমের ব্যালেন্স আপনার ওয়ালেটে ফেরত এসেছে'));
        if (window.GameReturnBar) window.GameReturnBar.show(r.provider, r, function () { sweep(r.provider); });
      });
      return refreshBalance();
    }).catch(function () { /* flag stays: reported again on the next page */ });
  }

  // "return now" button
  function sweep(provider) {
    return post(encodeURIComponent(provider) + '/sweep')
      .then(function (res) {
        var b = res.body || {};
        if (window.GameReturnBar) window.GameReturnBar.hide(provider);
        if (b.error) toast(b.error);
        if (res.status === 200 && b.success) setFlag(false);
        if (b.swept > 0) toast(t('Game balance returned to your wallet', 'গেমের ব্যালেন্স আপনার ওয়ালেটে ফেরত এসেছে'));
        else if (res.status === 202) toast(t('Returning your game balance — this can take up to a minute.', 'গেমের ব্যালেন্স ফেরত আসছে — এক মিনিট পর্যন্ত লাগতে পারে।'));
        return refreshBalance();
      }).catch(function () { /* flag stays */ });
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
      arrived(from);
      return;
    }
    if (hasFlag() && !/^\/games\/launch\//.test(window.location.pathname)) arrived(null);
  }

  window.addEventListener('pageshow', function (e) { if (e.persisted && hasFlag()) arrived(null); });
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', onArrive);
  else onArrive();
})();
