// views/admin/games.ejs-এর আচরণ। আগে একটা ইনলাইন <script> ব্লক আর ১১টা
// ইনলাইন onclick/onchange/onsubmit হ্যান্ডলার ছিল।
//
// সবচেয়ে ভঙ্গুর অংশটা ছিল এডিট বাটন: প্রতিটা গেমের সাতটা ফিল্ড `','` দিয়ে
// জোড়া দিয়ে একটা স্ট্রিং বানিয়ে `onclick="openEdit('...')"`-এর ভেতরে বসানো
// হত। গেমের নামে একটা apostrophe থাকলেই আর্গুমেন্ট তালিকা ভেঙে যেত (esc()
// HTML-escape করে, JS-string-escape নয়)। এখন গেমের ডেটা একটা
// <script type="application/json"> ব্লকে যায় আর বাটন শুধু id বহন করে।
//
// docs/CSP.md, ধাপ ২।

(function () {
  'use strict';

  var gamesById = {};

  function readJsonBlock(id) {
    var el = document.getElementById(id);
    if (!el) return null;
    try {
      return JSON.parse(el.textContent);
    } catch (e) {
      return null;
    }
  }

  function setValue(id, value) {
    var el = document.getElementById(id);
    if (el) el.value = value == null ? '' : value;
  }

  // লেখা ইউজারের ভাষায় — লেআউটের #admin-js-i18n (AdminUI.t)
  function T(k, v) { return window.AdminUI ? window.AdminUI.t(k, v) : k; }
  function openEdit(game) {
    if (!game) return;
    var title = document.getElementById('editTitle');
    if (title) title.textContent = T('ajs_game_edit', { name: game.name || '' });
    var form = document.getElementById('editForm');
    if (form) form.action = '/admin/games/' + encodeURIComponent(game.id) + '/edit';
    setValue('e_name', game.name);
    setValue('e_slug', game.slug);
    setValue('e_emoji', game.emoji);
    setValue('e_category', game.category);
    setValue('e_provider', game.provider);
    setValue('e_badge', game.badge);
    if (window.AdminUI) window.AdminUI.open('editModal');
  }

  function toggleAll(cb) {
    document.querySelectorAll('.row-check').forEach(function (c) { c.checked = cb.checked; });
  }

  function setBulk(action) {
    var checked = document.querySelectorAll('.row-check:checked');
    if (!checked.length) { if (window.AdminUI) window.AdminUI.toast(T('ajs_games_none'), 'warning'); return; }
    if (!window.AdminUI) return;
    var on = action === 'activate';
    window.AdminUI.confirm({
      title: T(on ? 'ajs_games_activate_title' : 'ajs_games_deactivate_title'), message: T('ajs_games_bulk_msg'),
      danger: !on, tone: on ? 'success' : 'danger', confirmLabel: T(on ? 'ajs_activate' : 'ajs_deactivate'),
      details: [{ label: T('ajs_count'), value: String(checked.length), amount: true }]
    }).then(function (ok) {
      if (!ok) return;
      document.getElementById('bulkAction').value = action;
      document.getElementById('bulkForm').submit();
    });
  }

  function init() {
    (readJsonBlock('gamesData') || []).forEach(function (g) {
      if (g && g.id != null) gamesById[String(g.id)] = g;
    });

    // মডাল খোলা/বন্ধ, data-auto-submit ও data-confirm এখন
    // public/js/admin-ui-hooks.js সামলায় (admin-layout থেকে লোড হয়)।
    // এখানে আবার বাঁধলে হ্যান্ডলার দুবার চলত।

    // এডিট — id থেকে ডেটা লুকআপ
    document.querySelectorAll('[data-edit-game]').forEach(function (btn) {
      btn.addEventListener('click', function () {
        openEdit(gamesById[btn.getAttribute('data-edit-game')]);
      });
    });

    // বাল্ক সক্রিয়/নিষ্ক্রিয়
    document.querySelectorAll('[data-bulk-action]').forEach(function (btn) {
      btn.addEventListener('click', function () {
        setBulk(btn.getAttribute('data-bulk-action'));
      });
    });

    // সব নির্বাচন
    document.querySelectorAll('[data-toggle-all]').forEach(function (cb) {
      cb.addEventListener('change', function () { toggleAll(cb); });
    });

    // অনেক ছবি/zip একসাথে — নাম দেখে সার্ভার নিজে গেম মেলায়; ফলাফলের তালিকা দেখায়
    var BULK_REASON = {
      unmatched: 'ajs_bulk_unmatched', ambiguous: 'ajs_bulk_ambiguous', duplicate: 'ajs_bulk_duplicate',
      not_image: 'ajs_bulk_not_image', too_big: 'ajs_bulk_too_big', error: 'ajs_bulk_error'
    };
    var bulkGo = document.getElementById('bulkThumbGo');
    var bulkFiles = document.getElementById('bulkThumbFiles');
    var bulkOut = document.getElementById('bulkThumbResult');
    function line(text, cls) {
      var p = document.createElement('p');
      p.textContent = text;
      if (cls) p.className = cls;
      bulkOut.appendChild(p);
    }
    if (bulkGo && bulkFiles && bulkOut) bulkGo.addEventListener('click', function () {
      var list = bulkFiles.files;
      if (!list || !list.length) { line(T('ajs_bulk_pick'), 'u-warning'); return; }
      var fd = new FormData();
      for (var i = 0; i < list.length; i++) fd.append('images', list[i]);
      var prov = document.getElementById('bulkThumbProvider');
      fd.append('provider', prov ? prov.value : '');
      bulkGo.disabled = true;
      bulkOut.textContent = '';
      line(T('ajs_thumb_uploading'));
      fetch('/admin/games/thumbnails/bulk', { method: 'POST', body: fd, credentials: 'same-origin' })
        .then(function (r) { return r.json().then(function (d) { return { ok: r.ok, d: d }; }, function () { return { ok: false, d: {} }; }); })
        .then(function (res) {
          bulkOut.textContent = '';
          if (!res.ok) { line((res.d && res.d.error) || T('ajs_upload_failed'), 'u-danger'); return; }
          line(T('ajs_bulk_summary', { ok: res.d.ok, total: res.d.total }), 'font-semibold u-text-1');
          (res.d.results || []).forEach(function (r) {
            if (r.status === 'ok') line('✅ ' + r.file + ' → ' + r.game, 'u-success');
            else line('❌ ' + r.file + ' — ' + T(BULK_REASON[r.status] || 'ajs_bulk_error') + (r.game ? ' (' + r.game + ')' : ''), 'u-danger');
          });
        })
        .catch(function () { bulkOut.textContent = ''; line(T('ajs_upload_failed'), 'u-danger'); })
        .then(function () { bulkGo.disabled = false; });
    });

    // গেমের ছবি আপলোড — বোতাম চাপলে ফাইল বাছাই, তারপর fetch (CSRF হেডার csrf-inject.js বসায়)
    var fileInput = document.getElementById('thumbFile');
    var targetId = null;
    document.querySelectorAll('[data-thumb-upload]').forEach(function (btn) {
      btn.addEventListener('click', function () {
        if (!fileInput) return;
        targetId = btn.getAttribute('data-thumb-upload');
        fileInput.value = '';
        fileInput.click();
      });
    });
    if (fileInput) fileInput.addEventListener('change', function () {
      var file = fileInput.files && fileInput.files[0];
      var id = targetId;
      if (!file || !id) return;
      var toast = function (m, k) { if (window.AdminUI) window.AdminUI.toast(m, k); };
      toast(T('ajs_thumb_uploading'), 'info');
      var fd = new FormData();
      fd.append('image', file);
      fetch('/admin/games/' + encodeURIComponent(id) + '/thumbnail', { method: 'POST', body: fd, credentials: 'same-origin' })
        .then(function (r) { return r.json().then(function (d) { return { ok: r.ok, d: d }; }, function () { return { ok: false, d: {} }; }); })
        .then(function (res) {
          if (!res.ok || !res.d || !res.d.url) { toast((res.d && res.d.error) || T('ajs_upload_failed'), 'error'); return; }
          var cur = document.querySelector('[data-thumb-img="' + id + '"]');
          if (cur) {
            var img = document.createElement('img');
            img.src = res.d.url; img.alt = ''; img.setAttribute('data-thumb-img', id);
            img.className = 'adg-thumb';
            cur.parentNode.replaceChild(img, cur);
          }
          toast(T('ajs_thumb_done'), 'success');
        })
        .catch(function () { toast(T('ajs_upload_failed'), 'error'); });
    });

  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
