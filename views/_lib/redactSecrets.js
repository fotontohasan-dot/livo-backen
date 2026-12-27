// utils/redactSecrets.js
// লগ/অডিট/জব-পেলোড লেখা বা দেখানোর আগে গোপন মান (password, token, OTP …) বাদ দেয়।
const SENSITIVE_KEY_RE = /(pass(word|wd)?|secret|token|otp|totp|cookie|authorization|api[_-]?key|key[_-]?hash|private[_-]?key|cvv|pin|backup[_-]?code)/i;

// token-সদৃশ দীর্ঘ মান (bot token, JWT, PAT) মান দেখেও ধরা হয়
const TOKEN_VALUE_RE = /(\b\d{8,10}:AA[A-Za-z0-9_-]{30,}|eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.|gh[pousr]_[A-Za-z0-9]{30,}|sk-[A-Za-z0-9-]{20,}|\$2[aby]\$\d\d\$[./A-Za-z0-9]{53})/;

// মুক্ত লেখার ভেতরে "password=…", "token": "…" জাতীয় জোড়া
const PAIR_RE = /(\b[\w-]*(?:password|passwd|secret|token|totp|otp|api[_-]?key|key_hash|authorization|cookie|cvv|pin_hash|backup_codes?)\b["']?\s*[:=]\s*)("[^"]*"|'[^']*'|\[[^\]]*\]|[^\s,;&}]+)/gi;

const REDACTED = '[REDACTED]';
const MAX_REDACT_DEPTH = 6;

function redactDetails(value, depth = 0) {
  if (depth > MAX_REDACT_DEPTH) return REDACTED;
  if (value === null || value === undefined) return value;
  if (typeof value === 'string') return TOKEN_VALUE_RE.test(value) ? REDACTED : value;
  if (typeof value === 'number' || typeof value === 'boolean') return value;
  if (value instanceof Date) return value;
  if (Array.isArray(value)) return value.map((v) => redactDetails(v, depth + 1));
  if (typeof value === 'object') {
    const out = {};
    for (const [k, v] of Object.entries(value)) {
      out[k] = SENSITIVE_KEY_RE.test(k) ? REDACTED : redactDetails(v, depth + 1);
    }
    return out;
  }
  return REDACTED; // function/symbol কখনো সংরক্ষণ করা হয় না
}

/** লেখা (string) বা অবজেক্ট — যেটাই আসুক, গোপন অংশ বাদ দিয়ে ফেরত। */
function redactText(value) {
  if (value === null || value === undefined) return value;
  if (typeof value !== 'string') return redactDetails(value);
  return value.replace(new RegExp(TOKEN_VALUE_RE.source, 'g'), REDACTED).replace(PAIR_RE, `$1${REDACTED}`);
}

module.exports = { SENSITIVE_KEY_RE, redactDetails, redactText };
