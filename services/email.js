const nodemailer = require('nodemailer');
const { integrationCall } = require('../utils/integrationHttp');
const { fetchWithTimeout } = require('../utils/httpClient');

const { resetTokenTtlMinutes } = require('../utils/resetTokenTtl');

// SMTP কনফিগ — যেকোনো SMTP সার্ভার (Gmail, Zoho, Brevo, Mailgun, SendGrid, cPanel মেইল…)। কিছু সেট না থাকলে আগের
// মতোই Gmail (smtp.gmail.com:587, STARTTLS) + EMAIL_USER/EMAIL_PASS। SMTP_HOST, SMTP_PORT (ডিফল্ট 587),
// SMTP_SECURE (465 পোর্টে true; ডিফল্ট পোর্ট দেখে ঠিক হয়), SMTP_USER / SMTP_PASS (না থাকলে EMAIL_USER /
// EMAIL_PASS), MAIL_FROM (না থাকলে SMTP_USER)। খুব দরকার হলে SMTP_TLS_REJECT_UNAUTHORIZED=false।
const SMTP_PORT = Number(process.env.SMTP_PORT) || 587;
const SMTP_SECURE = process.env.SMTP_SECURE !== undefined && process.env.SMTP_SECURE !== ''
  ? String(process.env.SMTP_SECURE).toLowerCase() === 'true'
  : SMTP_PORT === 465;
const SMTP_USER = process.env.SMTP_USER || process.env.EMAIL_USER;
const SMTP_PASS = process.env.SMTP_PASS || process.env.EMAIL_PASS;
const MAIL_FROM_ADDRESS = process.env.MAIL_FROM || SMTP_USER;

const transporter = nodemailer.createTransport({
  host: process.env.SMTP_HOST || 'smtp.gmail.com',
  port: SMTP_PORT,
  secure: SMTP_SECURE,
  requireTLS: !SMTP_SECURE, // 587-এ STARTTLS বাধ্যতামূলক — প্লেইনটেক্সটে পাসওয়ার্ড/লিংক যাবে না
  auth: {
    user: SMTP_USER,
    pass: SMTP_PASS
  },
  tls: {
    // প্রোডাকশনে সবসময় যাচাই; বন্ধ করা যায় শুধু লোকাল পরীক্ষায়
    rejectUnauthorized: process.env.NODE_ENV === 'production' || String(process.env.SMTP_TLS_REJECT_UNAUTHORIZED || 'true').toLowerCase() !== 'false'
  },
  // অনেক হোস্টিং প্রোভাইডার (Render ইত্যাদি) আউটবাউন্ড SMTP পোর্ট ব্লক করে দেয় —
  // timeout ছাড়া nodemailer তখন OS-লেভেল TCP timeout (৬০-১২০+ সেকেন্ড) পর্যন্ত ঝুলে থাকে।
  // এই তিনটা timeout সেট করা থাকলে ব্যর্থ হলে দ্রুত (কয়েক সেকেন্ডে) ব্যর্থ হবে, ঝুলে থাকবে না —
  // যেকোনো caller ভুলবশত এটাকে await করলেও (যেমন register route) পুরো রিকোয়েস্ট দীর্ঘক্ষণ আটকাবে না।
  // ডিফল্ট ৫s (আগে ১০s); EMAIL_TIMEOUT_MS দিয়ে বদলানো যায়। breaker-এর timeout-ও ৫s (BREAKER_EMAIL_TIMEOUT_MS)।
  connectionTimeout: Number(process.env.EMAIL_TIMEOUT_MS) || 5000,
  greetingTimeout: Number(process.env.EMAIL_TIMEOUT_MS) || 5000,
  socketTimeout: Number(process.env.EMAIL_TIMEOUT_MS) || 5000
});

// ==================== Brevo HTTPS API (SMTP পোর্ট লাগে না) ====================
// Render-এর ফ্রি প্ল্যান 25/465/587 পোর্ট আটকে রাখে, তাই SMTP (Gmail বা Brevo SMTP) সেখানে
// কাজ করে না। BREVO_API_KEY (xkeysib-…) সেট থাকলে মেইল HTTPS (443) দিয়ে Brevo-র
// transactional API-তে যায়, SMTP একদমই ব্যবহার হয় না।
//   BREVO_API_KEY — Brevo → SMTP & API → API Keys (xkeysib-… ; SMTP key xsmtpsib-… এখানে চলে না)
//   MAIL_FROM     — Brevo-তে verified sender ঠিকানা (না থাকলে SMTP_USER/EMAIL_USER)
//   MAIL_FROM_NAME — প্রেরকের নাম (ডিফল্ট BET420)
const BREVO_API_URL = 'https://api.brevo.com/v3/smtp/email';

function brevoApiKey() {
  const k = String(process.env.BREVO_API_KEY || '').trim();
  if (k) return k;
  // কেউ API key-টা SMTP_PASS-এ বসিয়ে ফেললেও কাজ করুক
  const p = String(process.env.SMTP_PASS || '').trim();
  return p.startsWith('xkeysib-') ? p : '';
}

function emailTransport() {
  return brevoApiKey() ? 'brevo-api' : 'smtp';
}

function parseFrom(from) {
  const m = /^\s*"?([^"<]*?)"?\s*<([^>]+)>\s*$/.exec(String(from || ''));
  if (m) return { name: m[1].trim() || undefined, email: m[2].trim() };
  return { email: String(from || '').trim() };
}

async function sendViaBrevoApi(mail) {
  const sender = parseFrom(mail.from);
  if (process.env.MAIL_FROM_NAME) sender.name = process.env.MAIL_FROM_NAME;
  if (!sender.email) throw new Error('Brevo: MAIL_FROM (verified sender) সেট নেই');
  const to = (Array.isArray(mail.to) ? mail.to : String(mail.to).split(','))
    .map((e) => String(e).trim()).filter(Boolean).map((email) => ({ email }));

  const timeoutMs = Number(process.env.EMAIL_TIMEOUT_MS) || 10000;
  try {
    // utils/httpClient.js-এর হেল্পার: AbortController টাইমআউট (রিলিজ গেট ৬)
    const res = await fetchWithTimeout(BREVO_API_URL, {
      method: 'POST',
      headers: { 'api-key': brevoApiKey(), 'content-type': 'application/json', accept: 'application/json' },
      body: JSON.stringify({ sender, to, subject: mail.subject, htmlContent: mail.html })
    }, timeoutMs);
    const text = await res.text();
    if (!res.ok) {
      // Brevo-র নিজের বার্তা (যেমন "sender not valid", "Key not found") লগে যায় — কী নয়
      let msg = text;
      try { const j = JSON.parse(text); msg = `${j.code || ''} ${j.message || ''}`.trim(); } catch (_) {}
      const err = new Error(`Brevo API ${res.status}: ${String(msg).slice(0, 300)}`);
      err.code = 'EBREVO';
      err.status = res.status;
      throw err;
    }
    let messageId = null;
    try { messageId = JSON.parse(text).messageId || null; } catch (_) {}
    return { messageId, transport: 'brevo-api' };
  } catch (e) {
    if (e && e.name === 'AbortError') throw new Error(`Brevo API ${timeoutMs}ms-এর মধ্যে সাড়া দেয়নি (timeout)`);
    throw e;
  }
}

// সব মেইল circuit breaker + timeout + স্ট্যাটাস রেকর্ডের ভেতর দিয়ে। কোনো অটো-রিট্রাই নেই।
// breaker OPEN থাকলে CircuitOpenError (code 'CIRCUIT_OPEN') সঙ্গে সঙ্গে — কলাররা আগের মতোই try/catch-এ ধরে।
async function sendMailGuarded(mail) {
  const transport = emailTransport();
  try {
    const out = await integrationCall('email', () => (transport === 'brevo-api' ? sendViaBrevoApi(mail) : transporter.sendMail(mail)));
    console.log(`[email] sent via ${transport}: "${mail.subject}"`);
    return out;
  } catch (e) {
    // প্রাপকের ঠিকানা বা লিংক লগে নয় — শুধু কারণ
    console.error(`[email] send failed via ${transport}: ${e && (e.code || '')} ${e && e.message}`);
    throw e;
  }
}

async function sendOTP(email, otp) {
  await sendMailGuarded({
    from: `"BET420" <${MAIL_FROM_ADDRESS}>`,
    to: email,
    subject: 'BET420 - আপনার OTP কোড',
    html: `
      <div style="font-family:sans-serif;max-width:400px;margin:auto;padding:20px;border:1px solid #eee;border-radius:10px">
        <h2 style="color:#e53e3e">BET420</h2>
        <p>আপনার OTP কোড:</p>
        <h1 style="color:#e53e3e;letter-spacing:10px">${otp}</h1>
        <p>এই কোড ৫ মিনিটের মধ্যে ব্যবহার করুন।</p>
      </div>
    `
  });
}

async function sendPasswordReset(email, resetUrl, ttlMinutes) {
  const minutes = Number(ttlMinutes) > 0 ? Math.floor(Number(ttlMinutes)) : resetTokenTtlMinutes();
  const bnMinutes = String(minutes).replace(/[0-9]/g, (d) => '০১২৩৪৫৬৭৮৯'[d]);
  await sendMailGuarded({
    from: `"BET420" <${MAIL_FROM_ADDRESS}>`,
    to: email,
    subject: 'BET420 - পাসওয়ার্ড রিসেট',
    html: `
      <div style="font-family:sans-serif;max-width:420px;margin:auto;padding:20px;border:1px solid #eee;border-radius:10px">
        <h2 style="color:#e53e3e">BET420</h2>
        <p>আপনার অ্যাকাউন্টের পাসওয়ার্ড রিসেট করার অনুরোধ পাওয়া গেছে।</p>
        <p>নিচের বাটনে ক্লিক করে নতুন পাসওয়ার্ড সেট করুন:</p>
        <p style="text-align:center;margin:24px 0">
          <a href="${resetUrl}" style="background:#e53e3e;color:#fff;text-decoration:none;padding:12px 28px;border-radius:8px;font-weight:bold;display:inline-block">পাসওয়ার্ড রিসেট করুন</a>
        </p>
        <p style="font-size:13px;color:#666">এই লিঙ্কটি মাত্র ${bnMinutes} মিনিট কার্যকর থাকবে এবং একবারই ব্যবহার করা যাবে। আপনি যদি এই অনুরোধ না করে থাকেন, তাহলে এই ইমেইলটি উপেক্ষা করুন — আপনার পাসওয়ার্ড অপরিবর্তিত থাকবে।</p>
      </div>
    `
  });
}

async function sendVerificationEmail(email, verifyUrl) {
  await sendMailGuarded({
    from: `"BET420" <${MAIL_FROM_ADDRESS}>`,
    to: email,
    subject: 'BET420 - আপনার ইমেইল ভেরিফাই করুন',
    html: `
      <div style="font-family:sans-serif;max-width:420px;margin:auto;padding:20px;border:1px solid #eee;border-radius:10px">
        <h2 style="color:#e53e3e">BET420</h2>
        <p>আপনার অ্যাকাউন্টের ইমেইল ভেরিফাই করতে নিচের বাটনে ক্লিক করুন:</p>
        <p style="text-align:center;margin:24px 0">
          <a href="${verifyUrl}" style="background:#e53e3e;color:#fff;text-decoration:none;padding:12px 28px;border-radius:8px;font-weight:bold;display:inline-block">ইমেইল ভেরিফাই করুন</a>
        </p>
        <p style="font-size:13px;color:#666">এই লিঙ্কটি ২৪ ঘণ্টার জন্য কার্যকর থাকবে। আপনি যদি এই অ্যাকাউন্ট না খুলে থাকেন, তাহলে এই ইমেইলটি উপেক্ষা করুন।</p>
      </div>
    `
  });
}

async function sendNewDeviceAlert(email, { username, deviceName, ip, location, time }) {
  const timeStr = new Date(time).toLocaleString('bn-BD', { dateStyle: 'medium', timeStyle: 'short', timeZone: require('../utils/businessTime').BUSINESS_TZ });
  await sendMailGuarded({
    from: `"BET420" <${MAIL_FROM_ADDRESS}>`,
    to: email,
    subject: 'BET420 - নতুন ডিভাইস থেকে লগইন শনাক্ত হয়েছে',
    html: `
      <div style="font-family:sans-serif;max-width:440px;margin:auto;padding:20px;border:1px solid #eee;border-radius:10px">
        <h2 style="color:#e53e3e">BET420</h2>
        <p>প্রিয় ${username || ''},</p>
        <p>আপনার অ্যাকাউন্টে একটা নতুন ডিভাইস থেকে লগইন হয়েছে:</p>
        <table style="width:100%;font-size:14px;color:#333;margin:16px 0;border-collapse:collapse">
          <tr><td style="padding:4px 0;color:#888">ডিভাইস</td><td style="padding:4px 0;font-weight:bold">${deviceName || 'অজানা'}</td></tr>
          <tr><td style="padding:4px 0;color:#888">IP ঠিকানা</td><td style="padding:4px 0;font-weight:bold">${ip || 'অজানা'}</td></tr>
          <tr><td style="padding:4px 0;color:#888">আনুমানিক স্থান</td><td style="padding:4px 0;font-weight:bold">${location || 'অজানা'}</td></tr>
          <tr><td style="padding:4px 0;color:#888">সময়</td><td style="padding:4px 0;font-weight:bold">${timeStr}</td></tr>
        </table>
        <p style="font-size:13px;color:#666">এটা যদি আপনি না করে থাকেন, অবিলম্বে আপনার পাসওয়ার্ড পরিবর্তন করুন এবং 2FA চালু করুন।</p>
      </div>
    `
  });
}

/**
 * routes/auth.js (register/resend-verification/forgot-password/login-OTP) এই ফাংশনটা কল করে
 * ধরে নিয়ে যে এটা আছে — কিন্তু আগে এটা এই ফাইলে এক্সপোর্টই করা ছিল না (শুধু sendOTP/
 * sendPasswordReset/sendVerificationEmail/sendNewDeviceAlert ছিল), ফলে সব verification/
 * password-reset/OTP ইমেইল বাস্তবে কখনো পাঠানো হয়নি — কল করার সাথে সাথেই
 * "sendQueuedEmail is not a function" থ্রো হয়ে সাইলেন্টলি catch হয়ে যেত।
 *
 * services/queue.js-এ ইতিমধ্যে একটা সঠিক 'email' job handler আছে (services/queueHandlers.js,
 * payload.kind অনুযায়ী sendOTP/sendPasswordReset/sendVerificationEmail-এ dispatch করে) —
 * এই ফাংশন সেই queue-তে enqueue করে, যাতে আসল ইমেইল পাঠানো ব্যাকগ্রাউন্ড ওয়ার্কারে (রিট্রাই/
 * ব্যাকঅফসহ) হয়, কোনো HTTP রিকোয়েস্ট কখনো SMTP-এর জন্য অপেক্ষা না করে।
 */
/** একটা email জব (payload.kind অনুযায়ী) সত্যিই পাঠায় — কিউ হ্যান্ডলার আর inline পথ দুটোই এটা ব্যবহার করে। */
async function deliverEmailJob(payload) {
  const { kind, to } = payload || {};
  if (!to) throw new Error('email job payload-এ "to" নেই');
  switch (kind) {
    case 'otp':
      return sendOTP(to, payload.otp);
    case 'password_reset':
      return sendPasswordReset(to, payload.resetUrl, payload.ttlMinutes);
    case 'password_changed':
      return sendMailGuarded({
        from: `"BET420" <${MAIL_FROM_ADDRESS}>`,
        to,
        subject: 'BET420 - পাসওয়ার্ড পরিবর্তন হয়েছে',
        html: '<div style="font-family:sans-serif;max-width:420px;margin:auto;padding:20px;border:1px solid #eee;border-radius:10px"><h2 style="color:#e53e3e">BET420</h2><p>আপনার অ্যাকাউন্টের পাসওয়ার্ড পরিবর্তন করা হয়েছে এবং আগের সব সেশন বন্ধ করা হয়েছে।</p><p style="font-size:13px;color:#666">আপনি যদি এটা না করে থাকেন, সঙ্গে সঙ্গে সাপোর্টে যোগাযোগ করুন।</p></div>'
      });
    case 'verification':
      return sendVerificationEmail(to, payload.verifyUrl);
    case 'new_device':
      return sendNewDeviceAlert(to, {
        username: payload.username,
        deviceName: payload.deviceName,
        ip: payload.ip,
        location: payload.location,
        time: payload.time
      });
    default:
      throw new Error(`অজানা email job kind: "${kind}"`);
  }
}

// EMAIL_DELIVERY: auto (ডিফল্ট) | queue | inline
//   auto   — কোনো কিউ worker জীবিত থাকলে কিউতে, না থাকলে সরাসরি পাঠানো (ব্যর্থ হলে কিউতে রেখে দেওয়া)
//   queue  — সবসময় কিউতে (আগের আচরণ)
//   inline — সবসময় সরাসরি
// আগে শুধু কিউতে যেত; Render-এ worker না চললে মেইল চিরকাল job_queue-এ পড়ে থাকত, কোনো লগ ছাড়াই।
async function sendQueuedEmail(kind, to, data = {}) {
  const queue = require('./queue');
  const payload = { kind, to, ...data };
  const mode = String(process.env.EMAIL_DELIVERY || 'auto').toLowerCase();

  let inline = mode === 'inline';
  if (mode === 'auto') inline = !(await queue.hasLiveQueueWorker());
  if (!inline) return queue.enqueue('email', payload);

  try {
    await deliverEmailJob(payload);
    return 'inline';
  } catch (e) {
    console.error(`[email] inline send failed (${kind}) — কিউতে রাখা হলো: ${e && e.message}`);
    return queue.enqueue('email', payload);
  }
}

module.exports = { sendOTP, sendPasswordReset, sendVerificationEmail, sendNewDeviceAlert, sendQueuedEmail, deliverEmailJob, emailTransport, _internals: { parseFrom, sendViaBrevoApi, brevoApiKey } };
