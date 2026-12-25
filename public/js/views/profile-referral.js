var LANG_EN = (document.documentElement || {}).lang === 'en'; // সাইটের ভাষা (views/partials/head.ejs)
// views/profile/referral.ejs-এর ক্লায়েন্ট কোড।
// docs/CSP.md ধাপ ৩: আগে ইনলাইন ব্লক ছিল আর সার্ভার-সাইড মান সরাসরি
// JS স্ট্রিং-এর ভেতরে ইনজেক্ট হত। EJS-এর আউটপুট ট্যাগ HTML-এস্কেপ করে, যা
// JS কনটেক্সটের জন্য সঠিক নয়। এখন মানগুলো JSON ডেটা ব্লক থেকে আসে —
// JSON.parse বাদে আর কোনো ব্যাখ্যা লাগে না।

(function(){
  var cfg = {};
  var el = document.getElementById('profile-referralConfig');
  if (el) { try { cfg = JSON.parse(el.textContent) || {}; } catch (e) { cfg = {}; } }

  function copyCode() {
    const link = cfg.link || (cfg.baseUrl + '/register?ref=' + encodeURIComponent(cfg.referralCode));
    navigator.clipboard.writeText(link).then(() => { if (window.Bet420UI) window.Bet420UI.notify((LANG_EN ? 'Link copied!' : 'লিংক কপি হয়েছে!'), 'success'); });
  }
  function shareLink() {
    const link = cfg.link || (cfg.baseUrl + '/register?ref=' + encodeURIComponent(cfg.referralCode));
    if (navigator.share) {
      navigator.share({ title: LANG_EN ? 'Join BET420' : 'BET420-তে যোগ দিন', text: LANG_EN ? 'Register with my referral link!' : 'আমার রেফারেল লিংক দিয়ে রেজিস্টার করুন!', url: link });
    } else {
      navigator.clipboard.writeText(link).then(() => { if (window.Bet420UI) window.Bet420UI.notify((LANG_EN ? 'Link copied!' : 'লিংক কপি হয়েছে!'), 'success'); });
    }
  }

  document.addEventListener('DOMContentLoaded', function () {
    var actions = { copy: copyCode, share: shareLink };
    document.querySelectorAll('[data-referral-action]').forEach(function (btn) {
      var fn = actions[btn.getAttribute('data-referral-action')];
      if (fn) btn.addEventListener('click', fn);
    });
  });
})();
