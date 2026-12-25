var LANG_EN = (document.documentElement || {}).lang === 'en'; // সাইটের ভাষা (views/partials/head.ejs)
// VIP উপহার কার্ড — ঘষলে (বা বোতামে চাপলে) সার্ভারে claim, তখনই পরিমাণ দেখায় ও টাকা জমা হয়।
// পেজে (/profile/vip) নিজে চালু হয়; প্রোফাইল পপআপে ProfileModal.onContent দিয়ে।
(function (w, d) {
  'use strict';
  var REVEAL_AT = 0.45; // এতটুকু ঘষলে কার্ড খোলে

  function csrf() { var m = d.querySelector('meta[name="csrf-token"]'); return m ? m.getAttribute('content') : ''; }
  function fmt(n) { try { return '৳' + Number(n).toLocaleString(LANG_EN ? 'en-US' : 'bn-BD'); } catch (e) { return '৳' + n; } }

  function paint(canvas, hint) {
    var r = canvas.getBoundingClientRect();
    var dpr = Math.min(w.devicePixelRatio || 1, 2);
    canvas.width = Math.max(1, Math.round(r.width * dpr));
    canvas.height = Math.max(1, Math.round(r.height * dpr));
    var c = canvas.getContext('2d');
    var g = c.createLinearGradient(0, 0, canvas.width, canvas.height);
    g.addColorStop(0, '#f6d365'); g.addColorStop(0.5, '#d4a017'); g.addColorStop(1, '#f6d365');
    c.fillStyle = g; c.fillRect(0, 0, canvas.width, canvas.height);
    c.fillStyle = 'rgba(0,0,0,.08)';
    for (var i = 0; i < 40; i++) c.fillRect(Math.random() * canvas.width, Math.random() * canvas.height, 3 * dpr, 3 * dpr);
    c.fillStyle = '#5b3a00'; c.font = '800 ' + Math.round(16 * dpr) + 'px sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle';
    c.fillText('🎁 ' + (hint || ''), canvas.width / 2, canvas.height / 2 - 8 * dpr);
    return { c: c, dpr: dpr };
  }

  function erasedShare(canvas, ctx) {
    try {
      var data = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
      var clear = 0; var total = 0;
      for (var i = 3; i < data.length; i += 64) { total++; if (data[i] === 0) clear++; }
      return total ? clear / total : 0;
    } catch (e) { return 0; }
  }

  function setup(card, wrap) {
    if (card.getAttribute('data-vsc-init')) return;
    card.setAttribute('data-vsc-init', '1');
    var canvas = card.querySelector('.vsc-cover');
    var btn = card.querySelector('.vsc-open');
    if (!canvas) return;
    var hint = wrap.getAttribute('data-vsc-hint') || '';
    var p = paint(canvas, hint);
    var ctx = p.c; var drawing = false; var moves = 0; var done = false;

    function claim() {
      if (done) return; done = true;
      card.classList.add('vsc-busy');
      fetch('/profile/vip/scratch/' + encodeURIComponent(card.getAttribute('data-vsc-id')), {
        method: 'POST', credentials: 'same-origin',
        headers: { 'Accept': 'application/json', 'Content-Type': 'application/json', 'X-CSRF-Token': csrf() }, body: '{}'
      }).then(function (r) { return r.json().catch(function () { return {}; }).then(function (j) { return { ok: r.ok, j: j }; }); })
        .then(function (res) {
          card.classList.remove('vsc-busy');
          if (!res.ok || !res.j.success) throw new Error('claim');
          card.querySelector('.vsc-amt').textContent = fmt(res.j.amount);
          var lbl = card.querySelector('.vsc-lbl');
          if (lbl && wrap.getAttribute('data-vsc-won')) lbl.textContent = lbl.textContent.replace(/—.*$/, '— ' + wrap.getAttribute('data-vsc-won'));
          card.classList.add('vsc-revealed', 'vsc-done');
          setTimeout(function () { if (canvas.parentNode) canvas.parentNode.removeChild(canvas); if (btn && btn.parentNode) btn.parentNode.removeChild(btn); }, 700);
        })
        .catch(function () {
          done = false; card.classList.remove('vsc-busy');
          ctx.globalCompositeOperation = 'source-over'; p = paint(canvas, hint); ctx = p.c;
          if (!card.querySelector('.vsc-err')) {
            var e = d.createElement('div'); e.className = 'vsc-err'; e.textContent = wrap.getAttribute('data-vsc-error') || 'Error';
            card.parentNode.insertBefore(e, card.nextSibling);
          }
        });
    }

    function pos(ev) {
      var r = canvas.getBoundingClientRect();
      return { x: (ev.clientX - r.left) * p.dpr, y: (ev.clientY - r.top) * p.dpr };
    }
    function scratch(ev) {
      if (!drawing || done) return;
      var q = pos(ev);
      ctx.globalCompositeOperation = 'destination-out';
      ctx.beginPath(); ctx.arc(q.x, q.y, 22 * p.dpr, 0, Math.PI * 2); ctx.fill();
      if (++moves % 8 === 0 && erasedShare(canvas, ctx) >= REVEAL_AT) claim();
    }
    canvas.addEventListener('pointerdown', function (ev) { drawing = true; try { canvas.setPointerCapture(ev.pointerId); } catch (e) {} scratch(ev); });
    canvas.addEventListener('pointermove', scratch);
    canvas.addEventListener('pointerup', function () { drawing = false; if (!done && erasedShare(canvas, ctx) >= REVEAL_AT) claim(); });
    canvas.addEventListener('pointercancel', function () { drawing = false; });
    if (btn) btn.addEventListener('click', claim);
  }

  function init(root) {
    var wraps = (root || d).querySelectorAll('.vsc-wrap');
    for (var i = 0; i < wraps.length; i++) {
      var cards = wraps[i].querySelectorAll('.vsc-card[data-vsc-id]:not(.vsc-done)');
      for (var j = 0; j < cards.length; j++) setup(cards[j], wraps[i]);
    }
  }

  w.VipScratch = { init: init };
  if (w.ProfileModal) {
    var prev = w.ProfileModal.onContent;
    w.ProfileModal.onContent = function (body) { if (typeof prev === 'function') prev(body); init(body); };
  }
  if (d.readyState === 'loading') d.addEventListener('DOMContentLoaded', function () { init(d); }); else init(d);
})(window, document);
