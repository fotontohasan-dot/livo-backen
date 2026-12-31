// views/admin/notification-template-form.ejs-এর ক্লায়েন্ট কোড (দুটো ইনলাইন ব্লক একত্রে)।
// docs/CSP.md ধাপ ৩: টেমপ্লেট id JSON ডেটা ব্লক থেকে আসে।

(function(){
  var cfg = {};
  var el = document.getElementById('admin-notification-template-formConfig');
  if (el) { try { cfg = JSON.parse(el.textContent) || {}; } catch (e) { cfg = {}; } }

  (function() {
        // লেখা ইউজারের ভাষায় — লেআউটের #admin-js-i18n (AdminUI.t)
        const escHtml = (v) => String(v == null ? '' : v).replace(/[&<>"']/g, (c) => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
        const T = (k, v) => (window.AdminUI ? window.AdminUI.t(k, v) : k);
        const tmplId = cfg.templateId;
        const previewBtn = document.getElementById('previewBtn');
        const previewPanel = document.getElementById('previewPanel');
        const previewSubject = document.getElementById('previewSubject');
        const previewBody = document.getElementById('previewBody');

        previewBtn.addEventListener('click', async () => {
          previewBtn.disabled = true;
          try {
            const res = await fetch('/admin/notification-templates/' + tmplId + '/preview', { method: 'POST', headers: {'Content-Type':'application/json'}, body: JSON.stringify({}) });
            const data = await res.json();
            if (!data.success) throw new Error(data.error || T('ajs_preview_failed'));
            previewSubject.textContent = data.subject || '';
            previewBody.textContent = data.body || '';
            previewPanel.classList.remove('hidden');
          } catch (e) {
            if (window.AdminUI) window.AdminUI.toast(T('ajs_preview_failed') + ': ' + e.message, 'error');
          } finally {
            previewBtn.disabled = false;
          }
        });

        const testSendBtn = document.getElementById('testSendBtn');
        const testResult = document.getElementById('testResult');
        testSendBtn.addEventListener('click', async () => {
          const target = document.getElementById('testTarget').value.trim();
          if (!target) { testResult.innerHTML = '<span class="u-danger">' + escHtml(T('ajs_target_required')) + '</span>'; return; }
          testSendBtn.disabled = true;
          testResult.innerHTML = '<span class="u-text-2">' + escHtml(T('ajs_sending')) + '</span>';
          try {
            const res = await fetch('/admin/notification-templates/' + tmplId + '/test-send', { method: 'POST', headers: {'Content-Type':'application/json'}, body: JSON.stringify({ target }) });
            const data = await res.json();
            if (!data.success) throw new Error(data.error || T('ajs_test_send_failed'));
            testResult.innerHTML = '<span class="u-success font-medium">✅ ' + escHtml(data.message || T('ajs_sent')) + (data.simulated ? ' <span class=\'u-warning\'>(' + escHtml(T('ajs_simulated')) + ')</span>' : '') + '</span>';
          } catch (e) {
            testResult.innerHTML = '<span class="u-danger">❌ ' + escHtml(e.message) + '</span>';
          } finally {
            testSendBtn.disabled = false;
          }
        });
      })();

  (function() {
        const channelSelect = document.getElementById('channelSelect');
        const subjectField = document.getElementById('subjectField');
        function toggleSubject() {
          subjectField.style.display = channelSelect.value === 'email' ? '' : 'none';
        }
        channelSelect.addEventListener('change', toggleSubject);
        toggleSubject();
      })();
})();
