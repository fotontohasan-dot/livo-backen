/* back-nav.js — ব্যাক-তীরে ব্রাউজার ইতিহাস অনুসরণ (শুধু UI)।
 * [data-back] এলিমেন্টে ক্লিক করলে:
 *   - রেফারার একই origin-এর হলে, রেফারার বর্তমান পেজ নয়, এবং history.length > 1 হলে history.back()
 *   - নইলে এলিমেন্টের নিজস্ব href (ফলব্যাক) খোলে।
 * JS বন্ধ থাকলে href-ই কাজ করে। মডাল ইতিহাসে এন্ট্রি যোগ করে না। */
(function (root) {
  'use strict';

  function shouldUseHistory(win, doc) {
    var ref = doc.referrer;
    if (!ref) return false;
    var refUrl;
    try { refUrl = new URL(ref, win.location.href); } catch (e) { return false; }
    if (refUrl.origin !== win.location.origin) return false;
    // ফর্ম POST → redirect করে একই পেজে ফিরলে history.back() আবার ফর্মে ফেরায়
    if (refUrl.pathname === win.location.pathname) return false;
    return win.history.length > 1;
  }

  function onClick(e) {
    var el = e.target && e.target.closest ? e.target.closest('[data-back]') : null;
    if (!el) return;
    if (e.defaultPrevented || e.button > 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
    if (shouldUseHistory(window, document)) {
      e.preventDefault();
      window.history.back();
    }
  }

  if (typeof document !== 'undefined') {
    document.addEventListener('click', onClick);
  }

  root.BackNav = { shouldUseHistory: shouldUseHistory };
  if (typeof module !== 'undefined' && module.exports) module.exports = root.BackNav;
})(typeof window !== 'undefined' ? window : this);
