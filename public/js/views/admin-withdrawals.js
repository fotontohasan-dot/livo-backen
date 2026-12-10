// views/admin/withdrawals.ejs-এর ক্লায়েন্ট কোড (পুরোনো /admin/withdrawals/legacy-disabled পেজ)।
// নিশ্চিতকরণ/TXN/কারণ ডিজাইন সিস্টেমের মডালে (AdminUI.ask), লেখা দুই ভাষায় (AdminUI.t)।

function T(k, v) { return window.AdminUI ? window.AdminUI.t(k, v) : k; }
function toast(m, ty) { if (window.AdminUI) window.AdminUI.toast(m, ty || 'success'); }

async function approveWithdrawal(id) {
  if (!window.AdminUI) return;
  const txn = await window.AdminUI.ask({ title: T('ajs_wd_approve_title'), tone: 'success', confirmLabel: T('ajs_approve'),
    details: [{ label: 'ID', value: '#' + id }],
    input: { label: T('ajs_wd_txn_label'), value: 'TXN' + Date.now().toString().slice(-8), required: true } });
  if (txn === null) return;
  try {
    const res = await fetch('/admin/api/withdrawals/' + id + '/approve', {
      method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ txn })
    });
    const data = await res.json();
    if (data.success) { toast(T('ajs_wd_approved')); setTimeout(function () { location.reload(); }, 700); }
    else toast(data.error || T('ajs_problem'), 'error');
  } catch (e) { toast(T('ajs_server_error'), 'error'); }
}
async function rejectWithdrawal(id) {
  if (!window.AdminUI) return;
  const reason = await window.AdminUI.ask({ title: T('ajs_wd_reject_title'), danger: true, confirmLabel: T('ajs_reject'),
    details: [{ label: 'ID', value: '#' + id }], input: { label: T('ajs_reason'), required: true } });
  if (reason === null) return;
  try {
    const res = await fetch('/admin/api/withdrawals/' + id + '/reject', {
      method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ reason })
    });
    const data = await res.json();
    if (data.success) { toast(T('ajs_wd_rejected')); setTimeout(function () { location.reload(); }, 700); }
    else toast(data.error || T('ajs_problem'), 'error');
  } catch (e) { toast(T('ajs_server_error'), 'error'); }
}

// সারি রানটাইমে স্ট্রিং জোড়া দিয়ে বানানো হয়, তাই ডেলিগেশন।
// Approve আর Reject আলাদা অ্যাট্রিবিউট — একটাই "action" অ্যাট্রিবিউট হলে
// মানের একটা টাইপো নীরবে ভুল দিকে নিয়ে যেত, আর এখানে ভুল মানে টাকা।
// approveWithdrawal() নিজের prompt()/confirm() নিজেই করে; সেটা অপরিবর্তিত।
document.addEventListener('click', function (e) {
  if (!e.target || !e.target.closest) return;
  var ap = e.target.closest('[data-withdrawal-approve]');
  if (ap) { approveWithdrawal(Number(ap.getAttribute('data-withdrawal-approve'))); return; }
  var rj = e.target.closest('[data-withdrawal-reject]');
  if (rj) rejectWithdrawal(Number(rj.getAttribute('data-withdrawal-reject')));
});
