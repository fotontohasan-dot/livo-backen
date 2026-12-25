var LANG_EN = (document.documentElement || {}).lang === 'en'; // সাইটের ভাষা (views/partials/head.ejs)
// views/extra/invitation.ejs-এর ক্লায়েন্ট কোড।
// docs/CSP.md ধাপ ৩: আগে ইনলাইন ব্লক ছিল আর সার্ভার-সাইড মান সরাসরি
// JS স্ট্রিং-এর ভেতরে ইনজেক্ট হত। EJS-এর আউটপুট ট্যাগ HTML-এস্কেপ করে, যা
// JS কনটেক্সটের জন্য সঠিক নয়। এখন মানগুলো JSON ডেটা ব্লক থেকে আসে —
// JSON.parse বাদে আর কোনো ব্যাখ্যা লাগে না।

(function(){
  var cfg = {};
  var el = document.getElementById('extra-invitationConfig');
  if (el) { try { cfg = JSON.parse(el.textContent) || {}; } catch (e) { cfg = {}; } }

  // কোড একা কোথাও বসাতে হয় না, লিংকেই কাজ হয়; তাই কপিতে বার্তা, কোড ও লিংক একসাথে যায়
  function shareText() {
    return (LANG_EN ? 'Join BET420! My referral code: ' : 'BET420-তে যোগ দিন! আমার রেফারেল কোড: ') + (cfg.referralCode || '') + ' ' + (cfg.referralLink || '');
  }

  // ক্লিপবোর্ড না পেলে (পুরনো ব্রাউজার) লিংকটা সিলেক্ট হয়, যাতে হাতে কপি করা যায়
  function copyRef() {
    var write = navigator.clipboard ? navigator.clipboard.writeText(shareText()) : Promise.reject(new Error('no clipboard'));
    return write.then(function () { alert(cfg.copied); }, function () {
      var link = document.querySelector('[data-ref-link]');
      if (link) window.getSelection().selectAllChildren(link);
    });
  }

  // প্রতিটা প্ল্যাটফর্মের শেয়ার URL বানানো। লিংক ও টেক্সট এখানেই এনকোড করা
  // হয় (jsonScriptSafe দিয়ে সার্ভার থেকে raw মান আসে) — ইনলাইন href নয়,
  // তাই CSP-তে সমস্যা হয় না।
  function wireShareButtons() {
    var link = cfg.referralLink || '';
    if (!link) return;
    var combined = encodeURIComponent(shareText());
    var encLink = encodeURIComponent(link);

    var map = {
      whatsapp:  'https://wa.me/?text=' + combined,
      facebook:  'https://www.facebook.com/sharer/sharer.php?u=' + encLink,
      messenger: 'fb-messenger://share/?link=' + encLink,
      viber:     'viber://forward?text=' + combined,
      imo:       'imo://send?text=' + combined
    };

    document.querySelectorAll('[data-share]').forEach(function (el) {
      var key = el.getAttribute('data-share');
      if (key === 'instagram') {
        el.addEventListener('click', function (e) {
          e.preventDefault();
          copyRef().then(function () { window.location.href = 'instagram://app'; });
        });
        return;
      }
      if (map[key]) el.href = map[key];
    });
  }

  // আগে ইনলাইন onclick ছিল (docs/CSP.md ধাপ ২)।
  document.addEventListener('DOMContentLoaded', function () {
    document.querySelectorAll('[data-copy-ref]').forEach(function (el) {
      el.addEventListener('click', copyRef);
    });
    wireShareButtons();
  });
})();
