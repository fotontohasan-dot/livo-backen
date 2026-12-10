// views/admin/audit-logs.ejs-এর ক্লায়েন্ট কোড।
// আগে টেমপ্লেটের ভেতরে ইনলাইন ব্লক ছিল; docs/CSP.md ধাপ ৩ অনুযায়ী বাইরে
// আনা হয়েছে যাতে CSP-র script-src থেকে unsafe-inline সরানো যায়।
// এই ব্লকে কোনো সার্ভার-সাইড মান ছিল না, তাই ফাইলটা স্ট্যাটিক।

function escHtml(s) {
  return String(s == null ? '' : s)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}
var AUDIT_L = {};
try { AUDIT_L = JSON.parse((document.getElementById('audit-i18n') || {}).textContent || '{}'); } catch (e) { AUDIT_L = {}; }
// বিস্তারিত মডাল — ডিজাইন সিস্টেমের ui-modal + ui-kv; কোনো ইনলাইন স্টাইল নেই।
async function openLogDetail(id) {
  const body = document.getElementById('auditLogModalBody');
  body.textContent = AUDIT_L.loading || '';
  if (window.AdminUI) window.AdminUI.open('auditLogModalOverlay');
  try {
    const res = await fetch('/admin/audit-logs/' + id + '.json', { credentials: 'same-origin' });
    if (!res.ok) throw new Error('not found');
    const log = await res.json();
    // log-এর মান admin-লেখা ফ্রি-টেক্সট হতে পারে — সব escHtml দিয়ে (stored XSS ঠেকাতে)।
    const row = (label, value) => '<div class="ui-kv__item"><dt>' + escHtml(label) + '</dt><dd>' + (value == null || value === '' ? '—' : escHtml(String(value))) + '</dd></div>';
    body.innerHTML =
      '<dl class="ui-kv ui-kv--2">' +
      row('ID', '#' + log.id) +
      row('Time', new Date(log.created_at).toLocaleString()) +
      row('Actor Type', (log.actor_type || '').toUpperCase()) +
      row('Actor', log.actor_username) +
      row('Action', log.action) +
      row('Category', log.category) +
      row('Status', (log.status || '').toUpperCase()) +
      row('Risk Level', (log.risk_level || '').toUpperCase()) +
      row('IP Address', log.ip_address) +
      row('Device', log.device_name) +
      row('Browser', log.browser) +
      row('OS', log.os) +
      row('Location', log.location) +
      row('Request ID', log.request_id) +
      '</dl><h3 class="ui-card__title u-mt-4">' + escHtml(AUDIT_L.details || '') + '</h3><pre class="ui-code">' + escHtml(JSON.stringify(log.details || {}, null, 2)) + '</pre>';
  } catch (e) {
    body.innerHTML = '<p class="u-danger">' + escHtml(AUDIT_L.failed || '') + '</p>';
  }
}
function closeLogDetail() {
  if (window.AdminUI) window.AdminUI.close('auditLogModalOverlay');
}

// লগ সারি রানটাইমে বানানো হয় — ডেলিগেশন (docs/CSP.md ধাপ ২)।
document.addEventListener('click', function (e) {
  if (!e.target || !e.target.closest) return;
  var row = e.target.closest('[data-log-detail]');
  if (row) { openLogDetail(Number(row.getAttribute('data-log-detail'))); return; }
  if (e.target.closest('[data-log-close]')) closeLogDetail();
});
