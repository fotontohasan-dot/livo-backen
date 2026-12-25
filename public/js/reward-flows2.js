/* Reward flows, part 2: free bet, cashback, weekly/monthly, missions, referral contest, tournaments.
   Read-only status APIs; claims use the existing endpoints. Every amount shown comes from the server reply. */
(function (w, d) {
  'use strict';
  var RM = w.RewardModal; if (!RM) return;
  var L = {};
  var cfg = d.getElementById('rm-labels');
  if (cfg) { try { L = JSON.parse(cfg.textContent) || {}; } catch (e) { L = {}; } }
  var num = RM.formatNumber;
  function tx(k, vars) {
    var s = L[k] || k;
    for (var v in (vars || {})) s = s.replace('{' + v + '}', vars[v]);
    return s;
  }
  function esc(s) { var e = d.createElement('div'); e.textContent = s == null ? '' : String(s); return e.innerHTML; }
  function getJSON(url) {
    return fetch(url, { credentials: 'same-origin', headers: { Accept: 'application/json' } }).then(function (r) { return r.json(); });
  }
  function postForm(url, fields) {
    var o = { method: 'POST', credentials: 'same-origin', headers: { Accept: 'application/json' } };
    if (fields) {
      var parts = [];
      for (var k in fields) parts.push(encodeURIComponent(k) + '=' + encodeURIComponent(fields[k]));
      o.headers['Content-Type'] = 'application/x-www-form-urlencoded';
      o.body = parts.join('&');
    }
    return fetch(url, o).catch(function () {});
  }
  function pill(text) { return '<span class="rm-pill">' + esc(text) + '</span>'; }
  function rows(list) { return '<div class="rm-rows">' + list.join('') + '</div>'; }
  function row(name, right, pct) {
    var bar = pct == null ? '' : '<div class="rm-mini"><i data-w="' + Math.max(0, Math.min(100, pct)) + '"></i></div>';
    return '<div class="rm-row"><div class="rm-row-main"><span class="rm-row-name">' + esc(name) + '</span>' + (right || '') + '</div>' + bar + '</div>';
  }
  function paintMini(api) {
    var bars = d.querySelectorAll('.rm-rows .rm-mini i[data-w]');
    for (var i = 0; i < bars.length; i++) bars[i].style.width = bars[i].getAttribute('data-w') + '%';
  }
  function fail(api, href) {
    api.setBody(tx('rm_error'));
    api.setClaim(false, '', tx('rm_claim'));
    api.setArt(href ? '<a class="rm-old" href="' + esc(href) + '">' + esc(tx('rm_open_old')) + '</a>' : '');
  }
  function pct(a, b) { return b > 0 ? Math.min(100, Math.floor((a / b) * 100)) : 0; }

  // ---------- Free bet ----------
  function openFreebet() {
    var busy = false;
    function load(api, fresh) {
      getJSON('/profile/api/modal/freebet' + (fresh ? '?fresh=1' : '')).then(function (j) {
        if (!j || !j.ok) return fail(api, '/profile/freebet');
        if (!j.active.length) {
          api.setBody(tx('rm_fb_none')); api.setArt(''); api.setClaim(false, tx('rm_nothing_to_claim'), tx('rm_claim'));
          return;
        }
        api.setBody(tx('rm_fb_desc') + '\n' + tx('rm_fb_count', { n: num(j.active.length), amount: num(j.active[0].amount) }));
        api.setArt(rows(j.active.map(function (f) { return row('\u09F3' + num(f.amount), ''); })));
        api.setClaim(true, '', tx('rm_claim'));
      }).catch(function () { fail(api, '/profile/freebet'); });
    }
    RM.open({
      title: tx('rm_fb_title'), theme: 'gold', onResync: function (api) { load(api, true); },
      onClaim: function (api) {
        if (busy) return; busy = true; api.setClaim(false, '', tx('rm_claim'));
        getJSON('/profile/api/modal/freebet?fresh=1').then(function (j) {
          if (!j || !j.ok || !j.active.length) return null;
          return postForm('/profile/freebet/claim/' + encodeURIComponent(j.active[0].id));
        }).then(function () { busy = false; load(api, true); }, function () { busy = false; load(api, true); });
      }
    });
    RM.setClaimVisible(true); RM.setClaim(false, '', tx('rm_claim')); RM.setBody(tx('rm_loading'));
    load(RM);
  }

  // ---------- Cashback ----------
  function openCashback() {
    var busy = false;
    function load(api, fresh) {
      getJSON('/profile/api/modal/cashback' + (fresh ? '?fresh=1' : '')).then(function (j) {
        if (!j || !j.ok) return fail(api, '/profile/cashback');
        api.setBody(tx('rm_cb_desc'));
        api.setArt(rows(j.categories.map(function (c) {
          return row(c.label, c.claimed ? pill(tx('rm_claimed')) : pill('\u09F3' + num(c.amount)));
        })));
        var avail = j.categories.filter(function (c) { return c.available; });
        if (avail.length) api.setClaim(true, '', tx('rm_claim'));
        else api.setClaim(false, tx('rm_cb_none'), tx('rm_claim'));
        api.setCountdown(j.secondsLeft);
      }).catch(function () { fail(api, '/profile/cashback'); });
    }
    RM.open({
      title: tx('rm_cb_title'), theme: 'gold', onZero: function (api) { load(api, true); }, onResync: function (api) { load(api, true); },
      onClaim: function (api) {
        if (busy) return; busy = true; api.setClaim(false, '', tx('rm_claim'));
        getJSON('/profile/api/modal/cashback?fresh=1').then(function (j) {
          var a = j && j.ok ? j.categories.filter(function (c) { return c.available; })[0] : null;
          return a ? postForm('/profile/cashback/claim', { category: a.key }) : null;
        }).then(function () { busy = false; load(api, true); }, function () { busy = false; load(api, true); });
      }
    });
    RM.setClaimVisible(true); RM.setClaim(false, '', tx('rm_claim')); RM.setBody(tx('rm_loading'));
    load(RM);
  }

  // ---------- Weekly / monthly ----------
  function openPeriodic(kind) {
    var weekly = kind === 'weekly', busy = false;
    var old = '/profile/periodic';
    function load(api, fresh) {
      getJSON('/profile/api/modal/periodic' + (fresh ? '?fresh=1' : '')).then(function (j) {
        if (!j || !j.ok) return fail(api, old);
        var s = weekly ? j.weekly : j.monthly;
        var amount = weekly ? s.amount : s.bonus;
        var reason = '';
        if (weekly) {
          api.setBody(tx('rm_wk_desc') + '\n' + tx('rm_wk_amount', { amount: num(s.amount) }));
          api.setArt('<div class="rm-big-n">\u09F3' + esc(num(s.amount)) + '</div>');
        } else {
          api.setBody(tx('rm_mo_desc') + '\n' + (s.nextTier ? tx('rm_mo_progress', { done: num(s.turnover), min: num(s.nextTier.min), bonus: num(s.nextTier.bonus) }) : tx('rm_mo_top')));
          api.setArt(rows([row(tx('rm_mo_bonus', { n: num(s.bonus) }), pill('\u09F3' + num(s.bonus)))]));
          if (s.nextTier) api.setProgress({ current: s.turnover, total: s.nextTier.min }); else api.setProgress({ current: 1, total: 1 });
        }
        if (s.claimed) { api.setClaim(false, '', tx('rm_claimed')); }
        else if (!j.depositOk) { reason = tx('rm_reason_deposit'); api.setClaim(false, reason, tx('rm_claim')); }
        else if (s.available && amount > 0) { api.setClaim(true, '', tx('rm_claim')); }
        else { reason = weekly ? tx('rm_wk_below') : tx('rm_daily_not_yet'); api.setClaim(false, reason, tx('rm_claim')); }
        api.setCountdown(s.secondsLeft);
      }).catch(function () { fail(api, old); });
    }
    RM.open({
      title: tx(weekly ? 'rm_wk_title' : 'rm_mo_title'), theme: 'gold', onZero: function (api) { load(api, true); }, onResync: function (api) { load(api, true); },
      onClaim: function (api) {
        if (busy) return; busy = true; api.setClaim(false, '', tx('rm_claim'));
        postForm('/profile/periodic/' + (weekly ? 'weekly' : 'monthly')).then(function () { busy = false; load(api, true); });
      }
    });
    RM.setClaimVisible(true); RM.setClaim(false, '', tx('rm_claim')); RM.setBody(tx('rm_loading'));
    load(RM);
  }

  // ---------- Missions ----------
  function openMissions() {
    var busy = false;
    function load(api, fresh) {
      getJSON('/profile/api/modal/missions' + (fresh ? '?fresh=1' : '')).then(function (j) {
        if (!j || !j.ok) return fail(api, '/profile/missions');
        var all = [].concat(j.daily, j.weekly, j.special);
        if (!all.length) { api.setBody(tx('rm_ms_none')); api.setArt(''); api.setClaim(false, tx('rm_nothing_to_claim'), tx('rm_claim')); api.setCountdown(j.secondsLeft); return; }
        api.setBody(tx('rm_ms_desc'));
        api.setArt(rows(all.map(function (m) {
          return row(m.title, m.claimed ? pill(tx('rm_claimed')) : pill(tx('rm_ms_reward', { n: num(m.reward) })), pct(m.progress, m.target));
        })));
        setTimeout(function () { paintMini(api); }, 30);
        var ready = all.filter(function (m) { return m.done && !m.claimed; })[0];
        var open = all.filter(function (m) { return !m.done && !m.claimed; }).sort(function (a, b) { return pct(b.progress, b.target) - pct(a.progress, a.target); })[0];
        var focus = ready || open || all[0];
        api.setProgress({ current: focus.progress, total: focus.target });
        if (ready && j.depositOk) api.setClaim(true, '', tx('rm_claim'));
        else if (ready) api.setClaim(false, tx('rm_reason_deposit'), tx('rm_claim'));
        else api.setClaim(false, open ? tx('rm_ms_not_done') : tx('rm_nothing_to_claim'), tx('rm_claim'));
        api.setCountdown(j.secondsLeft);
      }).catch(function () { fail(api, '/profile/missions'); });
    }
    RM.open({
      title: tx('rm_ms_title'), theme: 'gold', onZero: function (api) { load(api, true); }, onResync: function (api) { load(api, true); },
      onClaim: function (api) {
        if (busy) return; busy = true; api.setClaim(false, '', tx('rm_claim'));
        getJSON('/profile/api/modal/missions?fresh=1').then(function (j) {
          var all = j && j.ok ? [].concat(j.daily, j.weekly, j.special) : [];
          var ready = all.filter(function (m) { return m.done && !m.claimed; })[0];
          return ready ? postForm('/profile/missions/claim/' + encodeURIComponent(ready.id)) : null;
        }).then(function () { busy = false; load(api, true); }, function () { busy = false; load(api, true); });
      }
    });
    RM.setClaimVisible(true); RM.setClaim(false, '', tx('rm_claim')); RM.setBody(tx('rm_loading'));
    load(RM);
  }

  // ---------- Referral contest (display only; prizes are paid by the admin) ----------
  function openContest() {
    function load(api, fresh) {
      getJSON('/profile/api/modal/contest' + (fresh ? '?fresh=1' : '')).then(function (j) {
        if (!j || !j.ok) return fail(api, '/profile/contest');
        api.setBody(tx('rm_ct_desc', { month: j.monthName, n: num(j.me.referrals) }) + (j.me.rank ? '\n' + tx('rm_ct_rank', { n: num(j.me.rank) }) : ''));
        api.setArt(j.top.length ? rows(j.top.map(function (l) {
          return row(num(l.rank) + '. ' + l.username + (l.isMe ? ' *' : ''), pill(num(l.referrals)));
        })) : '<div class="rm-empty">' + esc(tx('rm_ct_empty')) + '</div>');
        var best = j.top.length ? Math.max(j.top[0].referrals, j.me.referrals) : j.me.referrals;
        if (best > 0) api.setProgress({ current: j.me.referrals, total: best });
        api.setClaim(false, tx('rm_ct_no_claim'), tx('rm_claim'));
        api.setCountdown(j.secondsLeft);
      }).catch(function () { fail(api, '/profile/contest'); });
    }
    RM.open({ title: tx('rm_ct_title'), theme: 'gold', onZero: function (api) { load(api, true); }, onResync: function (api) { load(api, true); } });
    RM.setClaimVisible(true); RM.setClaim(false, '', tx('rm_claim')); RM.setBody(tx('rm_loading'));
    load(RM);
  }

  // ---------- Tournaments (display only; join/fee logic stays on the detail page) ----------
  function tnRow(t) {
    return '<button type="button" class="rm-row rm-row-btn" data-tn-id="' + esc(t.id) + '"><div class="rm-row-main"><span class="rm-row-name">' + esc(t.name) + '</span>' +
      pill('\u09F3' + num(t.prizePool)) + '</div><div class="rm-mini"><i data-w="' + pct(t.participants, t.max) + '"></i></div></button>';
  }
  function openTournaments() {
    RM.open({ title: tx('rm_tn_title'), theme: 'gold' });
    RM.setClaimVisible(false); RM.setBody(tx('rm_loading'));
    getJSON('/tournaments/api/list').then(function (j) {
      if (!j || !j.ok) return fail(RM, '/tournaments');
      if (!j.items.length) { RM.setBody(tx('rm_tn_none')); RM.setArt(''); return; }
      RM.setBody(tx('rm_tn_detail'));
      RM.setArt('<div class="rm-rows">' + j.items.map(tnRow).join('') + '</div>');
      setTimeout(function () { paintMini(RM); }, 30);
    }).catch(function () { fail(RM, '/tournaments'); });
  }
  function openTournament(id) {
    RM.open({ title: tx('rm_tn_title'), theme: 'gold' });
    RM.setClaimVisible(true); RM.setClaim(false, '', tx('rm_claim')); RM.setBody(tx('rm_loading'));
    getJSON('/tournaments/api/' + encodeURIComponent(id) + '/summary').then(function (j) {
      if (!j || !j.ok) return fail(RM, '/tournaments/' + encodeURIComponent(id));
      var t = j.item;
      RM.setBody(t.name + '\n' + tx('rm_tn_fee', { fee: num(t.entryFee), prize: num(t.prizePool) }) + '\n' + tx('rm_tn_seats', { n: num(t.participants), max: num(t.max) }));
      RM.setArt('<a class="rm-old" href="/tournaments/' + esc(t.id) + '">' + esc(tx('rm_tn_detail')) + '</a>');
      if (t.max > 0) RM.setProgress({ current: t.participants, total: t.max });
      RM.setClaim(false, t.joined ? tx('rm_tn_joined') : tx('rm_tn_join_page'), tx('rm_claim'));
      if (t.secondsLeft != null) RM.setCountdown(t.secondsLeft);
    }).catch(function () { fail(RM, '/tournaments/' + encodeURIComponent(id)); });
  }

  // ---------- Deposit bonuses (rates and cap as in routes/payment.js bonusPercentFor / MAX_BONUS) ----------
  var DEP = { welcome: 100, daily: 50, friday: 80 };
  var DEP_TX = { welcome: ['rm_dep_welcome_title', 'rm_dep_welcome_when'], daily: ['rm_dep_daily_title', 'rm_dep_daily_when'], friday: ['rm_dep_friday_title', 'rm_dep_friday_when'] };
  function openDeposit(kind) {
    RM.open({ title: tx(DEP_TX[kind][0]), theme: 'gold', onClaim: function () { w.location.href = '/payment/deposit'; } });
    var card = d.querySelector('.rm-overlay .rm-card'); if (card) card.classList.add('rm-noimg', 'rm-dep');
    RM.setArt('<div class="rm-dep-hero"><img src="/img/rewards/dep-' + kind + '.webp" alt="" draggable="false">' +
      '<div class="rm-dep-pct">' + esc(num(DEP[kind])) + '%<small>' + esc(tx('rm_dep_bonus')) + '</small></div></div>' +
      rows([row(tx('rm_dep_when'), pill(tx(DEP_TX[kind][1]))), row(tx('rm_dep_max'), pill('\u09F3' + num(15000))), row(tx('rm_dep_turn'), pill(tx('rm_dep_turn_v')))]));
    RM.setBody(tx('rm_dep_how'));
    RM.setClaimVisible(true); RM.setClaim(true, '', tx('rm_dep_go'));
  }

  var MAP = { 'dep-welcome': function () { openDeposit('welcome'); }, 'dep-daily': function () { openDeposit('daily'); }, 'dep-friday': function () { openDeposit('friday'); }, freebet: openFreebet, cashback: openCashback, weekly: function () { openPeriodic('weekly'); }, monthly: function () { openPeriodic('monthly'); }, missions: openMissions, contest: openContest, tournaments: openTournaments };
  d.addEventListener('click', function (e) {
    var tr = e.target.closest && e.target.closest('[data-tn-id]');
    if (tr && RM.isOpen()) { e.preventDefault(); openTournament(tr.getAttribute('data-tn-id')); return; }
    var el = e.target.closest && e.target.closest('[data-rm2]');
    if (!el) return;
    var key = el.getAttribute('data-rm2');
    if (key === 'tournament') { e.preventDefault(); openTournament(el.getAttribute('data-id')); return; }
    if (el.getAttribute('data-login') === '1') { w.location.href = '/login'; return; }
    if (MAP[key]) { e.preventDefault(); MAP[key](); }
  });

  // ---------- Red dots on the cards ----------
  function dot(key, on) { var x = d.querySelector('[data-rf-dot2="' + key + '"]'); if (x) x.hidden = !on; }
  function refreshDots() {
    if (d.hidden || !d.querySelector('[data-rf-dot2]')) return;
    getJSON('/profile/reward-badges').then(function (j) {
      if (!j || !j.ok) return;
      dot('freebet', j.items.freeBet > 0); dot('cashback', j.items.cashback > 0); dot('missions', j.items.missions > 0);
    }).catch(function () {});
    getJSON('/profile/api/modal/periodic').then(function (j) {
      if (!j || !j.ok) return;
      dot('weekly', j.depositOk && j.weekly.available); dot('monthly', j.depositOk && j.monthly.available);
    }).catch(function () {});
  }
  if (d.querySelector('[data-rf-dot2]')) {
    refreshDots(); setInterval(refreshDots, 30000);
    d.addEventListener('visibilitychange', function () { if (!d.hidden) refreshDots(); });
  }
})(window, document);
