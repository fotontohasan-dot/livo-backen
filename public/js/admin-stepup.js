// public/js/admin-stepup.js
// সার্ভার 403 + STEP_UP_REQUIRED দিলে 2FA কোড চেয়ে একই অনুরোধ আবার পাঠায় (middleware/requireRecentAdmin2FA.js)।
(function () {
  'use strict';
  var prev = window.fetch;
  function T(k) { return window.AdminUI.t(k); }
  window.fetch = function (input, init) {
    return prev.call(window, input, init).then(function (res) {
      if (res.status !== 403 || typeof input !== 'string' || !window.AdminUI) return res;
      return res.clone().json().catch(function () { return null; }).then(function (body) {
        if (!body || body.code !== 'STEP_UP_REQUIRED') return res;
        return window.AdminUI.ask({ title: T('ajs_stepup_title'), message: T('ajs_stepup_text'), confirmLabel: T('ajs_stepup_ok'),
          input: { label: T('ajs_stepup_code'), required: true } }).then(function (code) {
          if (code === null) return res;
          return prev.call(window, '/admin/2fa/confirm', { method: 'POST', credentials: 'same-origin',
            headers: { 'Content-Type': 'application/json', Accept: 'application/json' }, body: JSON.stringify({ twofa_code: code }) })
            .then(function (r) { return r.ok ? prev.call(window, input, init) : r; });
        });
      });
    });
  };
})();
