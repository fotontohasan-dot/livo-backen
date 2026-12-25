var LANG_EN = (document.documentElement || {}).lang === 'en'; // সাইটের ভাষা (views/partials/head.ejs)
// views/profile/rewards.ejs-এর ক্লায়েন্ট কোড।
// আগে টেমপ্লেটের ভেতরে ইনলাইন ব্লক ছিল; docs/CSP.md ধাপ ৩ অনুযায়ী বাইরে
// আনা হয়েছে যাতে CSP-র script-src থেকে unsafe-inline সরানো যায়।
// এই ব্লকে কোনো সার্ভার-সাইড মান ছিল না, তাই ফাইলটা স্ট্যাটিক।

// ==================== চারটা ঘর: ঘরে চাপলে ভেতরের পুরস্কার, পিছনে গেলে আবার ঘর ====================
(function () {
  const home = document.querySelector('[data-rw-home]');
  if (!home) return;
  const title = document.querySelector('[data-rw-title]');
  const cats = document.querySelectorAll('[data-rw-cat]');
  let opened = false;
  function show() {
    const id = location.hash.slice(1);
    let hit = false;
    cats.forEach(function (c) { c.hidden = c.id !== id; if (!c.hidden) hit = true; });
    home.hidden = hit;
    if (title) title.hidden = hit;
    window.scrollTo(0, 0);
  }
  document.addEventListener('click', function (e) {
    if (e.target.closest('[data-rw-open]')) { opened = true; return; }
    if (e.target.closest('[data-rw-back]')) {
      e.preventDefault();
      if (opened) { opened = false; history.back(); } else { history.replaceState(null, '', location.pathname); show(); }
      return;
    }
    const copy = e.target.closest('[data-rw-copy]');
    if (copy && navigator.clipboard) {
      navigator.clipboard.writeText(copy.getAttribute('data-rw-copy')).then(function () {
        const icon = copy.querySelector('i');
        icon.className = 'fas fa-check';
        setTimeout(function () { icon.className = 'fas fa-copy'; }, 1500);
      }).catch(function () {});
    }
  });
  const bar = home.querySelector('[data-pct]');
  if (bar) bar.style.width = bar.getAttribute('data-pct') + '%';
  window.addEventListener('hashchange', show);
  show();
})();

(function () {
  // Broken reward artwork falls back to its accessible text symbol (CSP-safe).
  document.addEventListener('error', function (event) {
    const image = event.target;
    if (image && image.tagName === 'IMG' && image.hasAttribute('data-fb')) {
      image.replaceWith(document.createTextNode(image.getAttribute('data-fb')));
    }
  }, true);

  // ==================== টার্নওভার প্রোগ্রেস বার — ১ থেকে টার্গেট পর্যন্ত অ্যানিমেট ====================
  const fill = document.getElementById('turnoverProgressFill');
  const pctLabel = document.getElementById('turnoverProgressPct');
  if (fill && pctLabel) {
    const target = Math.max(1, parseInt(fill.getAttribute('data-target'), 10) || 1);
    requestAnimationFrame(function () { fill.style.width = target + '%'; });
    let cur = 1;
    const step = setInterval(function () {
      cur++;
      if (cur >= target) { cur = target; clearInterval(step); }
      pctLabel.textContent = cur;
    }, Math.max(8, Math.floor(600 / target)));
  }

  // ==================== সোনার ডিম + রেড কার্ড — লাইভ স্ট্যাটাস ====================
  const eggStatusEl = document.getElementById('goldenEggStatus');
  const eggBtn = document.getElementById('goldenEggBtn');
  const eggGrid = document.getElementById('goldenEggGrid');
  const eggResult = document.getElementById('goldenEggResult');
  const redStatusEl = document.getElementById('redCardStatus');
  const redBtn = document.getElementById('redCardBtn');

  // ক্লেইম-যোগ্য হলে লাল ডট + স্পন্দিত বোতাম; ক্লেইম/লক হলে ধূসর (শুধু দেখানো)
  function highlight(btn, dotId, claimable) {
    const dot = document.getElementById(dotId);
    if (dot) dot.hidden = !claimable;
    btn.classList.toggle('rw-claim', claimable);
    btn.classList.toggle('rw-gray', !claimable);
  }

  function applyStatus(status) {
    if (!status) return;
    highlight(eggBtn, 'goldenEggDot', !status.goldenEgg.claimed && !status.goldenEgg.locked);
    highlight(redBtn, 'redCardDot', !status.redPacket.claimed && !status.redPacket.locked);
    if (status.goldenEgg.claimed) {
      eggStatusEl.textContent = (LANG_EN ? 'Already claimed today ✅' : 'আজকেরটা নেওয়া হয়ে গেছে ✅');
      eggBtn.disabled = true; eggBtn.textContent = (LANG_EN ? 'Claimed' : 'নেওয়া হয়েছে');
    } else if (status.goldenEgg.locked) {
      eggStatusEl.textContent = (LANG_EN ? '🔒 Make a deposit today to unlock' : '🔒 আনলক করতে আজ একটি ডিপোজিট করুন');
      eggBtn.disabled = true; eggBtn.textContent = (LANG_EN ? 'Make a deposit today to unlock' : 'আনলক করতে আজ একটি ডিপোজিট করুন'); eggBtn.classList.add('rw-locked-txt');
    } else {
      eggStatusEl.textContent = (LANG_EN ? 'Tap the egg to win taka' : 'ডিমে টোকা দিয়ে টাকা জিতুন');
      eggBtn.disabled = false; eggBtn.textContent = (LANG_EN ? 'Break the egg' : 'ডিম ভাঙুন'); eggBtn.classList.remove('rw-locked-txt');
    }

    if (status.redPacket.claimed) {
      redStatusEl.textContent = (LANG_EN ? 'Already claimed today ✅' : 'আজকেরটা নেওয়া হয়ে গেছে ✅');
      redBtn.disabled = true; redBtn.textContent = (LANG_EN ? 'Claimed' : 'নেওয়া হয়েছে');
    } else if (status.redPacket.locked) {
      redStatusEl.textContent = (LANG_EN ? '🔒 Deposit today, then you can open it' : '🔒 আজ ডিপোজিট করুন, তারপর খুলতে পারবেন');
      redBtn.disabled = true; redBtn.textContent = (LANG_EN ? 'Make a deposit today to unlock' : 'আনলক করতে আজ একটি ডিপোজিট করুন'); redBtn.classList.add('rw-locked-txt');
    } else {
      redStatusEl.textContent = (LANG_EN ? 'Open the daily red packet' : 'দৈনিক লাল প্যাকেট খুলুন');
      redBtn.disabled = false; redBtn.textContent = (LANG_EN ? 'Open' : 'খুলুন'); redBtn.classList.remove('rw-locked-txt');
    }
  }

  fetch('/profile/daily-rewards/status')
    .then(function (r) { return r.json(); })
    .then(function (d) { if (d.ok) applyStatus(d.status); })
    .catch(function () {
      eggStatusEl.textContent = (LANG_EN ? 'Could not load' : 'লোড করা যায়নি');
      redStatusEl.textContent = (LANG_EN ? 'Could not load' : 'লোড করা যায়নি');
    });

  // ডিম ভাঙা — ৯টি UI সেল; সার্ভারের বিদ্যমান ০–৭ index mapping অপরিবর্তিত
  eggBtn.addEventListener('click', function () {
    if (eggGrid.style.display === 'grid') return;
    eggGrid.style.display = 'grid';
    eggGrid.innerHTML = '';
    for (let i = 0; i < 9; i++) {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'egg-cell';
      b.setAttribute('aria-label', 'Egg ' + (i + 1));
      const eggImg = document.createElement('img');
      eggImg.src = '/img/rewards/egg.webp';
      eggImg.alt = '';
      eggImg.loading = 'lazy';
      eggImg.setAttribute('data-fb', '🥚');
      eggImg.draggable = false;
      b.appendChild(eggImg);
      b.addEventListener('click', function () {
        Array.from(eggGrid.children).forEach(function (c) { c.disabled = true; });
        fetch('/profile/daily-rewards/golden-egg/claim', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ pickedIndex: Math.min(i, 7) })
        })
          .then(function (r) { return r.json(); })
          .then(function (res) {
            eggResult.style.display = 'block';
            if (res.ok) {
              eggResult.textContent = (LANG_EN ? '🎉 You won ' : '🎉 আপনি ') + res.amount + (LANG_EN ? ' taka!' : ' টাকা জিতেছেন!');
              eggBtn.disabled = true; eggBtn.textContent = (LANG_EN ? 'Claimed' : 'নেওয়া হয়েছে'); highlight(eggBtn, 'goldenEggDot', false);
              eggStatusEl.textContent = (LANG_EN ? 'Already claimed today ✅' : 'আজকেরটা নেওয়া হয়ে গেছে ✅');
            } else {
              eggResult.textContent = res.message || (LANG_EN ? 'Something went wrong.' : 'সমস্যা হয়েছে।');
            }
            eggGrid.style.display = 'none';
          })
          .catch(function () {
            eggResult.style.display = 'block';
            eggResult.textContent = (LANG_EN ? 'Server error.' : 'সার্ভার ত্রুটি।');
            eggGrid.style.display = 'none';
          });
      });
      eggGrid.appendChild(b);
    }
  });

  // রেড কার্ড খোলা
  redBtn.addEventListener('click', function () {
    redBtn.disabled = true;
    fetch('/profile/daily-rewards/red-packet/claim', { method: 'POST' })
      .then(function (r) { return r.json(); })
      .then(function (res) {
        if (res.ok) {
          redStatusEl.textContent = (LANG_EN ? '🎉 You won ' : '🎉 আপনি ') + res.amount + (LANG_EN ? ' taka!' : ' টাকা জিতেছেন!');
          redBtn.textContent = (LANG_EN ? 'Claimed' : 'নেওয়া হয়েছে'); highlight(redBtn, 'redCardDot', false);
        } else {
          redStatusEl.textContent = res.message || (LANG_EN ? 'Something went wrong.' : 'সমস্যা হয়েছে।');
          redBtn.disabled = false;
        }
      })
      .catch(function () {
        redStatusEl.textContent = (LANG_EN ? 'Server error.' : 'সার্ভার ত্রুটি।');
        redBtn.disabled = false;
      });
  });
})();
