// services/scorpio/signature.js
// ---------------------------------------------------------------------------
// Callback signature (Scorpio "Verifying Callback Request Signature"):
//   X-Request-Signature = Base64( HMAC-SHA512( key = API_TOKEN,
//                         data = values of the flat JSON body, keys sorted alphabetically,
//                         joined with "," ) )
//
// Numbers are taken as they were written in the body (raw text, so 10.50 stays "10.50"),
// and as JavaScript prints them (String(10.5) = "10.5"). Either form matching is accepted —
// the doc does not say which one Scorpio uses for decimals. Comparison is timing-safe.
// ---------------------------------------------------------------------------

const crypto = require('crypto');

/** Top-level key → raw value text of a flat JSON object. null when it is not a flat object. */
function rawValues(text) {
  const s = String(text || '').trim();
  if (!s.startsWith('{')) return null;
  const out = {};
  let i = 1;
  const ws = () => { while (i < s.length && /\s/.test(s[i])) i++; };
  const readString = () => {
    const start = i;
    i++;
    while (i < s.length && s[i] !== '"') { if (s[i] === '\\') i++; i++; }
    i++;
    return s.slice(start, i);
  };
  ws();
  if (s[i] === '}') return out;
  while (i < s.length) {
    ws();
    if (s[i] !== '"') return null;
    let key;
    try { key = JSON.parse(readString()); } catch (_) { return null; }
    ws();
    if (s[i] !== ':') return null;
    i++;
    ws();
    let raw;
    if (s[i] === '"') raw = readString();
    else if (s[i] === '{' || s[i] === '[') return null; // nested → not flat
    else {
      const start = i;
      while (i < s.length && s[i] !== ',' && s[i] !== '}' && !/\s/.test(s[i])) i++;
      raw = s.slice(start, i);
    }
    out[key] = raw;
    ws();
    if (s[i] === ',') { i++; continue; }
    if (s[i] === '}') return out;
    return null;
  }
  return null;
}

function valueText(v) {
  if (v === null || v === undefined) return '';
  if (typeof v === 'object') return JSON.stringify(v);
  return String(v);
}

/** Signing strings to try for this body (parsed form first, then raw-number form). */
function signingStrings(body, rawText) {
  const keys = Object.keys(body || {}).sort();
  const list = [keys.map((k) => valueText(body[k])).join(',')];
  const raw = rawText ? rawValues(rawText) : null;
  if (raw) {
    const alt = keys.map((k) => {
      const r = raw[k];
      if (r === undefined) return valueText(body[k]);
      if (r.startsWith('"')) { try { return JSON.parse(r); } catch (_) { return valueText(body[k]); } }
      return r === 'null' ? '' : r;
    }).join(',');
    if (alt !== list[0]) list.push(alt);
  }
  return list;
}

function sign(data, token) {
  return crypto.createHmac('sha512', String(token)).update(String(data), 'utf8').digest('base64');
}

function safeEqual(a, b) {
  const x = Buffer.from(String(a || ''), 'utf8');
  const y = Buffer.from(String(b || ''), 'utf8');
  return x.length === y.length && x.length > 0 && crypto.timingSafeEqual(x, y);
}

/** @returns {boolean} */
function verify(body, rawText, header, token) {
  if (!header || !token) return false;
  const given = String(header).trim();
  return signingStrings(body, rawText).some((d) => safeEqual(sign(d, token), given));
}

/** For tests / the mock: signature Scorpio would send for this body. */
function signBody(body, token) { return sign(signingStrings(body)[0], token); }

module.exports = { verify, sign, signBody, signingStrings, rawValues };
