/* Reward flows inside RewardModal. Uses the existing claim/status APIs only; amounts come from server replies. */
(function (w, d) {
  'use strict';
  var IMG = '/img/rewards/';
  function img(name, cls) { var fallback = name === 'egg' ? '🥚' : (name === 'packet' ? '🧧' : ''); return '<img class="' + cls + '" src="' + IMG + name + '.webp" alt="" data-fb="' + fallback + '" draggable="false">'; }
  // কার্ডের ছবি না এলে আগের ইমোজিতে ফিরে যাওয়া (ইনলাইন onerror নয়; CSP)
  d.addEventListener('error', function (e) {
    var t = e.target;
    if (t && t.tagName === 'IMG' && t.hasAttribute('data-fb')) t.replaceWith(d.createTextNode(t.getAttribute('data-fb')));
  }, true);
  var RM = w.RewardModal; if (!RM) return;
  var L = {};
  var cfg = d.getElementById('rm-labels');
  if (cfg) { try { L = JSON.parse(cfg.textContent) || {}; } catch (e) { L = {}; } }
  RM.setLabels({ close: L.rm_close, claim: L.rm_claim, h: L.rm_hours, m: L.rm_minutes, s: L.rm_seconds, canClaimAgain: L.rm_can_claim_again });
  var num = RM.formatNumber;
  function tx(k, vars) {
    var s = L[k] || k;
    for (var v in (vars || {})) s = s.replace('{' + v + '}', vars[v]);
    return s;
  }
  function getJSON(url) {
    return fetch(url, { credentials: 'same-origin', headers: { Accept: 'application/json' } }).then(function (r) { return r.json(); });
  }
  function post(url, body) {
    var o = { method: 'POST', credentials: 'same-origin', headers: { Accept: 'application/json' } };
    if (body) { o.headers['Content-Type'] = 'application/json'; o.body = JSON.stringify(body); }
    return fetch(url, o).then(function (r) { return r.json(); });
  }
  function resetSeconds() { return getJSON('/profile/api/reward-reset').then(function (j) { return j && j.ok ? j.secondsLeft : null; }); }
  function syncCountdown(api) { return resetSeconds().then(function (s) { if (s != null) api.setCountdown(s); }); }
  function won(amount) { return tx('rm_won', { amount: num(amount) }); }

  // Deposit-required floating sheet (display only; link goes to the existing deposit page)
  function lockSheet(api) {
    var art = d.querySelector('.rm-art'); if (!art || d.querySelector('.rm-sheet')) return;
    var el = d.createElement('div'); el.className = 'rm-sheet';
    el.innerHTML = '<div class="rm-sheet-top"><span>' + tx('rm_locked_deposit') + '</span><a class="rm-sheet-go" href="/payment/deposit">' + tx('rm_deposit_now') + '</a></div><div class="rm-sheet-slider"><i></i></div><div class="rm-sheet-scale"><span>0</span></div>';
    art.parentNode.insertBefore(el, art.nextSibling);
  }

  // ---------- Red packet / Golden egg ----------
  function openDaily(kind) {
    var isEgg = kind === 'egg';
    var key = isEgg ? 'goldenEgg' : 'redPacket';
    var busy = false;
    function refresh(api) {
      api.setBody(tx('rm_loading'));
      getJSON('/profile/daily-rewards/status').then(function (j) {
        if (!j || !j.ok) { api.setBody(tx('rm_error')); return; }
        var st = j.status[key];
        api.setBody(tx(isEgg ? 'rm_egg_desc' : 'rm_red_desc'));
        if (st.claimed) {
          api.setBody(tx('rm_claimed'));
          api.setClaim(false, '', tx('rm_claimed')); api.setClaimVisible(true);
          if (isEgg) api.setArt('<div class="rm-big-n">\u2705</div>');
          syncCountdown(api);
        } else if (st.locked) {
          api.setClaim(false, tx('rm_locked_deposit'), tx('rm_locked_deposit')); api.setClaimVisible(true); lockSheet(api);
        } else if (isEgg) {
          api.setClaimVisible(false); buildEggs(api);
        } else {
          api.setClaimVisible(true); api.setClaim(true, '', tx('rm_red_open'));
        }
      }).catch(function () { api.setBody(tx('rm_error')); });
    }
    function buildEggs(api) {
      var g = d.createElement('div'); g.className = 'rm-eggs rm-eggs9';
      for (var i = 0; i < 9; i++) (function (idx) {
        var b = d.createElement('button'); b.type = 'button'; b.className = 'rm-egg'; b.innerHTML = img('egg', 'rm-egg-img');
        b.setAttribute('aria-label', String(idx + 1));
        b.addEventListener('click', function () {
          if (busy) return; busy = true;
          Array.prototype.forEach.call(g.children, function (c) { c.disabled = true; });
          b.classList.add('rm-crack');
          post('/profile/daily-rewards/golden-egg/claim', { pickedIndex: Math.min(idx, 7) }).then(function (res) {
            if (res && res.ok) { api.setArt('<div class="rm-big-n">\uD83C\uDF89 \u09F3' + num(res.amount) + '</div>'); api.setBody(won(res.amount)); syncCountdown(api); }
            else { api.setBody((res && res.message) || tx('rm_server_error')); }
          }).catch(function () { api.setBody(tx('rm_server_error')); }).then(function () { busy = false; });
        });
        g.appendChild(b);
      })(i);
      api.setArt(img('pot', 'rm-pot')); api.setArtMode && api.setArtMode('eggs'); var art = d.querySelector('.rm-art'); if (art) art.appendChild(g);
    }
    RM.open({
      title: tx(isEgg ? 'rm_egg_title' : 'rm_red_title'), theme: isEgg ? 'gold' : 'red',
      onZero: refresh, onResync: function (api) { refresh(api); },
      onClaim: function (api) {
        if (isEgg || busy) return; busy = true; api.setClaim(false, '', tx('rm_red_open'));
        post('/profile/daily-rewards/red-packet/claim').then(function (res) {
          if (res && res.ok) {
            api.setArt('<div class="rm-pkt rm-opened">' + img('packet-hero', 'rm-pkt-img rm-pkt-hero') + '</div><div class="rm-big-n">\u09F3' + num(res.amount) + '</div>');
            api.setBody(won(res.amount)); api.setClaim(false, '', tx('rm_claimed')); syncCountdown(api);
          } else { api.setBody((res && res.message) || tx('rm_server_error')); api.setClaim(true, '', tx('rm_red_open')); }
        }).catch(function () { api.setBody(tx('rm_server_error')); api.setClaim(true, '', tx('rm_red_open')); })
          .then(function () { busy = false; });
      }
    });
    RM.setArt(isEgg ? img('egg', 'rm-egg-img rm-egg-hero') : '<div class="rm-pkt">' + img('packet-hero', 'rm-pkt-img rm-pkt-hero') + '</div>');
    refresh(RM);
  }

  // ---------- Lucky wheel ----------
  function openWheel() {
    var canvas, ctx, prizes = [], rot = 0, spinning = false, goBtn, resEl;
    var reduce = w.matchMedia && w.matchMedia('(prefers-reduced-motion: reduce)').matches;
    function draw() {
      var n = prizes.length, arc = 2 * Math.PI / n, cx = 115, cy = 115, r = 115;
      ctx.clearRect(0, 0, 230, 230);
      for (var i = 0; i < n; i++) {
        var a = rot + i * arc;
        ctx.beginPath(); ctx.moveTo(cx, cy); ctx.arc(cx, cy, r, a, a + arc); ctx.closePath();
        ctx.fillStyle = i % 2 ? '#ffe9b8' : '#fff6e0'; ctx.fill(); ctx.strokeStyle = 'rgba(180,120,20,.4)'; ctx.stroke();
        ctx.save(); ctx.translate(cx, cy); ctx.rotate(a + arc / 2); ctx.textAlign = 'right'; ctx.fillStyle = '#7a3e00';
        var p = Number(prizes[i]);
        ctx.font = 'bold ' + (p > 0 ? 18 : 10) + 'px "Noto Sans Bengali","Hind Siliguri",sans-serif';
        ctx.fillText(p > 0 ? '\u09F3' + num(p) : tx('rm_try_again'), r - 10, 6);
        ctx.restore();
      }
    }
    function setState(api, st) {
      if (st.canSpin) { goBtn.disabled = false; api.setBody(tx('rm_wheel_left', { n: num(1) })); api.setClaimVisible(false); }
      else {
        goBtn.disabled = true;
        if (st.locked) { api.setBody(tx('rm_wheel_left', { n: num(0) })); api.setClaim(false, tx('rm_locked_deposit'), tx('rm_claim')); api.setClaimVisible(true); }
        else { api.setBody(tx('rm_wheel_done')); api.setClaimVisible(false); syncCountdown(api); }
      }
    }
    function load(api) {
      getJSON('/profile/api/wheel-status').then(function (j) {
        if (!j || !j.ok || !j.segments || !j.segments.length) { api.setBody(tx('rm_error')); return; }
        prizes = j.segments; draw(); setState(api, j);
      }).catch(function () { api.setBody(tx('rm_error')); });
    }
    RM.open({ title: tx('rm_wheel_title'), theme: 'gold', onZero: load, onResync: load });
    RM.setArt('<div class="rm-wheel"><canvas width="230" height="230"></canvas><button type="button" class="rm-go" disabled>GO</button></div>');
    var host = d.querySelector('.rm-wheel'); canvas = host.querySelector('canvas'); ctx = canvas.getContext('2d'); goBtn = host.querySelector('.rm-go');
    resEl = d.createElement('div'); resEl.className = 'rm-result'; host.parentNode.appendChild(resEl);
    RM.setBody(tx('rm_wheel_desc'));
    goBtn.addEventListener('click', function () {
      if (spinning || goBtn.disabled) return; spinning = true; goBtn.disabled = true; resEl.textContent = '';
      post('/profile/wheel/spin').then(function (data) {
        if (!data || !data.success) { resEl.textContent = (data && data.message) || tx('rm_server_error'); spinning = false; load(RM); return; }
        var n = prizes.length, arc = 2 * Math.PI / n;
        var target = 2 * Math.PI * 5 + (1.5 * Math.PI - data.index * arc - arc / 2);
        var start = rot, t0 = performance.now(), dur = reduce ? 1 : 4000;
        (function step(now) {
          var t = Math.min((now - t0) / dur, 1);
          rot = start + target * (1 - Math.pow(1 - t, 3)); draw();
          if (t < 1) return requestAnimationFrame(step);
          getJSON('/profile/wheel/result').then(function (r) {
            if (r && r.success) resEl.textContent = Number(r.prize) > 0 ? won(r.prize) : tx('rm_try_again');
            else resEl.textContent = (r && r.message) || tx('rm_error');
          }).catch(function () { resEl.textContent = tx('rm_error'); }).then(function () { spinning = false; load(RM); });
        })(t0);
      }).catch(function () { resEl.textContent = tx('rm_server_error'); spinning = false; load(RM); });
    });
    load(RM);
  }

  // ---------- Daily turnover tiers ----------
  function openDaily2() {
    var busy = false;
    function load(api, fresh, afterClaim) {
      getJSON('/profile/api/daily-turnover' + (fresh ? '?fresh=1' : '')).then(function (j) {
        if (!j || !j.ok) { api.setBody(tx('rm_error')); return; }
        if (j.nextTier) {
          var left = Math.max(0, j.nextTier.min - j.turnover);
          api.setBody(tx('rm_daily_progress', { done: num(j.turnover), left: num(left) }) + '\n' + tx('rm_daily_next', { min: num(j.nextTier.min), bonus: num(j.nextTier.bonus) }));
          api.setProgress({ current: j.turnover, total: j.nextTier.min });
        } else { api.setBody(tx('rm_daily_top')); api.setProgress({ current: 1, total: 1 }); }
        var reason = '';
        if (j.claimed) api.setClaim(false, '\u09F3' + num(j.claimedAmount), tx('rm_claimed'));
        else if (!j.depositOk) { reason = tx('rm_reason_deposit'); api.setClaim(false, reason, tx('rm_claim')); }
        else if (j.currentTier) api.setClaim(true, '', tx('rm_claim'));
        else { reason = tx('rm_daily_not_yet'); api.setClaim(false, reason, tx('rm_claim')); }
        if (afterClaim && !j.claimed) api.setNote(reason || tx('rm_claim_rejected')); // সার্ভার নাকচ করলে কারণ দেখাও
        syncCountdown(api);
      }).catch(function () { api.setBody(tx('rm_error')); });
    }
    RM.open({
      title: tx('rm_daily_title'), onZero: load, onResync: load,
      onClaim: function (api) {
        if (busy) return; busy = true; api.setClaim(false, '', tx('rm_claim'));
        // existing claim endpoint (redirects with a flash); the amount shown comes from the server status afterwards
        fetch('/profile/rewards/claim', { method: 'POST', credentials: 'same-origin' }).catch(function () {})
          .then(function () { busy = false; load(api, true, true); });
      }
    });
    RM.setArt(img('star', 'rm-star-img'));
    load(RM);
  }

  // ---------- VIP progress ----------
  function openVip() {
    RM.open({ title: tx('rm_vip_title'), theme: 'gold' });
    RM.setArt('<div class="rm-big-n">\uD83D\uDC51</div>'); RM.setClaimVisible(false); RM.setBody(tx('rm_loading'));
    getJSON('/profile/api/vip-progress').then(function (j) {
      if (!j || !j.success) { RM.setBody(tx('rm_error')); return; }
      var t = tx('rm_vip_turnover', { n: num(j.totalTurnover) });
      if (j.isMax) { RM.setBody(t + '\n' + tx('rm_vip_max')); RM.setProgress({ current: 1, total: 1 }); }
      else {
        RM.setBody(t + '\n' + tx('rm_vip_to_next', { n: num(j.toNext) }));
        RM.setProgress({ current: Number(j.totalTurnover), total: Number(j.totalTurnover) + Number(j.toNext) });
      }
    }).catch(function () { RM.setBody(tx('rm_error')); });
  }

  var MAP = { wheel: openWheel, egg: function () { openDaily('egg'); }, red: function () { openDaily('red'); }, daily: openDaily2, vip: openVip };
  d.addEventListener('click', function (e) {
    var el = e.target.closest && e.target.closest('[data-reward-modal]');
    if (!el) return;
    if (el.getAttribute('data-login') === '1') { w.location.href = '/login'; return; }
    var f = MAP[el.getAttribute('data-reward-modal')]; if (f) { e.preventDefault(); f(); }
  });

  // ---------- Card badges + small countdown (promotions page) ----------
  var KEYS = { wheel: 'luckyWheel', egg: 'goldenEgg', red: 'redPacket' };
  var left = null, tick = null;
  function paintCd() {
    var nodes = d.querySelectorAll('[data-rf-cd]');
    if (left == null) return;
    var t = Math.max(0, left), h = Math.floor(t / 3600), m = Math.floor(t % 3600 / 60), s = t % 60;
    var p = RM.formatPadded;
    var txt = tx('rm_next_reward') + ' ' + p(h) + ':' + p(m) + ':' + p(s);
    for (var i = 0; i < nodes.length; i++) nodes[i].textContent = txt;
  }
  function refreshCards() {
    if (!d.querySelector('[data-reward-modal]') || d.hidden) return;
    getJSON('/profile/reward-badges').then(function (j) {
      if (!j || !j.ok) return;
      Object.keys(KEYS).forEach(function (k) {
        var dot = d.querySelector('[data-rf-dot="' + k + '"]'); if (dot) dot.hidden = !(j.items[KEYS[k]] > 0);
      });
    }).catch(function () {});
    resetSeconds().then(function (s) { if (s != null) { left = s; paintCd(); } });
  }
  if (d.querySelector('[data-rf-cd]') || d.querySelector('[data-rf-dot]')) {
    refreshCards();
    tick = setInterval(function () { if (d.hidden) return; if (left != null) { left -= 1; if (left <= 0) { left = null; refreshCards(); } else paintCd(); } }, 1000);
    d.addEventListener('visibilitychange', function () { if (!d.hidden) refreshCards(); });
    setInterval(refreshCards, 30000);
  }
})(window, document);
