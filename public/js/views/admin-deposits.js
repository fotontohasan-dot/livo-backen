// views/admin/deposits.ejs-এর ক্লায়েন্ট কোড (পুরোনো /admin/deposits/legacy-disabled পেজ)।
// নিশ্চিতকরণ/কারণ ডিজাইন সিস্টেমের মডালে (AdminUI.confirm / AdminUI.ask), লেখা দুই ভাষায় (AdminUI.t)।

function T(k, v) { return window.AdminUI ? window.AdminUI.t(k, v) : k; }
function toast(m, ty) { if (window.AdminUI) window.AdminUI.toast(m, ty || 'success'); }
function rowDetails(btn) {
  var tr = btn.closest('tr');
  var cells = tr ? tr.querySelectorAll('td') : [];
  var out = [];
  if (cells[0]) out.push({ label: T('ajs_user'), value: cells[0].textContent.trim().split('\n')[0] });
  var amt = tr ? tr.querySelector('[data-amount]') : null;
  if (amt) out.push({ label: T('ajs_amount'), value: amt.textContent.trim(), amount: true });
  return out;
}

async function approveDeposit(id, btn) {
  if (!window.AdminUI) return;
  const ok = await window.AdminUI.confirm({ title: T('ajs_dep_approve_title'), message: T('ajs_dep_approve_msg'), tone: 'success',
    confirmLabel: T('ajs_approve'), details: rowDetails(btn) });
  if (!ok) return;
  try {
    const res = await fetch('/admin/api/deposits/' + id + '/approve', { method: 'POST' });
    const data = await res.json();
    if (data.success) { toast(T('ajs_dep_approved')); setTimeout(function () { location.reload(); }, 700); }
    else toast(data.error || T('ajs_problem'), 'error');
  } catch (e) { toast(T('ajs_server_error'), 'error'); }
}
async function rejectDeposit(id, btn) {
  if (!window.AdminUI) return;
  const reason = await window.AdminUI.ask({ title: T('ajs_dep_reject_title'), danger: true, confirmLabel: T('ajs_reject'),
    details: rowDetails(btn), input: { label: T('ajs_reason_optional'), required: false } });
  if (reason === null) return;
  try {
    const res = await fetch('/admin/api/deposits/' + id + '/reject', {
      method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ reason })
    });
    const data = await res.json();
    if (data.success) { toast(T('ajs_dep_rejected')); setTimeout(function () { location.reload(); }, 700); }
    else toast(data.error || T('ajs_problem'), 'error');
  } catch (e) { toast(T('ajs_server_error'), 'error'); }
}

// রানটাইমে বানানো সারি — ডেলিগেশন; approve/reject আলাদা অ্যাট্রিবিউট।
document.addEventListener('click', function (e) {
  if (!e.target || !e.target.closest) return;
  var ap = e.target.closest('[data-deposit-approve]');
  if (ap) { approveDeposit(Number(ap.getAttribute('data-deposit-approve')), ap); return; }
  var rj = e.target.closest('[data-deposit-reject]');
  if (rj) rejectDeposit(Number(rj.getAttribute('data-deposit-reject')), rj);
});
