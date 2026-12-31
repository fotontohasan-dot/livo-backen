// views/admin/telegram.ejs-এর ক্লায়েন্ট কোড।
// আগে টেমপ্লেটের ভেতরে ইনলাইন ব্লক ছিল; docs/CSP.md ধাপ ৩ অনুযায়ী বাইরে
// আনা হয়েছে যাতে CSP-র script-src থেকে unsafe-inline সরানো যায়।
// এই ব্লকে কোনো সার্ভার-সাইড মান ছিল না, তাই ফাইলটা স্ট্যাটিক।

// লেখা ইউজারের ভাষায় — লেআউটের #admin-js-i18n (AdminUI.t)
function escHtml(v){return String(v==null?'':v).replace(/[&<>"']/g,function(c){return {'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c];});}
function T(k, v) { return window.AdminUI ? window.AdminUI.t(k, v) : k; }
function tgResult(html, ok) {
  document.getElementById('testResult').innerHTML =
    '<div class="px-4 py-3 u-r-card ' + (ok ? 'u-bg-success-soft u-success' : 'u-bg-danger-soft u-danger') + '">' + html + '</div>';
}

async function runTest(sendMessage) {
  tgResult('<span class="bet420-spinner"></span> ' + escHtml(T('ajs_tg_testing')), true);
  try {
    const res = await fetch('/admin/telegram/test', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ send_message: !!sendMessage })
    });
    const data = await res.json();
    if (data.success) {
      tgResult('<i class="fas fa-check-circle"></i> ' + escHtml(T('ajs_tg_ok')) + (data.botUsername ? ' — ' + escHtml(data.botUsername) : '') + (data.messageSent ? ' (' + escHtml(T('ajs_tg_msg_sent')) + ')' : ''), true);
    } else {
      tgResult('<i class="fas fa-circle-exclamation"></i> ' + escHtml(data.error || T('ajs_tg_test_failed')), false);
    }
  } catch (e) {
    tgResult('<i class="fas fa-circle-exclamation"></i> ' + escHtml(T('ajs_request_failed')) + ': ' + escHtml(e.message), false);
  }
}

async function sendTest(category) {
  tgResult('<span class="bet420-spinner"></span> ' + escHtml(T('ajs_tg_sending')), true);
  try {
    const res = await fetch('/admin/telegram/test-notification', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ category: category })
    });
    const data = await res.json();
    tgResult((data.success ? '<i class="fas fa-check-circle"></i> ' + escHtml(data.message) : '<i class="fas fa-circle-exclamation"></i> ' + escHtml(data.error || T('ajs_send_failed'))), !!data.success);
  } catch (e) {
    tgResult('<i class="fas fa-circle-exclamation"></i> ' + escHtml(T('ajs_request_failed')) + ': ' + escHtml(e.message), false);
  }
}

// ক্যাটাগরির সারি রানটাইমে স্ট্রিং জোড়া দিয়ে বানানো হয় — তাই "টেস্ট পাঠান"
// বাটনগুলোর জন্য ডেলিগেশন। আগে key সরাসরি onclick-এর ভেতরে বসত, কোনো
// এস্কেপিং ছাড়াই (docs/CSP.md ধাপ ২)।
document.addEventListener('click', function (e) {
  if (!e.target || !e.target.closest) return;
  var test = e.target.closest('[data-send-test]');
  if (test) { sendTest(test.getAttribute('data-send-test')); return; }
  var run = e.target.closest('[data-run-test]');
  if (run) runTest(run.getAttribute('data-run-test') === 'true');
});
