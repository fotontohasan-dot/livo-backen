// public/js/agent-panel.js — এজেন্ট প্যানেলের লিংক কপি বাটন।
// CSP-তে ইনলাইন স্ক্রিপ্ট নিষিদ্ধ, তাই আলাদা ফাইল (views/agent/partials-shell.ejs)।
(function () {
  'use strict';
  document.addEventListener('click', function (e) {
    var t = e.target;
    if (!(t instanceof Element)) return;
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

})();
