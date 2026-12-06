// services/dbGaming/signer.js
// ---------------------------------------------------------------------------
// Request signing for the DB Gaming providers. The rule is chosen per provider
// with <P>_SIGN_MODE (UNVERIFIED until checked against the provider document):
//
//   md5-sorted-key      MD5( "a=1&b=2" + "&key=" + SECRET )          (sorted, empty values skipped)
//   md5-sorted-concat   MD5( "a=1&b=2" + SECRET )
//   md5-values          MD5( value_a + value_b + … + SECRET )        (values in key order)
//   md5-json            MD5( JSON.stringify(params) + SECRET )
//   hmac-sha256-sorted  HMAC-SHA256( SECRET, "a=1&b=2" )
//   md5-sorted-inline   MD5( sort(all params + key=SECRET) as k=v&… )   (DB eSports doc §2.3)
//   md5-double          MD5( MD5( f1 + "&" + f2 + "&" + f3 ) + "&" + KEY )   (Panda Sports / TY demo:
//                       fields in <P>_SIGN_FIELDS[_<OP>] order, default userName,merchantCode,timestamp;
//                       KEY = <P>_MD5_KEY, else <P>_SECRET_KEY)
//   aes-md5-envelope    DB Live style: body = { merchantCode, params: AES(json, SECRET), signature: MD5(json + MD5_KEY) }
//
// <P>_SIGN_CASE=upper|lower, <P>_SIGN_FIELD (default "sign").
// ---------------------------------------------------------------------------

const crypto = require('crypto');

const md5 = (s) => crypto.createHash('md5').update(String(s), 'utf8').digest('hex');

function valueString(v) {
  if (v === null || v === undefined) return '';
  return typeof v === 'object' ? JSON.stringify(v) : String(v);
}

/** "a=1&b=2" over non-empty values, keys in ASCII order, the sign field excluded. */
function sortedQuery(params, signField = 'sign') {
  return Object.keys(params)
    .filter((k) => k !== signField && valueString(params[k]) !== '')
    .sort()
    .map((k) => `${k}=${valueString(params[k])}`)
    .join('&');
}

function caseOf(hex, cfg) { return cfg.signCase === 'lower' ? hex.toLowerCase() : hex.toUpperCase(); }

function aesKeyBuf(cfg) { return Buffer.from(cfg.secretKey, 'utf8'); }
function cipherName(cfg) { return `aes-${aesKeyBuf(cfg).length * 8}-${cfg.aesMode === 'cbc' ? 'cbc' : 'ecb'}`; }
function ivOf(cfg) { return cfg.aesMode === 'cbc' ? Buffer.from(cfg.aesIv, 'utf8') : null; }

function aesEncrypt(plain, cfg) {
  const c = crypto.createCipheriv(cipherName(cfg), aesKeyBuf(cfg), ivOf(cfg));
  return Buffer.concat([c.update(String(plain), 'utf8'), c.final()]).toString('base64');
}

function aesDecrypt(b64, cfg) {
  const d = crypto.createDecipheriv(cipherName(cfg), aesKeyBuf(cfg), ivOf(cfg));
  return Buffer.concat([d.update(Buffer.from(String(b64), 'base64')), d.final()]).toString('utf8');
}

/** Field list (provider names) signed by md5-double for one operation. */
function signFieldsFor(cfg, op) {
  const per = cfg.signFieldsByOp && op ? cfg.signFieldsByOp[op] : null;
  return per && per.length ? per : (cfg.signFields || []);
}

/** Signature string for `params` (not used by aes-md5-envelope). */
function sign(params, cfg, op) {
  const secret = cfg.secretKey;
  switch (cfg.signMode) {
    case 'md5-double': {
      const inner = md5(signFieldsFor(cfg, op).map((k) => valueString(params[k])).join('&'));
      return caseOf(md5(`${inner}&${cfg.md5Key || secret}`), cfg);
    }
    case 'md5-sorted-key': return caseOf(md5(`${sortedQuery(params, cfg.signField)}&key=${secret}`), cfg);
    // DB eSports doc §2.3: the key is one more parameter, sorted WITH the others
    case 'md5-sorted-inline': return caseOf(md5(sortedQuery({ ...params, key: secret }, cfg.signField)), cfg);
    case 'md5-sorted-concat': return caseOf(md5(`${sortedQuery(params, cfg.signField)}${secret}`), cfg);
    case 'md5-values': {
      const vals = Object.keys(params).filter((k) => k !== cfg.signField).sort().map((k) => valueString(params[k])).join('');
      return caseOf(md5(vals + secret), cfg);
    }
    case 'md5-json': return caseOf(md5(JSON.stringify(params) + secret), cfg);
    case 'hmac-sha256-sorted':
      return caseOf(crypto.createHmac('sha256', secret).update(sortedQuery(params, cfg.signField), 'utf8').digest('hex'), cfg);
    default: throw new Error(`unsupported sign mode ${cfg.signMode}`);
  }
}

/**
 * Build the outgoing body.
 * @returns {{ body: object, sourceJson?: string }}
 */
function buildBody(params, cfg, op) {
  if (cfg.signMode === 'aes-md5-envelope') {
    const sourceJson = JSON.stringify(params);
    return {
      sourceJson,
      body: {
        merchantCode: cfg.merchantCode,
        params: aesEncrypt(sourceJson, cfg),
        signature: caseOf(md5(sourceJson + (cfg.md5Key || cfg.secretKey)), cfg)
      }
    };
  }
  return { body: { ...params, [cfg.signField]: sign(params, cfg, op) } };
}

/** Constant-time comparison of two hex signatures, case-insensitive. */
function signatureMatches(expected, given) {
  const a = Buffer.from(String(expected || '').toLowerCase());
  const b = Buffer.from(String(given || '').toLowerCase());
  return a.length > 0 && a.length === b.length && crypto.timingSafeEqual(a, b);
}

module.exports = { sign, buildBody, signFieldsFor, sortedQuery, aesEncrypt, aesDecrypt, signatureMatches, md5 };
