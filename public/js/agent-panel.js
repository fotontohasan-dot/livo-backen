// public/js/agent-panel.js — এজেন্ট প্যানেলের ⋮ মেনু (ড্রয়ার) আর লিংক কপি।
// CSP-তে ইনলাইন স্ক্রিপ্ট নিষিদ্ধ, তাই আলাদা ফাইল (views/agent/partials-shell.ejs)।
(function () {
  'use strict';
  var drawer = document.getElementById('agDrawer');
  var scrim = document.querySelector('.ag-scrim');
  var opener = document.querySelector('[data-ag-drawer-open]');

  function setOpen(open) {
    if (!drawer) return;
    drawer.classList.toggle('is-open', open);
    drawer.setAttribute('aria-hidden', open ? 'false' : 'true');
    if (open) drawer.removeAttribute('inert'); else drawer.setAttribute('inert', '');
    if (scrim) {
      if (open) { scrim.hidden = false; requestAnimationFrame(function () { scrim.classList.add('is-open'); }); }
      else { scrim.classList.remove('is-open'); setTimeout(function () { if (!drawer.classList.contains('is-open')) scrim.hidden = true; }, 200); }
    }
    document.body.classList.toggle('ag-lock', open);
    if (opener) opener.setAttribute('aria-expanded', open ? 'true' : 'false');
    if (open) {
      var first = drawer.querySelector('.ag-navlink.is-active') || drawer.querySelector('a, button');
      if (first) setTimeout(function () { first.focus(); }, 30);
    } else if (opener) {
      opener.focus();
    }
  }

  document.addEventListener('click', function (e) {
    var t = e.target;
    if (!(t instanceof Element)) return;
    if (t.closest('[data-ag-drawer-open]')) { setOpen(true); return; }
    if (t.closest('[data-ag-drawer-close]')) { setOpen(false); return; }

    var copyBtn = t.closest('[data-ag-copy]');
    if (copyBtn) {
      var src = document.getElementById(copyBtn.getAttribute('data-ag-copy'));
      if (!src) return;
      var text = src.textContent.trim();
      var label = copyBtn.querySelector('span');
      var done = function () {
        if (!label) return;
        var old = label.textContent;
        label.textContent = copyBtn.getAttribute('data-ag-copied') || old;
        setTimeout(function () { label.textContent = old; }, 1600);
      };
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(text).then(done, function () {});
      } else {
        var r = document.createRange(); r.selectNodeContents(src);
        var sel = window.getSelection(); sel.removeAllRanges(); sel.addRange(r);
        try { document.execCommand('copy'); done(); } catch (err) { /* হাতে কপি করা যাবে */ }
      }
    }
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && drawer && drawer.classList.contains('is-open')) setOpen(false);
  });
})();
