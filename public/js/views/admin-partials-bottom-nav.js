// views/admin/partials/bottom-nav.ejs-এর ক্লায়েন্ট কোড।
//
// • "মেনু" → পুরো সাইডবার ড্রয়ার (openMobileSidebar — admin-partials-admin-layout.js)
// • রিয়েল-টাইম অ্যালার্ট: socket-এর admin_alert / new_message এলে টোস্ট, ছোট বিপ,
//   আর 'admin:alert' ইভেন্ট — শেল সেটা শুনে লাইভ ব্যাজ ও ঘণ্টা হালনাগাদ করে।
//   socket না পৌঁছালে শেল নিজেই ৩০ সেকেন্ড পরপর সংখ্যা আনে।
// লাইভ ব্যাজ আঁকা ও সক্রিয় বোতাম ঠিক করা এখন শেলের/সার্ভারের কাজ।

(function () {
  var moreBtn = document.getElementById('adminBnMore');
  if (moreBtn) {
    moreBtn.addEventListener('click', function (e) {
      e.preventDefault();
      if (typeof window.openMobileSidebar === 'function') window.openMobileSidebar();
    });
  }

  var I18N = (window.AdminUI && window.AdminUI.i18n) || {};
  var LABELS = { deposit: I18N.new_deposit, withdraw: I18N.new_withdraw, chat: I18N.new_chat };

  // এক্সটার্নাল ফাইলের উপর নির্ভর না করে ছোট বিপ শব্দ
  function playSound() {
    try {
      var Ctx = window.AudioContext || window.webkitAudioContext;
      if (!Ctx) return;
      var ctx = new Ctx();
      [0, 0.14].forEach(function (delay) {
        var o = ctx.createOscillator();
        var g = ctx.createGain();
        o.type = 'sine';
        o.frequency.value = 920;
        g.gain.setValueAtTime(0.0001, ctx.currentTime + delay);
        g.gain.exponentialRampToValueAtTime(0.18, ctx.currentTime + delay + 0.02);
        g.gain.exponentialRampToValueAtTime(0.0001, ctx.currentTime + delay + 0.28);
        o.connect(g); g.connect(ctx.destination);
        o.start(ctx.currentTime + delay);
        o.stop(ctx.currentTime + delay + 0.3);
      });
      if (navigator.vibrate) navigator.vibrate([120, 60, 120]);
    } catch (e) { /* শব্দ না হলেও টোস্ট দেখায় */ }
  }

  function handleAlert(data) {
    var type = data && data.type;
    // `message` ইউজারের পাঠানো চ্যাট-বার্তা হতে পারে — সম্পূর্ণ অবিশ্বস্ত। AdminUI.toast
    // textContent ব্যবহার করে, তাই এটা কখনো HTML হিসেবে পার্স হয় না।
    var text = (data && data.message) ? String(data.message) : (LABELS[type] || I18N.new_alert || '');
    if (window.AdminUI) window.AdminUI.toast(text, 'info');
    playSound();
    document.dispatchEvent(new CustomEvent('admin:alert', { detail: { type: type } }));
  }

  function connectSocket() {
    if (typeof io === 'undefined' || typeof window.livoSocket !== 'function') return;
    var socket = window.livoSocket();
    if (!socket) return;
    socket.on('connect', function () { socket.emit('join_admin'); });
    socket.on('admin_alert', handleAlert);
    socket.on('new_message', function (data) {
      if (data && !data.isAdmin) handleAlert({ type: 'chat' });
    });
  }
  function loadScript(src, done) {
    var el = document.createElement('script');
    el.src = src;
    el.onload = done;
    document.head.appendChild(el);
  }
  // socket.io ক্লায়েন্ট → তারপর শেয়ার্ড helper (WebSocket-only), তারপর কানেক্ট
  function ensureHelper() {
    if (typeof window.livoSocket === 'function') connectSocket();
    else loadScript('/js/socket-client.js', connectSocket);
  }
  if (typeof io === 'undefined') loadScript('/socket.io/socket.io.js', ensureHelper);
  else ensureHelper();
})();
