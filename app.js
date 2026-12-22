require('dotenv').config();
require('./utils/normalizeRedisEnv').normalizeRedisEnv();
const process = require('node:process');

// ==================== Environment Variable ভ্যালিডেশন ====================
// services/envValidator.js লেখা হয়েছিল বুটের শুরুতে চলার জন্য (প্রোডাকশনে ক্রিটিক্যাল
// ভ্যারিয়েবল না থাকলে fail-fast), কিন্তু এতদিন এটা কোথাও require-ই করা হয়নি — অর্থাৎ
// সুরক্ষাটা কাগজে ছিল, বাস্তবে চলত না। dotenv-এর ঠিক পরে (কোনো ./services বা ./db
// require করার আগে) কল করা হচ্ছে, যাতে ভুল কনফিগ নিয়ে সার্ভার আদৌ উঠতে না পারে।
require('./services/envValidator').runStartupValidation();

// ==================== Sentry মনিটরিং — সবার আগে init করা হয় যাতে পরবর্তী
// সব require/middleware/route-এর এরর স্বয়ংক্রিয়ভাবে ধরা পড়ে ====================
const sentryService = require('./services/sentry');
sentryService.init();

const express = require('express');
const { getBaseUrl } = require('./utils/publicUrl');
const fs = require('fs');
const http = require('http');
const { initSocket } = require('./services/socket');
const session = require('express-session');
const pgSession = require('connect-pg-simple')(session);
const flash = require('connect-flash');
const path = require('path');
const rateLimit = require('express-rate-limit');
const { createLimiter } = require('./middleware/rateLimitFactory');
const helmet = require('helmet');
const cors = require('cors');
const compression = require('compression');
const { pool } = require('./db');
const { apiGateway, responseHelpers } = require('./middleware/gateway');
const { tr } = require('./utils/i18n');
const { touchDeviceActivity } = require('./services/deviceTracking');
const cookieParser = require('cookie-parser');
require('./services/cache'); // অ্যাপ বুট হওয়ার সাথে সাথেই Redis কানেকশন অ্যাটেম্পট শুরু হয় (কানেক্ট না হলেও অ্যাপ চলতে থাকে)
const appMetrics = require('./services/metrics');
const { requireMetricsAccess } = require('./middleware/metricsAuth');

const { backUrl } = require('./utils/redirectBack');
const { redactUrl } = require('./utils/redactUrl');
const { getCommunityLinks } = require('./utils/communityLinks');
const app = express();
app.use(compression());
const server = http.createServer(app);
global.__bet420Server = server; // গ্রেসফুল শাটডাউনে চলমান রিকোয়েস্ট শেষ করার জন্য

// প্রক্সি লেয়ার বদলালে (Cloudflare + Render = ২ hop) হার্ডকোডেড 1 ভুল হয়ে যায়,
// তখন `secure` কুকি কখনো সেট হয় না এবং ব্যবহারকারী প্রতিবার লগআউট দেখে।
app.set('trust proxy', require('./utils/trustProxy').resolveTrustProxyHops(process.env.TRUST_PROXY_HOPS));

// ==================== অ্যাপ-স্তরের ফায়ারওয়াল (middleware/edgeFirewall.js) ====================
// .env/.git/সোর্স ফাইল/wp-admin/*.php/পাথ-ট্র্যাভার্সাল ইত্যাদি প্রোব সাথে সাথে 404;
// বারবার প্রোব করা IP সাময়িক ব্লক। trust proxy-র পরে, যাতে req.ip আসল ক্লায়েন্ট IP হয়;
// সব রুট ও static-এর আগে, যাতে প্রোব কোনো রুট পর্যন্ত পৌঁছায়ই না।
app.use(require('./middleware/edgeFirewall').createEdgeFirewall());
// ঐচ্ছিক অ্যাডমিন IP allow-list (ADMIN_ALLOWED_IPS) — সেট না থাকলে কিছুই করে না
app.use(require('./middleware/adminIpAllowlist').createAdminIpAllowlist());
// Panda Sports Single Wallet IP whitelist — /wallet-callback/panda-sports (ব্যালেন্স, Add/Deduct,
// Trade) শুধু Panda-র outbound IP থেকে; বাকিরা 403 (WALLET_IP_DENY_STATUS=404 হলে 404)।
// তালিকা: middleware/walletIpWhitelist.js, বা Render-এ WALLET_ALLOWED_IPS দিয়ে বদলানো যায়।
app.use(require('./middleware/walletIpWhitelist').createWalletIpWhitelist());

// CANONICAL_HOST (যেমন bet420.net) সেট করা থাকলে অন্য হোস্ট (যেমন livo-backen.onrender.com) থেকে
// আসা GET পেজ রিকোয়েস্ট ওই হোস্টে রিডাইরেক্ট হয়। কুকি ডোমেইন-ভিত্তিক, তাই দুই ডোমেইনে
// আলাদা লগইন/১৮+ কুকি থাকত — ইউজার ডোমেইন বদলালেই "লগআউট" ও বারবার ১৮+ পপআপ দেখত।
// সেট না থাকলে কিছুই বদলায় না। হেলথচেক, API ও ওয়েবহুক/কলব্যাক পাথ বাদ।
const CANONICAL_HOST = (process.env.CANONICAL_HOST || '').trim().toLowerCase();
if (CANONICAL_HOST) {
  const skip = /^\/(health|api|webhook|webhooks|payment|wallet|socket\.io|telegram)(\/|$)/i;
  app.use((req, res, next) => {
    if (req.method !== 'GET' && req.method !== 'HEAD') return next();
    const host = String(req.hostname || '').toLowerCase();
    if (!host || host === CANONICAL_HOST || host === 'www.' + CANONICAL_HOST) return next();
    if (skip.test(req.path) || !req.originalUrl.startsWith('/')) return next();
    return res.redirect(301, 'https://' + CANONICAL_HOST + req.originalUrl);
  });
}

// services/envValidator.js (এই ফাইলের একদম শুরুতে, কোনো require-এর আগেই কল করা হয়) প্রোডাকশনে
// SESSION_SECRET অনুপস্থিত/দুর্বল থাকলে ইতিমধ্যেই process.exit(1) করে বুট আটকে দেয় — অর্থাৎ
// প্রোডাকশনে এই কোড আদৌ চলার কথা না। কিন্তু আগে এখানে "না থাকলে র‍্যান্ডম সিক্রেট বানাও" এই
// fallback-টা রাখা ছিল, যেটা নিজেই একটা সুপ্ত ঝুঁকি: যদি কখনো ভুলবশত ভ্যালিডেটর কল করা বাদ পড়ে,
// রিফ্যাক্টরে ক্রম বদলে যায়, বা কেউ import ভেঙে ফেলে — তাহলে প্রোডাকশন সাইলেন্টলি একটা এলোমেলো
// (এবং প্রতি রিস্টার্টে ভিন্ন, একাধিক ইনস্ট্যান্স চললে প্রতি ইনস্ট্যান্সেও ভিন্ন) secret নিয়ে চলতে
// শুরু করত — কোনো এরর ছাড়াই। তাই এখানে defense-in-depth হিসেবে সরাসরি hard-fail করা হচ্ছে;
// শুধু ডেভেলপমেন্টেই সুবিধার জন্য এলোমেলো (in-memory-only, প্রতি রিস্টার্টে বদলানো) secret চলে।
let SESSION_SECRET = process.env.SESSION_SECRET;
if (!SESSION_SECRET || SESSION_SECRET.length < 64) {
  if (require('./utils/envMode').isProductionEnv()) {
    console.error('❌ SESSION_SECRET প্রোডাকশনে অন্তত ৬৪ ক্যারেক্টারের হতে হবে — সার্ভার বুট বন্ধ করা হচ্ছে।');
    process.exit(1);
  }
  if (!SESSION_SECRET) SESSION_SECRET = require('crypto').randomBytes(32).toString('hex');
  console.warn('⚠️ SESSION_SECRET সেট করা নেই — শুধুমাত্র ডেভেলপমেন্টের জন্য সাময়িক র‍্যান্ডম সিক্রেট ব্যবহার হচ্ছে (প্রতি রিস্টার্টে বদলাবে, সব সেশন invalid হয়ে যাবে)। প্রোডাকশনে এটা চলবে না।');
}


app.set('view engine', 'ejs');
app.set('views', path.join(__dirname, 'views'));
// অ্যাডমিন ডিজাইন সিস্টেমের সার্ভার-সাইড সহায়ক (স্ট্যাটাস টোন, ৳ ফরম্যাট, sparkline,
// গোপন মান মাস্ক) — views/admin/partials/ui/*.ejs ও অ্যাডমিন পেজগুলো ব্যবহার করে।
app.locals.adminUi = require('./utils/adminUi');
// ই-ওয়ালেট কলব্যাক (bKash/Nagad/Rocket/Upay): স্বাক্ষর যাচাইয়ের জন্য raw body লাগে,
// তাই গ্লোবাল body parser-এর আগে মাউন্ট। সেশন/CSRF/কুকি এই রুটে প্রযোজ্য নয় (সার্ভার-টু-সার্ভার)
// DB Live Casino single-wallet callbacks (MD5-signed JSON, server-to-server, raw body). Must come
// before the generic /wallet-callback router; no session / CSRF on this path.
app.use('/wallet-callback/db-live', require('./routes/dbLiveCallback'));
// Panda Sports Single Wallet (transfer / status / balance) — same rules as db-live
app.use('/wallet-callback/panda-sports', require('./routes/pandaSportsCallback'));
// DB eSports Single Wallet (transfer / balance)
app.use('/wallet-callback/db-esports', require('./routes/dbEsportsCallback'));
// DB Slots (DB多寳电子) Single Wallet (balanceChange / queryBalance / queryOrderStatus)
app.use('/wallet-callback/db-slots', require('./routes/dbSlotsCallback'));
// Scorpio Play (Plexaris) Seamless Wallet (balance / bet / win / cancel, HMAC-SHA512) — separate from DB
app.use('/wallet-callback/plexaris', require('./routes/scorpioCallback'));
app.use('/wallet-callback', require('./routes/walletCallback'));
// Telegram webhook (secret-token দিয়ে সুরক্ষিত; সেশন/CSRF প্রযোজ্য নয়) — বডি পার্সের আগেই secret যাচাই
app.use(require('./routes/telegramWebhook'));
app.use(express.urlencoded({ extended: true }));
// প্রোভাইডার কলব্যাকের HMAC স্বাক্ষর *কাঁচা* বডির উপর হিসাব হয় — JSON.parse
// করে আবার stringify করলে key-order বা whitespace বদলে যায় এবং স্বাক্ষর কখনো
// মিলত না। তাই শুধু /provider/ পাথের জন্য মূল বাইটগুলো ধরে রাখা হচ্ছে
// (middleware/providerAuth.js এটাই ব্যবহার করে)। অন্য কোনো রুটে কিছু বদলায় না।
app.use(express.json({
  verify: (req, res, buf) => {
    if (req.originalUrl && req.originalUrl.startsWith('/provider/')) {
      req.rawBody = buf.toString('utf8');
    }
  }
}));
// অ্যাসেট ভার্সন — টেমপ্লেটে Date.now() ব্যবহার করলে প্রতি রিকোয়েস্টে ইউআরএল
// বদলাত, ফলে ক্যাশ কখনো হিট করত না। ডিপ্লয়ের কমিট SHA প্রতি ডিপ্লয়ে একবারই
// বদলায় — ঠিক যতবার বদলানো দরকার।
const ASSET_VERSION = process.env.RENDER_GIT_COMMIT || process.env.ASSET_VERSION || 'dev';
app.use((req, res, next) => {
  res.locals.assetVersion = ASSET_VERSION;
  next();
});

// maxAge:'0' + etag:false মানে ছিল ব্রাউজার ক্যাশ সম্পূর্ণ বন্ধ — প্রতিটা পেজ
// লোডে পুরো CSS, সব ছবি ও SVG আবার ডাউনলোড হতো। বাংলাদেশের মোবাইল নেটওয়ার্কে
// এটা সরাসরি ইউজার হারানো। অ্যাসেট ইউআরএলে `?v=<assetVersion>` থাকায়
// ডিপ্লয়ে ইউআরএল বদলায়, তাই দীর্ঘ ক্যাশ নিরাপদ।
//
// রেন্ডার করা প্রতিটা HTML-এ স্থানীয় /js/*.js ও /css/*.css রেফারেন্সে ?v=<ডিপ্লয় ভার্সন> বসানো।
// আগে এগুলো ৩০ দিনের immutable ক্যাশে ছিল আর URL বদলাত না — ফলে ডিপ্লয়ের পরও ব্রাউজার
// পুরনো JS চালাত। ভিউ ফাইলে হাত না দিয়ে এখানে কেন্দ্রীয়ভাবে করা হয়েছে।
const { stripHtmlComments } = require('./utils/stripHtmlComments');
// প্রোডাকশনে রেন্ডার করা HTML থেকে ডেভেলপার-কমেন্ট সরানো (utils/stripHtmlComments.js)।
// STRIP_HTML_COMMENTS=true/false দিয়ে যেকোনো পরিবেশে জোর করে চালু/বন্ধ।
const STRIP_HTML_COMMENTS = process.env.STRIP_HTML_COMMENTS
  ? process.env.STRIP_HTML_COMMENTS === 'true'
  : process.env.NODE_ENV === 'production';
const LOCAL_ASSET_RE = /(<(?:script|link)\b[^>]*?\b(?:src|href)=")(\/(?:js|css)\/[^"?]+\.(?:js|css))(")/g;
app.use((req, res, next) => {
  const origRender = res.render;
  res.render = function (view, options, callback) {
    let opts = options;
    let cb = callback;
    if (typeof opts === 'function') { cb = opts; opts = undefined; }
    const self = this;
    return origRender.call(this, view, opts, function (err, html) {
      if (err) return cb ? cb(err) : req.next(err);
      let out = typeof html === 'string'
        ? html.replace(LOCAL_ASSET_RE, '$1$2?v=' + encodeURIComponent(ASSET_VERSION) + '$3')
        : html;
      if (STRIP_HTML_COMMENTS) out = stripHtmlComments(out);
      if (cb) return cb(null, out);
      return self.send(out);
    });
  };
  next();
});

// ==================== প্রোডাকশনে অবফাসকেটেড ক্লায়েন্ট JS ====================
// scripts/buildClientJs.js (npm run build) public/js/** ও public/pwa.js-এর মিনিফাই +
// অবফাসকেট করা কপি build/public-এ রাখে। প্রোডাকশনে /js/* ও /pwa.js আগে সেখান
// থেকে সার্ভ হয় — ব্রাউজারে কখনো কমেন্টসহ পড়ার-যোগ্য সোর্স যায় না। বিল্ড না থাকলে
// (বা কোনো ফাইল বিল্ডে বাদ পড়লে) নিচের সাধারণ public/ static-এ fallback।
// SERVE_BUILT_JS=true/false দিয়ে যেকোনো পরিবেশে জোর করে চালু/বন্ধ করা যায়।
const BUILT_PUBLIC_DIR = path.join(__dirname, 'build', 'public');
const SERVE_BUILT_JS = process.env.SERVE_BUILT_JS
  ? process.env.SERVE_BUILT_JS === 'true'
  : process.env.NODE_ENV === 'production';
const publicStaticOptions = {
  maxAge: '30d',
  etag: true,
  immutable: true,
  // pwa.js ও manifest.json-এর ইউআরএলে সবসময় ?v= থাকে না (যেমন পুরনো ক্যাশড
  // HTML)। 30d immutable মানে ব্রাউজার ফাইলটা ৩০ দিন আর সার্ভারকে জিজ্ঞেসই
  // করে না — ফলে পুরনো pwa.js আটকে থাকত (সার্ভিস ওয়ার্কারের fetch-ও
  // HTTP ক্যাশ ঘুরে একই পুরনো কপি পেত)। তাই এই দুটো প্রতিবার revalidate হবে।
  setHeaders: (res, filePath) => {
    const base = path.basename(filePath);
    if (base === 'pwa.js' || base === 'manifest.json' || base === 'admin-manifest.json') {
      res.setHeader('Cache-Control', 'no-cache');
    }
    // JS/CSS: আগে ৩০ দিনের immutable ক্যাশ ছিল আর ট্যাগে ?v= ছিল না — ফলে ডিপ্লয়ের পরও ব্রাউজার
    // পুরনো admin-chat.js / payment-admin.js চালিয়ে যেত। এখন সবসময় ETag দিয়ে যাচাই (304 সস্তা)।
    if (filePath.endsWith('.js') || filePath.endsWith('.css')) {
      res.setHeader('Cache-Control', 'no-cache');
    }
  }
};
// তৃতীয় পক্ষের ব্রাউজার লাইব্রেরি (chart.js / confetti / three.js) — CDN নয়, নিজের
// অরিজিন থেকে। কেন: utils/vendorScripts.js দেখুন।
app.use('/js/vendor', require('./utils/vendorScripts').vendorScriptsMiddleware);
if (SERVE_BUILT_JS && fs.existsSync(BUILT_PUBLIC_DIR)) {
  app.use(express.static(BUILT_PUBLIC_DIR, { ...publicStaticOptions, index: false }));
}
app.use(express.static(path.join(__dirname, 'public'), publicStaticOptions));

const cspDirectives = {
  defaultSrc: ["'self'"],
  // ইনলাইন স্ক্রিপ্ট সম্পূর্ণ নিষিদ্ধ — docs/CSP.md ধাপ ৩ শেষ।
  //
  // টেমপ্লেটে থাকা ২৭৩টা ইনলাইন <script> ব্লক public/js/-এ সরানো হয়েছে;
  // সার্ভার-সাইড মান যায় <script type="application/json"> ব্লকে, যা
  // executable নয়। বর্তমান সংখ্যা ০, আর
  // tests/security/cspInlineRatchet.test.js সেটাকে ০-তেই আটকে রাখে।
  //
  // ধাপ ২-এ scriptSrcAttr আগেই 'none' হয়েছিল। দুটো মিলে এখন reflected বা
  // stored XSS দিয়ে স্ক্রিপ্ট চালানোর পথ ব্রাউজারই বন্ধ করে — আমাদের
  // এস্কেপিং প্রতিটা পথে নিখুঁত ছিল কি না তার উপর আর নির্ভর করতে হয় না।
  // cdn.tailwindcss.com সরানো হয়েছে — Tailwind এখন বিল্ড-টাইমে কম্পাইল করা
  // স্ট্যাটিক CSS (public/css/tailwind.css)। একটা কম বাইরের স্ক্রিপ্ট-সোর্স
  // মানে একটা কম সাপ্লাই-চেইন নির্ভরতা: ওই CDN কম্প্রোমাইজ হলে আক্রমণকারী
  // আমাদের প্রতিটা পেজে ইচ্ছেমতো JS চালাতে পারত।
    // CDN ডোমেইন (jsdelivr/cdnjs) আর নেই — তৃতীয় পক্ষের লাইব্রেরি /js/vendor/ থেকে
    // নিজের অরিজিনে আসে (উপরে VENDOR_SCRIPTS দেখুন)। পুরো CDN অনুমতি দেওয়া মানে
    // যেকোনো GitHub রিপোর স্ক্রিপ্ট চালানোর অনুমতি — CSP বাইপাস।
    scriptSrc: [
    "'self'",
    (req, res) => `'nonce-${res.locals.cspNonce}'`
  ],

  // ইনলাইন ইভেন্ট হ্যান্ডলার সম্পূর্ণ নিষিদ্ধ — এখন প্রয়োগ করা নীতিতেই।
  //
  // docs/CSP.md ধাপ ২ শেষ: টেমপ্লেটে থাকা ২৫০টা onclick/onchange/onsubmit
  // এবং রানটাইমে innerHTML দিয়ে তৈরি হওয়া হ্যান্ডলারগুলো — সবই data-*
  // অ্যাট্রিবিউট আর addEventListener-এ সরানো হয়েছে। বর্তমান সংখ্যা ০, আর
  // tests/security/cspInlineRatchet.test.js সেটাকে ০-তেই আটকে রাখে।
  //
  // এর ফলে reflected/stored XSS দিয়ে `onerror=`/`onclick=` ইনজেক্ট করে
  // কোড চালানোর পথটা ব্রাউজার নিজেই বন্ধ করে — আমাদের এস্কেপিং ঠিক ছিল
  // কি না তার উপর আর নির্ভর করতে হয় না।
  //
  // scriptSrc-এর ইনলাইন <script> মাইগ্রেশনও শেষ (বর্তমান সংখ্যা ০, উপরে দেখুন) —
  // এই কমেন্টে আগে "২৫৪টা বাকি" লেখা ছিল, যা এখন স্টেল।
  scriptSrcAttr: ["'none'"],
  // styleSrc দুটো ডিরেক্টিভে ভাগ করা হয়েছে, ঠিক যেভাবে scriptSrc/
  // scriptSrcAttr ভাগ করা হয়েছিল। কারণ দুটো surface-এর অগ্রগতি আলাদা:
  //
  //   style-src-elem — `<style>` ব্লক ও বাইরের stylesheet। টেমপ্লেটের
  //     ৭৬টা `<style>` ব্লকেই এখন nonce বসেছে, আর offline.html-এর ব্লকটা
  //     (EJS দিয়ে রেন্ডার হয় না, তাই nonce দেওয়া যায় না) বাইরের ফাইলে
  //     সরানো হয়েছে। তাই এখানে 'unsafe-inline' আর দরকার নেই — stored XSS
  //     দিয়ে `<style>` ইনজেক্ট করে CSS চালানোর পথটা ব্রাউজারই বন্ধ করে।
  //
  //   style-src-attr — ইনলাইন `style="..."` অ্যাট্রিবিউট। এখনো ৭০টা
  //     বাকি, তাই এখানে 'unsafe-inline' বহাল। সংখ্যাটা
  //     tests/security/cspInlineStyleRatchet.test.js একমুখী রাখে; ০-তে
  //     নামলে এই ডিরেক্টিভটাও 'none' হবে।
  //
  // মনে রাখতে হবে: nonce থাকলে ব্রাউজার style-src-elem-এ 'unsafe-inline'
  // উপেক্ষা করে। তাই দুটো একসাথে দেওয়ার কোনো মানে নেই — nonce-ই নীতি।
  // style-src নিজে fallback — যে ব্রাউজার style-src-elem/attr বোঝে না
  // সেখানে এটাই প্রযোজ্য, তাই এখানে 'unsafe-inline' রাখতেই হবে (নইলে
  // পুরনো ব্রাউজারে ইনলাইন style ভেঙে যেত)। স্পষ্ট করে লেখা হচ্ছে কারণ
  // key-টা বাদ দিলে helmet তার নিজের ডিফল্ট বসায়, যেখানে `https:`
  // থাকে — অর্থাৎ যেকোনো HTTPS origin থেকে stylesheet, আমাদের তালিকার
  // চেয়ে অনেক আলগা।
  styleSrc: ["'self'", "'unsafe-inline'", "https://fonts.googleapis.com", "https://cdnjs.cloudflare.com"],
  styleSrcElem: [
    "'self'",
    "https://fonts.googleapis.com",
    "https://cdnjs.cloudflare.com",
    (req, res) => `'nonce-${res.locals.cspNonce}'`
  ],
  styleSrcAttr: ["'unsafe-inline'"],
  fontSrc: ["'self'", "https://fonts.gstatic.com", "https://cdnjs.cloudflare.com", "data:"],
  // https: — প্রোভাইডারের গেম-ছবি (যেমন Scorpio-র gameImage) ব্রাউজার সরাসরি প্রোভাইডার থেকে আনে;
  // আমাদের সার্ভারে কোনো চাপ নেই, ডাটাবেসেও কিছু জমা হয় না। শুধু ছবি — script/style আগের মতোই কড়া।
  imgSrc: ["'self'", "data:", "blob:", "https:"],
  mediaSrc: ["'self'"],
  connectSrc: ["'self'", "wss:", "ws:"],
  // https: — প্রোভাইডারের গেম (Scorpio ইত্যাদি) iframe-এ খোলে, আর গেমের ঠিকানা স্টুডিও অনুযায়ী আলাদা ডোমেইনে
  // যায় (Pragmatic, PGSoft…)। 'self' থাকায় ব্রাউজার iframe আটকাত, গেম পেজ ফাঁকা থাকত।
  // iframe sandbox করা (views/games/play.ejs), তাই আমাদের পেজ বা স্টোরেজে হাত দিতে পারে না।
  frameSrc: ["'self'", "https:"],
  objectSrc: ["'none'"],
  frameAncestors: ["'self'"],
  baseUri: ["'self'"],
  formAction: ["'self'"],
};
if (process.env.NODE_ENV === 'production') {
  cspDirectives.upgradeInsecureRequests = [];
}

// ==================== CSP কড়াকড়ির পথ ====================
// প্রয়োগ করা নীতিতে এখনো `'unsafe-inline'` আছে, কারণ কোডবেসে ৭০টি ফাইলে
// ইনলাইন `onclick=` হ্যান্ডলার ও একাধিক ইনলাইন `<script>` ব্লক আছে। ওগুলো
// একসাথে সরালে সাইট ভেঙে পড়ত, আর ভাঙা সাইট XSS-এর চেয়ে দ্রুত ক্ষতি করে।
//
// তাই দুই ধাপ: প্রথমে **Report-Only** হিসেবে কড়া নীতি পাঠানো হয়। ব্রাউজার
// কিছু ব্লক করে না, শুধু লঙ্ঘনগুলো রিপোর্ট করে — অর্থাৎ ইনলাইন কোড কোথায়
// কোথায় আছে তার বাস্তব তালিকা তৈরি হয়। সেগুলো সরানোর পর এই নীতিটাই
// প্রয়োগে তোলা যাবে।
//
// অগ্রগতি ও ধাপগুলো: docs/CSP.md
// ==================== ধাপ ৩: nonce অবকাঠামো ====================
// docs/CSP.md-এর ধাপ ৩ — প্রতি রিকোয়েস্টে একটা nonce তৈরি করে
// `res.locals.cspNonce`-এ রাখা হয়, যাতে টেমপ্লেটগুলো ধাপে ধাপে
// `<script nonce="<%= cspNonce %>">` ব্যবহার শুরু করতে পারে।
//
// গুরুত্বপূর্ণ: nonce টা **শুধু Report-Only নীতিতে** যোগ করা হয়, প্রয়োগ করা
// নীতিতে নয়। কারণ স্পেক অনুযায়ী script-src-এ nonce থাকলে আধুনিক ব্রাউজার
// `'unsafe-inline'` উপেক্ষা করে। প্রয়োগ করা নীতিতে এখনই nonce বসালে
// ২৭৩টা ইনলাইন `<script>` ব্লক আর ২৫০টা ইনলাইন হ্যান্ডলার একসাথে বন্ধ
// হয়ে যেত — অর্থাৎ পুরো অ্যাডমিন প্যানেল ও গেম UI মুহূর্তে ভেঙে পড়ত।
//
// তাই ক্রমটা: nonce পাওয়া যায় → টেমপ্লেট একে একে migrate হয় →
// Report-Only রিপোর্ট শূন্যে নামে → তখন nonce প্রয়োগ নীতিতে ওঠে এবং
// `'unsafe-inline'` সরে।
const crypto = require('crypto');
app.use((req, res, next) => {
  res.locals.cspNonce = crypto.randomBytes(16).toString('base64');
  next();
});

const reportOnlyDirectives = {
  ...cspDirectives,
  // nonce টা ফাংশন হিসেবে দেওয়া হয় — helmet প্রতি রিকোয়েস্টে এটা ডাকে,
  // ফলে প্রতিটা response নিজের nonce পায় (একটা স্থির nonce মানে nonce না)।
  scriptSrc: [
    ...cspDirectives.scriptSrc.filter((v) => v !== "'unsafe-inline'"),
    (req, res) => `'nonce-${res.locals.cspNonce}'`
  ],
  scriptSrcAttr: ["'none'"],
  // style-src-elem প্রয়োগ নীতিতেই কড়া, তাই report-only-তে আলাদা কিছু
  // করার নেই। যেটা এখনো শিথিল সেটা style-src-attr — এখানে সেটাকে 'none'
  // করা হয়, ফলে বাকি ১৮৩২টা ইনলাইন style ব্লক না হয়েই /csp-report-এ
  // জমা হয়। মাইগ্রেশনের অগ্রগতি মাপার এটাই উপায়।
  styleSrcAttr: ["'none'"],
  reportUri: ['/csp-report']
};

const isProdEnv = process.env.NODE_ENV === 'production';

// Report-Only নীতি — ব্লক করে না, শুধু লঙ্ঘন জানায়।
app.use(helmet.contentSecurityPolicy({
  directives: reportOnlyDirectives,
  reportOnly: true
}));

// লঙ্ঘন রিপোর্ট গ্রহণ। ব্রাউজার এখানে POST করে; শুধু গোনা ও লগ করা হয়,
// কোনো ব্যবহারকারী-ডেটা সংরক্ষণ করা হয় না।
const cspViolationCounts = new Map();
// PHASE 13 fix: এই endpoint টি unauthenticated এবং global rate limiter-এর
// আগে mount করা, আর প্রতিটি unique key একটি unbounded Map-এ জমা হত। যেকোনো
// ব্যক্তি ভিন্ন ভিন্ন directive/source পাঠিয়ে Map টি অসীম বড় করে process-এর
// memory শেষ করে দিতে পারত। তাই (১) নিজস্ব rate limiter, (২) ছোট body limit,
// (৩) Map-এর সর্বোচ্চ আকার নির্ধারণ।
const CSP_REPORT_MAX_KEYS = 500;
const cspReportLimiter = rateLimit({
  windowMs: 60 * 1000,
  max: 60,
  standardHeaders: false,
  legacyHeaders: false,
  // report endpoint নীরব থাকে — সীমা ছাড়ালেও 204 ফেরত যায়
  handler: (req, res) => res.status(204).end()
});
app.post('/csp-report', cspReportLimiter, express.json({ type: ['application/csp-report', 'application/json'], limit: '16kb' }), (req, res) => {
  try {
    const report = (req.body && (req.body['csp-report'] || req.body)) || {};
    const directive = String(report['violated-directive'] || report.violatedDirective || 'unknown').slice(0, 80);
    const source = String(report['source-file'] || report.sourceFile || '').slice(0, 200);
    const key = `${directive} | ${source}`;
    // নতুন key তখনই যোগ হয় যখন Map সীমার নিচে; বিদ্যমান key সবসময় গোনা হয়
    if (!cspViolationCounts.has(key) && cspViolationCounts.size >= CSP_REPORT_MAX_KEYS) {
      return res.status(204).end();
    }
    const count = (cspViolationCounts.get(key) || 0) + 1;
    cspViolationCounts.set(key, count);
    // প্রতিটা রিপোর্ট লগ করলে লগ ভেসে যাবে — প্রথমবার আর তারপর প্রতি ১০০তমবার।
    if (count === 1 || count % 100 === 0) {
      console.warn(`[csp] ${key} (${count} বার)`);
    }
  } catch (e) {
    // রিপোর্ট পার্স না হলেও ২০৪ — ব্রাউজারকে রিট্রাই করানোর কিছু নেই
  }
  res.status(204).end();
});

app.use(helmet({
  contentSecurityPolicy: { directives: cspDirectives },
  // Google Fonts/CDN-এর মতো ক্রস-অরিজিন রিসোর্স লোড করতে হয় বলে
  // COEP বন্ধ রাখা হয়েছে — এটা চালু থাকলে ওই রিসোর্সগুলো ব্লক হয়ে যেত।
  crossOriginEmbedderPolicy: false,
  crossOriginResourcePolicy: { policy: 'cross-origin' },
  hsts: isProdEnv ? { maxAge: 31536000, includeSubDomains: true, preload: true } : false,
  frameguard: { action: 'sameorigin' },
  noSniff: true,
  referrerPolicy: { policy: 'strict-origin-when-cross-origin' },
}));

// URL-এ টোকেন/কোড থাকা পেজ: ঠিকানা Referer-এ অন্য সাইটে যায় না, ব্রাউজার বা প্রক্সির ক্যাশেও থাকে না
const CODE_URL_PATHS = ['/reset-password', '/verify-email', '/ag', '/p', '/tickets/verify'];
app.use(CODE_URL_PATHS, (req, res, next) => {
  res.set({ 'Referrer-Policy': 'no-referrer', 'Cache-Control': 'no-store, private' });
  next();
});
// লিগ্যাসি ব্রাউজারের জন্য X-XSS-Protection (আধুনিক ব্রাউজার CSP-ই যথেষ্ট মানে, হেডারটা ignore করে,
// কিন্তু পুরনো ব্রাউজার সাপোর্টের জন্য স্ট্যান্ডার্ড হিসেবে রাখা হলো)
app.use((req, res, next) => {
  res.setHeader('X-XSS-Protection', '1; mode=block');
  res.setHeader(
    'Permissions-Policy',
    'geolocation=(), camera=(), microphone=(), usb=(), magnetometer=(), gyroscope=(), accelerometer=(), payment=(self), fullscreen=(self)'
  );
  next();
});
app.use(require('./middleware/requestId'));
app.use(appMetrics.httpMiddleware);

// ==================== CORS ====================
// কাস্টম ডোমেইন এখনো কেনা হয়নি, তাই আপাতত Render subdomain + লোকাল ডেভেলপমেন্ট origin-ই অনুমোদিত।
// কাস্টম ডোমেইন কেনা হলে ALLOWED_ORIGINS-এ যোগ করে দিতে হবে।
// অনুমোদিত origin-এর তালিকা ও যাচাই এখন utils/allowedOrigins.js-এ — একই পলিসি
// Socket.IO লেয়ারেও ব্যবহার করা হয় (আগে সেখানে `origin: "*"` ছিল)।
const { isAllowedOrigin } = require('./utils/allowedOrigins');

app.use(cors({
  origin(origin, callback) {
    // Origin হেডার একদম না থাকা (সরাসরি সার্ভার-টু-সার্ভার কল, cURL, নেটিভ HTTP ক্লায়েন্ট —
    // ব্রাউজার নয়) অনুমোদিত, কারণ ব্রাউজার-চালিত cross-site অ্যাটাক সবসময় কোনো না কোনো
    // Origin হেডার পাঠায়।
    //
    // কিন্তু Origin: "null" ব্রাউজার নিজেই পাঠায় sandboxed <iframe>, data:/file: URL, বা
    // redirect chain থেকে — আর এগুলো ঠিক সেই ভেক্টর যেটা credentialed cross-origin অ্যাটাকে
    // ব্যবহার করা যায় (আক্রমণকারী নিজের ডোমেইনে একটা sandboxed iframe বসিয়ে ব্রাউজারের
    // সেশন কুকি সমেত এই সার্ভারে ক্রেডেনশিয়াল রিকোয়েস্ট পাঠাতে পারত)। এই রিপোতে এমন কোনো
    // বৈধ ফ্লো (নেটিভ WebView শেল, sandboxed callback ইত্যাদি) পাওয়া যায়নি যা "null" origin-এ
    // নির্ভর করে — তাই আর সেটা আলাদা করে অনুমোদন করা হচ্ছে না, ডিফল্ট allow-list আচরণেই পড়বে
    // (অর্থাৎ প্রত্যাখ্যাত হবে)।
    return callback(null, isAllowedOrigin(origin, { allowMissing: true }));
  },
  credentials: true, // session cookie পাঠাতে/পেতে দরকার
  methods: ['GET', 'POST', 'PUT', 'DELETE', 'OPTIONS'],
  allowedHeaders: ['Content-Type', 'Authorization', 'X-Requested-With', 'Accept'],
}));
app.disable('x-powered-by');
let sessionStore;
const redisEnabled = String(process.env.REDIS_ENABLED || 'true').toLowerCase() !== 'false';
const useRedisSession = process.env.SESSION_STORE_TYPE === 'redis' || (redisEnabled && process.env.REDIS_URL && process.env.SESSION_STORE_TYPE !== 'postgres');

if (useRedisSession && process.env.REDIS_URL) {
  try {
    const { createRedisSessionStore } = require('./services/sessionStore');
    // ioredis ক্লায়েন্ট connect-redis ১০-এর আশা করা API-তে অ্যাডাপ্ট করা হয় (services/sessionStore.js)
    sessionStore = createRedisSessionStore(process.env.REDIS_URL, { prefix: 'livo:sess:' }).store;
    console.log('✅ Express session store: Redis (connect-redis)');
  } catch (err) {
    console.warn('⚠️ connect-redis initialization failed, falling back to PostgreSQL session store:', err.message);
  }
}

if (!sessionStore) {
  sessionStore = process.env.DATABASE_URL ? new pgSession({
    pool: pool,
    tableName: 'user_sessions',
    createTableIfMissing: true
  }) : undefined;
  if (sessionStore) {
    console.log('✅ Express session store: PostgreSQL (connect-pg-simple)');
  }
}

require('./services/sessionStore').setActiveSessionStore(sessionStore); // সেশন বাতিলের সময় সক্রিয় স্টোর থেকেও মোছার জন্য

const isProd = process.env.NODE_ENV === 'production';

// store না থাকলে express-session নীরবে MemoryStore ব্যবহার করে — একাধিক ইনস্ট্যান্স
// বা রিস্টার্টে সব সেশন হারায়, অর্থাৎ ব্যবহারকারী "কিছুক্ষণ পরপর" লগআউট হয়।
// প্রোডাকশনে এটা নীরবে চলতে দেওয়া যাবে না।
if (isProd && !sessionStore) {
  console.error('❌ প্রোডাকশনে session store নেই — MemoryStore-এ সেশন টিকবে না। DATABASE_URL সেট করুন।');
  process.exit(1);
}

// rolling: true — প্রতি রিকোয়েস্টে মেয়াদ বাড়ে, তাই সক্রিয় ব্যবহারকারী কখনো কাটা
// পড়ে না; কেবল টানা ৩০ দিন নিষ্ক্রিয় থাকলেই সেশন শেষ হয়। অ্যাডমিন সেশনও একই
// নিয়মে চলে — "চিরকাল" নয়, কারণ ল্যাপটপ/কুকি চুরি হলে অসীম সেশন মানে অনির্দিষ্টকাল
// অ্যাক্সেস (সিদ্ধান্ত: মালিকের "লগআউট না চাপলে লগইন থাকবে" চাহিদা পূরণ হয়,
// শুধু নিষ্ক্রিয়তার একটা সীমা থাকে)।
const SESSION_MAX_AGE_MS = 30 * 24 * 60 * 60 * 1000;
const sessionMiddleware = session({
  store: sessionStore,
  secret: SESSION_SECRET,
  // proxy: true — `secure` কুকি বসানো X-Forwarded-Proto হেডারের উপর নির্ভর করে, 'trust proxy'
  // hop সংখ্যা ঠিক না থাকলেও। hop ভুল হলে (Cloudflare + Render = ২) express-session
  // `req.secure` false দেখে Secure কুকি বসাতেই অস্বীকার করত — ফলে কোনো কুকিই যেত না এবং
  // প্রতিটা রিকোয়েস্টে ইউজার/অ্যাডমিন "লগআউট" ও CSRF টোকেন মিসম্যাচ দেখত।
  proxy: true,
  resave: false,
  saveUninitialized: false,
  rolling: true,
  cookie: {
    maxAge: SESSION_MAX_AGE_MS,
    httpOnly: true,
    secure: isProd,
    sameSite: 'lax'
  }
});
app.use(sessionMiddleware);
app.use(cookieParser());

// স্থায়ী সেশন + silent token refresh: সেশন কুকি হারালে HttpOnly রিফ্রেশ কুকি থেকে নিঃশব্দে সেশন
// পুনরুদ্ধার, আর টোকেন মেয়াদ ফুরানোর আগেই ব্যাকএন্ডে রোটেশন। session ও cookieParser-এর পরে, csrf/রুটের আগে।
const persistentSession = require('./middleware/persistentSession');
app.use(persistentSession.persistentSessionMiddleware);

// session middleware রেডি হওয়ার পর socket.io ইনিশিয়ালাইজ করা হচ্ছে,
// যাতে socket connection-এও একই লগইন session ব্যবহার করে ইউজার/অ্যাডমিন যাচাই করা যায়
const ioInstance = initSocket(server, sessionMiddleware);
// notifications-এর রিয়েল-টাইম push (services/notify.js) একই io ইনস্ট্যান্স ব্যবহার করবে,
// যাতে notifyUser/broadcastToAllUsers/emitBadgeUpdate সরাসরি ইউজারের সকেট রুমে পৌঁছাতে পারে
require('./services/notify').initNotifyIo(ioInstance);

app.use(flash());
app.use(sentryService.userContextMiddleware); // লগইন করা থাকলে Sentry ইভেন্টে ইউজার কনটেক্সট যোগ হবে

const RedisRateLimitStore = require('./services/redisRateLimitStore');
const { LIMITS: RL, userOrIpKey, generalMax, ipKey, IP_CEILINGS, loginAccountIpKey, loginRequestWasSuccessful } = require('./middleware/rateLimitPolicy');
const { loginSoftChain } = require('./middleware/loginLimiters');

// A2: লগইন লিমিটার শুধু *ব্যর্থ* চেষ্টা গোনে (skipSuccessfulRequests + res.locals.loginSucceeded, routes/auth.js ও
// routes/admin.js সঠিক ক্রেডেনশিয়ালে markLoginSuccess() ডাকে) এবং কী = অ্যাকাউন্ট+IP। আগে প্রতিটা POST গোনা হতো আর
// কী ছিল শুধু অ্যাকাউন্ট — ভিকটিমের ফোন/ইমেইল নিয়ে স্প্যাম করে আসল মালিককে ১৫ মিনিট আটকানো যেত।
// max: ১০ (অ্যাকাউন্ট+IP) ও ১০০ (প্রতি-IP) অপরিবর্তিত — ঢিলা করা নিষেধ। GET/HEAD গোনা হয় না (আগের মতো)।
// অ্যাকাউন্ট-ব্যাপী (সব IP) নরম সীমা: middleware/loginLimiters.js (CAPTCHA+দেরি, কখনো ব্লক নয়)।
const loginLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  keyGenerator: loginAccountIpKey,
  max: 10,
  message: (req) => tr(req, 'common_rate_limited_15m'),
  skip: (req) => req.method === 'GET' || req.method === 'HEAD',
  skipSuccessfulRequests: true,
  requestWasSuccessful: loginRequestWasSuccessful,
  standardHeaders: true,
  legacyHeaders: false,
  store: new RedisRateLimitStore('rl:login:acctip:')
});

// Step 3 A2: প্রতি-IP ছাদ — শেয়ার্ড মোবাইল/CGNAT IP-তে অনেক ইউজার একে অপরকে আটকাবে না (শুধু ব্যর্থ চেষ্টা গোনে)।
const loginIpCeilingLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 100,
  keyGenerator: ipKey,
  message: (req) => tr(req, 'common_rate_limited_15m'),
  skip: (req) => req.method === 'GET' || req.method === 'HEAD',
  skipSuccessfulRequests: true,
  requestWasSuccessful: loginRequestWasSuccessful,
  standardHeaders: true,
  legacyHeaders: false,
  store: new RedisRateLimitStore('rl:login:ip:')
});

// রেজিস্ট্রেশনে বিদ্যমান অ্যাকাউন্ট নেই — আগের কড়া প্রতি-IP ১০/১৫মি-ই থাকল
const registerLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 10,
  keyGenerator: ipKey,
  message: (req) => tr(req, 'common_rate_limited_15m'),
  skip: (req) => req.method === 'GET' || req.method === 'HEAD',
  standardHeaders: true,
  legacyHeaders: false,
  store: new RedisRateLimitStore('rl:register:')
});

// সাধারণ লিমিট: লগইন করা ইউজার → ইউজার ID দিয়ে (u:<id>), অ্যানোনিমাস → IP দিয়ে। session middleware
// এর আগে মাউন্ট হয়েছে (উপরে), তাই req.session.user এখানে পাওয়া যায়। (আগে: ৩০০/১৫মি প্রতি IP — CGNAT-এ অপর্যাপ্ত)
const generalLimiter = rateLimit({
  windowMs: RL.general.windowMs,
  limit: generalMax, // লগইন করা → LIMITS.general.userMax, অ্যানোনিমাস → LIMITS.general.anonIpMax
  keyGenerator: userOrIpKey,
  standardHeaders: true,
  legacyHeaders: false,
  // RATE_LIMIT_GENERAL_STORE=memory: এই সবচেয়ে ব্যস্ত (প্রতি রিকোয়েস্টে) লিমিটার প্রতি-ইনস্ট্যান্স মেমরিতে চলে — Redis কমান্ড খরচ নেই।
  // লগইন/রেজিস্ট্রেশন/আর্থিক/পেমেন্ট লিমিটার সবসময় Redis-এ থাকে। ডিফল্ট: redis (আগের আচরণ)।
  store: process.env.RATE_LIMIT_GENERAL_STORE === 'memory' ? undefined : new RedisRateLimitStore('rl:general:')
});

// ডিপোজিট/উইথড্র/কার্ড/পাসওয়ার্ড — টাকা-সংক্রান্ত ও অ্যাকাউন্ট-সংবেদনশীল রুটে কড়া রেট-লিমিট
// কী: ইউজার ID (এই রুটগুলো লগইন-আবশ্যক), নইলে IP। সীমা অপরিবর্তিত: প্রতি অ্যাকাউন্টে ২০/১৫মি।
const financialLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 20,
  // পেজ দেখা আর পেজের নিজের ১৫-সেকেন্ডের পোল (GET) গোনা হয় না — শুধু সাবমিট (POST) গোনা হয়
  skip: (req) => req.method === 'GET' || req.method === 'HEAD',
  keyGenerator: userOrIpKey,
  message: (req) => tr(req, 'common_rate_limited'),
  standardHeaders: true,
  legacyHeaders: false,
  store: new RedisRateLimitStore('rl:financial:')
});

app.use(generalLimiter);

// এই তিনটে রুট ইচ্ছাকৃতভাবে generalLimiter-এর *পরে*। tests/security/
// supplyChainAndAbuse.test.js একটা রিগ্রেশন গার্ড রাখে: /csp-report ছাড়া
// কোনো রুট যেন গ্লোবাল রেট-লিমিটারের আগে মাউন্ট না হয়। আগের সংস্করণে
// এগুলো static-এর আগে বসানো ছিল বলে সেই গার্ডটা ভাঙত।
//
// robots.txt ও sitemap.xml আর public/-এ নেই (মুছে ফেলা হয়েছে), তাই
// express.static ওদের ধরে না এবং এখানে পৌঁছাতে সমস্যা নেই। কিন্তু
// service-worker.js-এর সোর্স ফাইলটা static-এর নাগালে থাকলে static-ই আগে
// সাড়া দিত এবং __ASSET_VERSION__ প্রতিস্থাপিত না হয়েই চলে যেত — তাই
// সোর্সটা public/ থেকে assets/-এ সরানো হয়েছে।

// service-worker.js স্ট্যাটিক ফাইল হিসেবে সার্ভ করলে CACHE_NAME-এ ডিপ্লয় ভার্সন
// বসানো যায় না। তাই এখানে ফাইলটা পড়ে প্লেসহোল্ডার প্রতিস্থাপন করা হয়।
// SW ফাইল নিজে কখনো ক্যাশ করা হয় না — নাহলে নতুন SW কখনো ইনস্টল হতো না।
// প্রোডাকশনে মিনিফাই করা কপি (scripts/buildClientJs.js), না থাকলে আসল সোর্স
const swBuiltPath = path.join(__dirname, 'build', 'assets', 'service-worker.js');
const swPath = (SERVE_BUILT_JS && fs.existsSync(swBuiltPath))
  ? swBuiltPath
  : path.join(__dirname, 'assets', 'service-worker.js');
app.get('/service-worker.js', (req, res) => {
  fs.readFile(swPath, 'utf8', (err, source) => {
    if (err) return res.status(404).end();
    res.type('application/javascript')
      .set('Cache-Control', 'no-cache, no-store, must-revalidate')
      .send(source.replace(/__ASSET_VERSION__/g, ASSET_VERSION));
  });
});

// robots.txt ও sitemap.xml আগে public/-এ স্ট্যাটিক ফাইল ছিল, যাতে হোস্টনেম
// হার্ডকোড করা — কাস্টম ডোমেইনে গেলে দুটোই নীরবে ভুল ডোমেইন নির্দেশ করত।
// এখন চলমান বেস-ইউআরএল থেকে জেনারেট হয়, তাই ডোমেইন বদলালেও কিছু করতে হয় না।
const SITEMAP_ENTRIES = [
  { path: '/',            changefreq: 'daily',   priority: '1.0' },
  { path: '/promotions',  changefreq: 'daily',   priority: '0.8' },
  { path: '/login',       changefreq: 'monthly', priority: '0.5' },
  { path: '/register',    changefreq: 'monthly', priority: '0.7' },
  { path: '/help-center', changefreq: 'weekly',  priority: '0.5' },
  { path: '/terms',       changefreq: 'yearly',  priority: '0.3' },
  { path: '/privacy',     changefreq: 'yearly',  priority: '0.3' },
  { path: '/sports',      changefreq: 'daily',   priority: '0.9' },
  { path: '/matches',     changefreq: 'daily',   priority: '0.9' },
  { path: '/news',        changefreq: 'daily',   priority: '0.6' },
  { path: '/tournaments', changefreq: 'weekly',  priority: '0.6' },
  { path: '/rules',       changefreq: 'yearly',  priority: '0.3' }
];

app.get('/sitemap.xml', (req, res) => {
  const base = getBaseUrl(req);
  const urls = SITEMAP_ENTRIES.map(e =>
    `  <url>\n    <loc>${base}${e.path}</loc>\n    <changefreq>${e.changefreq}</changefreq>\n    <priority>${e.priority}</priority>\n  </url>`
  ).join('\n');
  res.type('application/xml').send(
`<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${urls}
</urlset>
`);
});

app.get('/robots.txt', (req, res) => {
  const base = getBaseUrl(req);
  res.type('text/plain').send(
`User-agent: *
Allow: /
Allow: /promotions
Allow: /login
Allow: /register
Allow: /terms
Allow: /privacy
Allow: /help-center

# ব্যক্তিগত/অ্যাডমিন/API রুট ইনডেক্স করা থেকে বিরত রাখা হলো
Disallow: /admin
Disallow: /profile
Disallow: /api/
Disallow: /coins
Disallow: /notifications
Disallow: /payment
Disallow: /leaderboard

Sitemap: ${base}/sitemap.xml
`);
});

app.use('/login', loginIpCeilingLimiter, loginLimiter);
// নরম (ব্লক করে না) — CAPTCHA+দেরি পতাকা বসায়। হার্ড limiter-এর *পরে*, তাই একটা IP অ্যাকাউন্ট-ব্যাপী কাউন্টারে সর্বোচ্চ ১০ যোগ করতে পারে
app.use('/login', ...loginSoftChain);
app.use('/register', registerLimiter);
app.use('/admin/login', loginIpCeilingLimiter, loginLimiter);
app.use('/admin/login', ...loginSoftChain);
app.use('/payment/deposit', financialLimiter);
app.use('/payment/withdraw', financialLimiter);
app.use('/profile/add-bank-card', financialLimiter);
app.use('/profile/change-password', financialLimiter);
app.use('/profile/update', financialLimiter);
app.use('/profile/update-personal', financialLimiter);

// ভাষা সেটিং
const LOCALES_DIR = path.join(__dirname, 'locales');
function loadTranslations() {
  return {
    bn: JSON.parse(fs.readFileSync(path.join(LOCALES_DIR, 'bn.json'), 'utf8')),
    en: JSON.parse(fs.readFileSync(path.join(LOCALES_DIR, 'en.json'), 'utf8'))
  };
}
let translations = loadTranslations();
function refreshTranslationsCache() { translations = loadTranslations(); }
app.set('refreshTranslationsCache', refreshTranslationsCache);
app.set('getTranslations', () => translations);

app.get('/lang/:code', (req, res) => {
  const chosen = req.params.code === 'en' ? 'en' : 'bn';
  req.session.lang = chosen;
  // লগইন করা থাকলে পছন্দটা users.preferred_language-এ লেখা হয়, যাতে সেশন শেষ
  // হলে বা অন্য ডিভাইস থেকে লগইন করলেও ভাষা মনে থাকে (আগে শুধু সেশনে থাকত,
  // তাই প্রতিবার লগইনে ডিফল্টে ফিরে যেত)। লেখাটা fire-and-forget —
  // ডেটাবেস সাময়িকভাবে না পেলেও ভাষা বদলানো ব্যর্থ হবে না, শুধু persist হবে না।
  // `chosen` উপরের লাইনেই দুটো আক্ষরিক মানে সীমাবদ্ধ, তাই ক্লায়েন্টের কাঁচা
  // ইনপুট কখনো কলামে পৌঁছায় না (কলামে CHECK constraint-ও আছে)।
  if (req.session.user && req.session.user.id) {
    pool.query('UPDATE users SET preferred_language = $1 WHERE id = $2', [chosen, req.session.user.id])
      .catch((e) => console.error('preferred_language save failed:', e.message));
  }
  // Referer সম্পূর্ণভাবে ক্লায়েন্ট-নিয়ন্ত্রিত। আগে এটা সরাসরি res.redirect()-এ বসানো হতো,
  // ফলে `/lang/en` একটা open redirect ছিল — Referer হিসেবে https://evil.example.com,
  // //evil.example.com বা javascript: স্কিম পাঠালে ব্রাউজার সেখানেই চলে যেত (যাচাই করা হয়েছে)।
  // utils/redirectBack.js-এর backUrl() আগে থেকেই এই সমস্যার নিরাপদ সমাধান রাখে
  // (same-host যাচাই, protocol-relative ও non-http স্কিম প্রত্যাখ্যান), তাই নতুন কিছু
  // না বানিয়ে সেটাই পুনর্ব্যবহার করা হলো। বৈধ সাইট-অভ্যন্তরীণ Referer আগের মতোই কাজ করে।
  res.redirect(backUrl(req, '/'));
});

// লগইনের পরে সেভ করা ভাষা পছন্দ ফিরিয়ে আনা।
//
// প্রতিটি লগইন পথে (সাধারণ লগইন, রেজিস্ট্রেশন, Google OAuth, অ্যাডমিন লগইন,
// অ্যাডমিন 2FA) আলাদা করে কোড বসানোর বদলে এখানে একটাই মিডলওয়্যার — কারণ
// regenerateSession() লগইনের সময় সেশন খালি করে দেয়, ফলে নিচের ফ্ল্যাগটাও মুছে
// যায় এবং পছন্দটা ঠিক একবার আবার পড়া হয়।
//
// সেশনে প্রতি লগইনে একবারই query চলে (langRestored ফ্ল্যাগ), তাই এটা প্রতি
// রিকোয়েস্টে ডেটাবেস চাপ বাড়ায় না। ব্যর্থ হলে চুপচাপ এগিয়ে যায় — ভাষা পছন্দ
// পড়তে না পারা কখনো পেজ লোড আটকাবে না।
//
// অগ্রাধিকার: সেশনে ইতিমধ্যে ভাষা থাকলে (এই সেশনেই ব্যবহারকারী সুইচ করেছেন)
// সেটাই জেতে; নাহলে ডেটাবেসের পছন্দ; কোনোটাই না থাকলে সাইটের ডিফল্ট।
app.use(async (req, res, next) => {
  if (!req.session || !req.session.user || !req.session.user.id) return next();
  if (req.session.langRestored) return next();
  req.session.langRestored = true;
  if (req.session.lang) return next();
  try {
    const r = await pool.query('SELECT preferred_language FROM users WHERE id = $1', [req.session.user.id]);
    const pref = r.rows[0] && r.rows[0].preferred_language;
    if (pref === 'bn' || pref === 'en') req.session.lang = pref;
  } catch (e) {
    console.error('preferred_language load failed:', e.message);
  }
  next();
});

app.post('/announcements/:id/dismiss', async (req, res) => {
  try {
    const { dismiss } = require('./services/announcements');
    await dismiss(req.params.id, req.session.user ? req.session.user.id : null);
    res.json({ ok: true });
  } catch (e) { res.json({ ok: false }); }
});

app.use((req, res, next) => {
  res.locals.baseUrl = req.protocol + '://' + req.get('host');
  res.locals.user = req.session.user || null;
  res.locals.success = req.flash('success');
  res.locals.error = req.flash('error');
  // views/partials/head.ejs ফ্ল্যাশ মেসেজ ইনলাইন <script>-এ নিরাপদে বসানোর জন্য এটা ব্যবহার করে।
  // আগে JSON.stringify(String(value)) করত — array/object পাঠালে String() সেটাকে "[object Object],..."
  // এ ভেঙে ফেলত (analytics.ejs, kyc.ejs, payment/admin.ejs, profile/wheel.ejs ভাঙত)। এখন value-টা
  // সরাসরি JSON.stringify হয় (array/object/string/number সব ঠিকভাবে সিরিয়ালাইজ হয়), আর
  // </script>, <!--, লাইন-সেপারেটর ক্যারেক্টার escape করা হয় যাতে JSON স্ট্রিং-এর ভেতরের কোনো
  // ইউজার/অ্যাডমিন কনটেন্ট দিয়ে <script> ব্লক ভাঙা বা HTML ইনজেক্ট করা না যায়।
  // সিঙ্গল কোট escape করা হয় — সিঙ্গল-কোটেড অ্যাট্রিবিউটে বসানো হলে যেন
  // অ্যাট্রিবিউট ভেঙে বেরোনো না যায়।
  //
  // ডাবল কোট ইচ্ছাকৃতভাবে escape করা হয় *না*। অডিট নোটে `"` → \u0022-এর
  // পরামর্শ ছিল, কিন্তু সেটা ভুল: এই ফাংশনের আউটপুট
  // `<script type="application/json">` ব্লকে বসে এবং ব্রাউজার সেটা
  // JSON.parse করে। JSON-এ ডাবল কোট কাঠামোগত ডেলিমিটার — সেগুলো
  // \u0022 করে দিলে গোটা ডকুমেন্টই অবৈধ JSON হয়ে যায় এবং প্রতিটা কনফিগ
  // ব্লক নীরবে খালি হয়ে যায়। (মাপা: tests/render/sharedBetEngine.test.js
  // তখন লাল হয় — বাজি ইঞ্জিনের সব এরর বার্তা "undefined" হয়ে যায়।)
  //
  // ডাবল-কোটেড অ্যাট্রিবিউটে JSON বসানোর দরকার হলে সেটা অ্যাট্রিবিউট
  // লেভেলে HTML-escape করতে হবে, এখানে নয়।
  res.locals.jsonScriptSafe = (value) => JSON.stringify(value === undefined ? null : value)
    .replace(/</g, '\\u003c')
    .replace(/>/g, '\\u003e')
    .replace(/&/g, '\\u0026')
    .replace(/'/g, '\\u0027')
    .replace(/\u2028/g, '\\u2028')
    .replace(/\u2029/g, '\\u2029');
  // views/news-detail.ejs আগে একটা কখনো সংজ্ঞায়িত না-হওয়া escapeHtml() কল করত (ReferenceError,
  // প্রতিটা /news/:id ভিজিটে 500 ক্র্যাশ করত)। এটা একটা প্রকৃত HTML-escape ফাংশন — <%- %>-এর
  // ভেতরে raw HTML বসানোর আগে ব্যবহারকারী/admin-লেখা কনটেন্ট নিরাপদ করতে।
  res.locals.escapeHtml = (value) => String(value == null ? '' : value)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');

  // ডিভাইস "last activity" আপডেট — থ্রটলড, নন-ব্লকিং, লগইন করা ইউজারের জন্যই শুধু
  if (req.session && req.session.user) {
    touchDeviceActivity(req).catch(() => {});
  }

  const lang = req.session.lang === 'en' ? 'en' : 'bn';
  const t_func = (key) => translations[lang][key] || key;
  // Proxy allow both t('key') and t.key
  res.locals.t = new Proxy(t_func, {
    get: (target, prop) => translations[lang][prop] || prop
  });
  // পুরস্কার মোডালের লেবেল (rm_*): t একটা Proxy, তাই টেমপ্লেটে Object.keys(t) খালি আসে। এখানে
  // সরাসরি অনুবাদ টেবিল থেকে rm_ কী-গুলো বের করা হয় (views/partials/reward-modal-assets.ejs ব্যবহার করে)।
  res.locals.rmLabels = Object.keys(translations[lang]).reduce((acc, k) => {
    if (k.indexOf('rm_') === 0) acc[k] = translations[lang][k];
    return acc;
  }, {});
  // রুট হ্যান্ডলারের জন্য একই অনুবাদক। res.locals.t শুধু টেমপ্লেটে পাওয়া যায়, কিন্তু
  // req.flash()/res.json()-এর মেসেজগুলো রুটেই তৈরি হয় — সেগুলো যেন ইউজারের নির্বাচিত
  // ভাষায় যায়, তাই req.t() যোগ করা হলো। ব্যবহার: req.flash('success', req.t('key'))
  req.t = t_func;
  req.lang = lang;
  res.locals.lang = lang;
  res.locals.siteName = 'Bet420';
  // টেলিগ্রাম চ্যানেল ও ফেসবুক গ্রুপের লিংক (utils/communityLinks.js)
  res.locals.communityLinks = getCommunityLinks();
  // views/partials/head.ejs এটা দেখে সিদ্ধান্ত নেয় পেজটা noindex হবে কি না।
  // req.path ব্যবহার করা হয় (query string ছাড়া), কারণ সিদ্ধান্তটা রুট
  // নিয়ে, প্যারামিটার নিয়ে নয়।
  res.locals.currentPath = req.path || '';
  // canonical/og:url-এর জন্য query-string ছাড়া পাথ। হোমপেজে '/' নয়, খালি স্ট্রিং —
  // তাতে baseUrl-এর সাথে জোড়া লাগলে "https://host/" হয়, ডাবল স্ল্যাশ হয় না।
  res.locals.canonicalPath = req.path === '/' ? '/' : req.path.replace(/\/+$/, '');

  const pathParts = req.path.split('/').filter(Boolean);
  let page = 'home';
  if (pathParts.length > 0) {
    if (pathParts[0] === 'extra') page = pathParts[1] || 'home';
    else page = pathParts[0];
  }
  res.locals.currentPage = page;

  if (!req.path.startsWith('/admin')) {
    const { getAllActiveForUser } = require('./services/announcements');
    getAllActiveForUser(req.session.user || null)
      .then(list => { res.locals.activeAnnouncements = list; next(); })
      .catch(() => { res.locals.activeAnnouncements = []; next(); });
    return;
  }
  res.locals.activeAnnouncements = [];
  next();
});

// হোমপেজের পপআপ (স্লাইড + ফ্রেম + সময়) — অ্যাডমিন প্যানেল (/admin/popups) থেকে নিয়ন্ত্রিত।
// শুধু GET / -এ লোড হয়; ব্যর্থ হলে null (ক্লায়েন্ট আগের ডিফল্টে ফিরে যায়)।
app.use(async (req, res, next) => {
  if (req.method !== 'GET' || req.path !== '/') return next();
  try {
    res.locals.promoPopup = await require('./services/promoPopup').getPublicConfig(req.lang);
  } catch (err) {
    console.error('promoPopup config error:', err.message);
    res.locals.promoPopup = null;
  }
  next();
});

// ফিচার ফ্ল্যাগ → res.locals.features, যাতে নেভিগেশন/বাটন বন্ধ ফিচারের জন্য
// লুকানো যায়। এটা শুধু UI স্তর; আসল প্রয়োগ requireFeature() মিডলওয়্যারে
// (middleware/featureGate.js) — শুধু বাটন লুকিয়ে কিছু বন্ধ করা হয় না।
// অ্যাডমিন প্যানেল বাদ: অ্যাডমিনকে বন্ধ ফিচারও ম্যানেজ করতে দিতে হবে।
// এজেন্ট-ইউজার (users.agent_id) — সীমিত সাইট: বন্ধ জায়গা আটকায়, req.agentUser বসায়।
// ফিচার-লোকালের আগে, যাতে তাদের নেভিগেশন থেকেও বন্ধ ফিচার লুকায়।
app.use(require('./middleware/agentUserGuard').agentUserGuard);

app.use((req, res, next) => {
  if (req.path.startsWith('/admin')) return next();
  return require('./middleware/featureGate').attachFeatureLocals(req, res, next);
});

// /payment/admin/* ও /chat/admin ও admin-layout.ejs রেন্ডার করে, তাই সেগুলোরও
// সাইডবার ডেটা দরকার (নাহলে ওই পেজে নেভিগেশন খালি আসত)।
app.use(['/payment/admin', '/chat/admin'], require('./middleware/adminNavLocals').adminNavLocals);

app.get('/health', async (req, res) => {
  try {
    const { liveness } = require('./services/healthCheck');
    const data = await liveness();
    res.status(200).json(data);
  } catch (err) {
    res.status(200).json({ status: 'ok' }); // liveness সবসময় 200
  }
});

// ==================== ব্রেক-গ্লাস: এক-বারের admin রিকভারি ====================
// Render-এর Free Plan-এ Shell/SSH নেই, তাই reset-admin.js সরাসরি চালানো যায় না — এই রুটটা
// সেই ঘাটতি পূরণ করে। কিন্তু এটা একটা চরম প্রিভিলেজ বাউন্ডারি, তাই কড়া শর্ত:
//
//   * ডিফল্টভাবে সম্পূর্ণ নিষ্ক্রিয় — ADMIN_RESET_TOKEN সেট না থাকলে রুট রেজিস্টারই হয় না।
//   * টোকেন যথেষ্ট দীর্ঘ না হলে (>= 32 ক্যারেক্টার) প্রোডাকশনে fail-closed — রুট নিষ্ক্রিয়।
//   * state পরিবর্তন শুধু POST-এ; GET শুধু একটা নিশ্চিতকরণ ফর্ম দেখায়, কিছু বদলায় না।
//     (আগে GET-ই সরাসরি admin বদলে দিত — লিংক প্রি-ফেচ/ক্রল/ইতিহাস থেকেই ট্রিগার সম্ভব ছিল।)
//   * ব্যর্থ চেষ্টা রেট-লিমিটেড; সফল/ব্যর্থ দুটোই IP-সহ audit log-এ যায়।
//   * পুরনো অ্যাডমিনদের আর ডিমোট করা হয় না (নিচে বিস্তারিত) — লকআউট ঝুঁকি সরানো হলো।
//   * আগের /internal/reset-admin/status রুটটা সম্পূর্ণ মুছে ফেলা হয়েছে: সেটা টোকেনধারীকে
//     NEW_ADMIN_EMAIL-এর পুরো মান, পাসওয়ার্ডের দৈর্ঘ্য, DB role এবং "এই পাসওয়ার্ডটা DB-র
//     হ্যাশের সাথে মেলে কিনা" — অর্থাৎ একটা কার্যকর পাসওয়ার্ড অরাকল — দিয়ে দিত। রিকভারির
//     জন্য এর কোনো প্রয়োজন নেই।
if (process.env.ADMIN_RESET_TOKEN) {
  const crypto = require('crypto');
  const RESET_TOKEN = String(process.env.ADMIN_RESET_TOKEN).trim();
  const MIN_TOKEN_LEN = 32;

  if (RESET_TOKEN.length < MIN_TOKEN_LEN && process.env.NODE_ENV === 'production') {
    // fail-closed: দুর্বল টোকেন মানে কার্যত কোনো সুরক্ষা নেই। নীরবে দুর্বল ডিফল্ট মেনে নেওয়ার
    // বদলে রুটটাই রেজিস্টার করা হচ্ছে না, এবং কারণটা লগে স্পষ্ট করে বলা হচ্ছে (টোকেন ছাড়া)।
    console.error(
      `[security] ADMIN_RESET_TOKEN কমপক্ষে ${MIN_TOKEN_LEN} ক্যারেক্টার হতে হবে — ` +
      'বর্তমান মান খুব ছোট, তাই /internal/reset-admin নিষ্ক্রিয় রাখা হলো।'
    );
  } else {
    const { logEvent } = require('./services/auditLog');

    // ব্রুট-ফোর্স বাধা — টোকেন অনুমান করার চেষ্টা সীমিত করা। ব্যর্থ ও সফল দুই ধরনের
    // রিকোয়েস্টই গোনা হয়, কারণ এই এন্ডপয়েন্ট কখনোই বারবার কল হওয়ার কথা নয়।
    const resetAdminLimiter = rateLimit({
      windowMs: 60 * 60 * 1000,
      max: 5,
      standardHeaders: true,
      legacyHeaders: false,
      handler: (req, res) => res.status(404).send('Not found')
    });

    // টোকেন যাচাই — timingSafeEqual, যাতে বাইট-বাই-বাইট তুলনার সময় থেকে টোকেন অনুমান করা
    // না যায়। মান হেডার বা বডি থেকে নেওয়া হয়; query string থেকে নয়, কারণ URL প্রক্সি লগ,
    // Referer হেডার ও ব্রাউজার হিস্ট্রিতে জমা হয়ে যায়।
    function resetAdminTokenOk(req) {
      const raw = req.get('x-admin-reset-token') || (req.body && req.body.token) || '';
      const provided = Buffer.from(String(raw).trim());
      const expected = Buffer.from(RESET_TOKEN);
      return provided.length === expected.length && crypto.timingSafeEqual(provided, expected);
    }

    // GET — কোনো state পরিবর্তন নয়, শুধু নিশ্চিতকরণ ফর্ম। এখানে ইচ্ছাকৃতভাবে কোনো টোকেন
    // যাচাই বা কোনো অ্যাকাউন্ট-স্ট্যাটাস দেখানো হয় না (কোনো তথ্য ফাঁস নেই)।
    app.get('/internal/reset-admin', resetAdminLimiter, (req, res) => {
      res.type('html').send(`<!doctype html><meta charset="utf-8">
<title>Admin recovery</title>
<form method="POST" action="/internal/reset-admin" style="font-family:sans-serif;max-width:32rem;margin:3rem auto">
  <h1 style="font-size:1.1rem">Admin recovery</h1>
  <p>এই অপারেশনটা NEW_ADMIN_EMAIL অ্যাকাউন্টকে admin বানাবে। চালানোর পর
     ADMIN_RESET_TOKEN / NEW_ADMIN_EMAIL / NEW_ADMIN_PASSWORD env var তিনটা মুছে ফেলো।</p>
  <p><label>Reset token<br><input name="token" type="password" autocomplete="off" style="width:100%"></label></p>
  <p><label><input name="confirm" type="checkbox" value="yes"> আমি নিশ্চিত</label></p>
  <button type="submit">Run recovery</button>
</form>`);
    });

    app.post('/internal/reset-admin', resetAdminLimiter, async (req, res) => {
      const auditBase = { req, actorType: 'system', actorUsername: 'ADMIN_RECOVERY', category: 'auth', riskLevel: 'critical' };

      if (!resetAdminTokenOk(req)) {
        // ব্যর্থ চেষ্টাও নিরাপত্তা-প্রমাণ — IP/UA/request-id সহ লগ হয়। রেসপন্স 404,
        // যাতে রুটটার অস্তিত্বই ফাঁস না হয়।
        await logEvent({ ...auditBase, action: 'ADMIN_RECOVERY_DENIED', status: 'failure', details: { reason: 'invalid_token' } });
        return res.status(404).send('Not found');
      }
      if (!req.body || req.body.confirm !== 'yes') {
        await logEvent({ ...auditBase, action: 'ADMIN_RECOVERY_DENIED', status: 'failure', details: { reason: 'not_confirmed' } });
        return res.status(400).type('text/plain').send('নিশ্চিতকরণ চেকবক্সটা টিক করতে হবে।');
      }

      const email = (process.env.NEW_ADMIN_EMAIL || '').trim();
      const password = (process.env.NEW_ADMIN_PASSWORD || '').trim();
      if (!email || !password) {
        return res.status(400).type('text/plain').send('NEW_ADMIN_EMAIL / NEW_ADMIN_PASSWORD environment variable সেট করা নেই।');
      }
      if (password.length < 10) {
        return res.status(400).type('text/plain').send('NEW_ADMIN_PASSWORD কমপক্ষে ১০ অক্ষর হতে হবে।');
      }

      const client = await pool.connect();
      try {
        await client.query('BEGIN');
        const bcrypt = require('bcryptjs');
        const hashed = await bcrypt.hash(password, 10);

        // গুরুত্বপূর্ণ পরিবর্তন: আগে এই রুট প্রথমেই `UPDATE users SET role='user' WHERE role='admin'`
        // দিয়ে বিদ্যমান সব অ্যাডমিনকে ডিমোট করত, তারপর নতুন অ্যাডমিন বসাতে চেষ্টা করত। ওই ক্রমে
        // দ্বিতীয় ধাপ ব্যর্থ হলে সিস্টেমে একজনও অ্যাডমিন থাকত না, আর টোকেন ফাঁস হলে বৈধ
        // অ্যাডমিনকে নীরবে সরিয়ে দেওয়া যেত। এখন কাউকে ডিমোট করা হয় না — লক্ষ্য অ্যাকাউন্টকে
        // শুধু admin করা/তৈরি করা হয়, আর সেটা যাচাই করার পরেই কমিট হয়।
        const existing = await client.query(
          'SELECT id FROM users WHERE LOWER(email) = LOWER($1) ORDER BY (role = \'admin\') DESC, id ASC LIMIT 1',
          [email]
        );
        let targetId, resultLine;
        if (existing.rows.length > 0) {
          targetId = existing.rows[0].id;
          await client.query(
            // deleted_at পরিষ্কার না করলে সফট-ডিলিট করা অ্যাকাউন্টে রিকভারি "সম্পন্ন" বলত,
            // কিন্তু লগইন (admin.deleted_at চেক) নীরবে ব্যর্থ হতো।
            `UPDATE users SET password = $1, role = 'admin', email_verified = true, is_banned = false, deleted_at = NULL WHERE id = $2`,
            [hashed, targetId]
          );
          resultLine = `বিদ্যমান ইউজার #${targetId}-কে admin বানানো হলো।`;
          // রিকভারি = পুরনো সব "remember" টোকেন অকার্যকর (আগের কুকি দিয়ে আর ঢোকা যাবে না)
          await client.query('UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL', [targetId]);
        } else {
          const username = 'admin_' + crypto.randomBytes(4).toString('hex');
          const created = await client.query(
            `INSERT INTO users (username, email, password, role, coins, referral_code, email_verified)
             VALUES ($1, $2, $3, 'admin', 0, $4, true) RETURNING id`,
            [username, email, hashed, username.toUpperCase().slice(0, 8)]
          );
          targetId = created.rows[0].id;
          resultLine = `নতুন admin অ্যাকাউন্ট তৈরি হলো — #${targetId}, username: ${username}`;
        }

        // কমিটের আগে যাচাই: অ্যাকাউন্টটা সত্যিই admin এবং লগইনযোগ্য অবস্থায় আছে তো?
        const verify = await client.query(
          `SELECT role, is_banned, deleted_at, password, email FROM users WHERE id = $1`, [targetId]
        );
        if (!verify.rows[0] || verify.rows[0].role !== 'admin' || verify.rows[0].is_banned || verify.rows[0].deleted_at) {
          throw new Error('replacement admin verification failed');
        }
        // সেভ হওয়া হ্যাশ দিয়ে আসলেই এই পাসওয়ার্ডে লগইন হবে কি না — কমিটের আগেই নিশ্চিত করা
        if (!(await bcrypt.compare(password, verify.rows[0].password))) {
          throw new Error('stored password hash does not match');
        }
        const storedEmail = verify.rows[0].email || email;

        await client.query('COMMIT');
        // অডিট ইভেন্ট ট্রানজ্যাকশনের বাইরে, কমিটের পরে — যাতে rollback হলে ভুল করে
        // "সফল" রেকর্ড না থাকে। শুধু আইডি/ইমেইল যায়, কোনো পাসওয়ার্ড/টোকেন নয়।
        await logEvent({
          ...auditBase, action: 'ADMIN_RECOVERY_EXECUTED', status: 'success',
          details: { targetUserId: targetId, targetEmail: email, demotedExistingAdmins: false }
        });
        require('./services/telegramNotifications').notifySecurityEvent({
          icon: '🚨', title: 'জরুরি অ্যাডমিন রিকভারি (/internal/reset-admin) চালানো হয়েছে',
          fields: [['অ্যাকাউন্ট', `user_id: ${targetId}`]], ip: req.ip
        }).catch(() => {});
        res.type('text/plain').send(
          `সম্পন্ন।\n${resultLine}\n\nবিদ্যমান কোনো অ্যাডমিনকে ডিমোট করা হয়নি।\n` +
          `লগইনে ব্যবহার করবে: ${storedEmail} (ইমেইল দিয়েই লগইন করো) এবং NEW_ADMIN_PASSWORD-এর মান।\n` +
          `এখন /admin/login-এ লগইন করো, তারপর ADMIN_RESET_TOKEN, NEW_ADMIN_EMAIL, NEW_ADMIN_PASSWORD মুছে ফেলো।`
        );
      } catch (err) {
        await client.query('ROLLBACK').catch(() => {});
        console.error('reset-admin route error:', err.message);
        await logEvent({ ...auditBase, action: 'ADMIN_RECOVERY_FAILED', status: 'failure', details: { reason: err.message } });
        // অভ্যন্তরীণ ত্রুটির বার্তা ক্লায়েন্টকে ফেরত দেওয়া হয় না (স্কিমা/অবকাঠামো ফাঁস)।
        res.status(500).type('text/plain').send('ব্যর্থ হয়েছে, কোনো পরিবর্তন হয়নি।');
      } finally {
        client.release();
      }
    });
  }
}

app.get('/ready', async (req, res) => {
  try {
    const { readiness } = require('./services/healthCheck');
    const data = await readiness();
    res.status(200).json(data);
  } catch (err) {
    // /ready অথেন্টিকেশন ছাড়াই পাবলিক (লোড ব্যালান্সার/অর্কেস্ট্রেটর প্রোব)। err.message-এ
    // readiness() থেকে আসা pg কানেকশন এরর থাকে — হোস্ট, পোর্ট, ডেটাবেসের নাম, কখনো
    // ইউজারনেম পর্যন্ত। প্রোবের জন্য স্ট্যাটাস কোডটাই যথেষ্ট, কারণ সার্ভার লগে থাকে।
    console.error('readiness check failed:', err && err.stack ? err.stack : err);
    res.status(503).json({ status: 'not_ready' });
  }
});

app.get('/metrics', requireMetricsAccess, async (req, res) => {
  try {
    if (!appMetrics.enabled) {
      return res.status(503).type('text/plain').send('# metrics disabled: prom-client not installed\n');
    }
    await appMetrics.refreshAsyncMetrics();
    res.set('Content-Type', appMetrics.register.contentType);
    res.end(await appMetrics.register.metrics());
  } catch (err) {
    console.error('[metrics] /metrics endpoint error:', err.message);
    res.status(500).type('text/plain').send('# error collecting metrics\n');
  }
});
app.get('/privacy', (req, res) => res.render('privacy'));
app.get('/terms', (req, res) => res.render('terms'));
app.get('/kyc', (req, res) => res.redirect('/extra/kyc'));
app.get('/rules', (req, res) => res.render('rules'));

// ==================== CSRF সুরক্ষা (Origin যাচাই) ====================
app.use((req, res, next) => {
  if (req.path.startsWith('/payment/sslcommerz/')) return next(); // গেটওয়ে ভিন্ন ডোমেইন থেকে POST করে
  if (!['POST', 'PUT', 'DELETE', 'PATCH'].includes(req.method)) return next();
  const host = req.get('host');
  const origin = req.get('origin');
  // শুধু Origin থাকলে এবং ভুল হলে আটকাবে; একদম না থাকলে ছেড়ে দেবে (নন-ব্রাউজার ক্লায়েন্ট)।
  // কিন্তু Origin থাকা সত্ত্বেও পার্স করা না গেলে (যেমন "null" — sandboxed iframe/data:/file:
  // URL থেকে আসা, যেটা new URL() থ্রো করে) আগে সেটা নিঃশব্দে next()-এ চলে যেত (খালি catch)।
  // অর্থাৎ malformed/"null" Origin দিয়ে এই origin-check কার্যত বাইপাস হয়ে যেত। এখন পার্স করা
  // না গেলে (Origin হেডার পাঠানো হয়েছে কিন্তু বৈধ URL না) আটকে দেওয়া হয় — fail-closed।
  // no-referrer পেজের (CODE_URL_PATHS) নিজের ফর্মে ব্রাউজার "Origin: null" পাঠায়। ওই পাথে, আর ব্রাউজার নিজে
  // same-origin বললে (Sec-Fetch-Site জাল করা যায় না), সিদ্ধান্ত নিচের CSRF টোকেন যাচাইয়ের ওপর ছাড়া হয়।
  if (origin === 'null' && req.get('sec-fetch-site') === 'same-origin' &&
      CODE_URL_PATHS.some((p) => req.path.startsWith(`${p}/`))) return next();
  if (origin) {
    let parsedHost;
    try {
      parsedHost = new URL(origin).host;
    } catch (e) {
      return res.status(403).send('Invalid request origin');
    }
    if (parsedHost !== host) {
      return res.status(403).send('Invalid request origin');
    }
  }
  return next();
});

// ==================== রিকোয়েস্ট-body-তে আক্রমণ (services/securityShield.js) ====================
// log4shell, PHP কোড, SQL injection (UNION SELECT/information_schema), সিস্টেম ফাইল, prototype pollution —
// ধরা পড়লে সাথে সাথে IP ব্লক + Telegram। শুধু গুরুতর নকশা, তাই সাধারণ লেখা ভুলে ব্লক হয় না।
// টাকা/প্রোভাইডারের কলব্যাক পাথ বাদ; লগইন করা অ্যাডমিনও বাদ (অ্যাডমিন পেজে কোড/HTML থাকতে পারে)।
app.use(async (req, res, next) => {
  if (req.method === 'GET' || req.method === 'HEAD' || req.method === 'OPTIONS') return next();
  const shield = require('./services/securityShield');
  if (require('./middleware/edgeFirewall').NEVER_BAN_RE.test(String(req.path || '/'))) return next();
  const u = req.session && req.session.user;
  if (u && (u.role === 'admin' || u.role === 'superadmin' || u.isAdmin)) return next();
  const hit = shield.classifyBody(req.body);
  if (!hit) return next();
  const r = await shield.report(req, { reason: `ফর্ম/API-তে আক্রমণ (${hit.reason})`, severity: hit.severity, detail: req.path });
  res.set('Connection', 'close');
  return res.status(r.banned ? 403 : 400).end();
});

// ==================== CSRF টোকেন সুরক্ষা (Synchronizer Token Pattern) ====================
const { csrfProtection } = require('./middleware/csrf');
app.use(csrfProtection);

// দীর্ঘক্ষণ খোলা ট্যাব/bfcache থেকে ফিরে আসা পেজের CSRF টোকেন পুরনো হয়ে যেতে পারে
// (লগইনে সেশন রোটেট হলে, বা সেশন রিনিউ হলে)। public/js/csrf-inject.js এই এন্ডপয়েন্ট
// থেকে নতুন টোকেন এনে মেটা ট্যাগ/ফর্ম/ফেচ হেডার আপডেট করে, তাই ইউজারকে পেজ রিফ্রেশ করতে হয় না।
// GET-only, সেশন-বাউন্ড, কখনো ক্যাশ হয় না, আর cross-origin পড়া যায় না (CORS allow-list + SameSite)।
app.get('/csrf-token', (req, res) => {
  res.set('Cache-Control', 'no-store, private');
  res.json({ token: res.locals.csrfToken || null, authenticated: !!(req.session && req.session.user) });
});

// সব ডায়নামিক HTML পেজ no-store — নইলে ব্রাউজার back/forward বা প্রক্সি ক্যাশ থেকে পুরনো
// পেজ (পুরনো CSRF টোকেনসহ) দেখায়, আর ফর্ম সাবমিটে "Invalid or Expired CSRF Token" আসে।
// স্ট্যাটিক ফাইল এর আগেই সার্ভ হয়ে গেছে, তাই তাদের ক্যাশিং অপরিবর্তিত।
app.use((req, res, next) => {
  if (req.method === 'GET' && !res.getHeader('Cache-Control')) {
    res.setHeader('Cache-Control', 'no-store, private');
  }
  next();
});

// ==================== API GATEWAY ====================
app.use(responseHelpers);
app.use(apiGateway);
// =======================================================

// ==================== MAINTENANCE MODE ====================
// অ্যাডমিন প্যানেল, পেমেন্ট গেটওয়ে callback, টেলিগ্রাম webhook, আর স্ট্যাটিক ফাইল
// সবসময় চালু থাকবে — বিস্তারিত middleware/maintenance.js এ।
const { maintenanceMiddleware } = require('./middleware/maintenance');
app.use(maintenanceMiddleware);

// ==================== ROUTES ====================
app.use('/', persistentSession.router); // POST /auth/refresh (CSRF-সুরক্ষিত, গ্লোবাল csrfProtection আগে চলে)
app.use('/', require('./routes/auth'));
app.use('/matches', require('./routes/matches'));
app.use('/my-bets', require('./routes/myBets'));
app.use('/sports', require('./routes/sports'));
app.use('/tournaments', require('./routes/tournaments'));
app.get('/promotions', (req, res) => res.render('promotions', { currentPage: 'promotion' }));

// ==================== Bonus (দৈনিক রিওয়ার্ড ভাউচার) ====================
// প্রতিদিন রাত ১২টায় (Asia/Dhaka) অটোমেটিক রিসেট হয় — সার্ভার থেকে পরবর্তী মধ্যরাতের
// সময় পাঠানো হয়, ক্লায়েন্ট সাইডে প্রতি সেকেন্ডে কাউন্টডাউন আপডেট হয় (views/bonus.ejs দেখুন)।
// বোনাস (লাকি হুইল, সোনার ডিম, রেড কার্ড) এখন প্রোফাইল → Reward Center পেজের ভেতরেই
// ইন্টিগ্রেটেড (দেখুন views/profile/rewards.ejs) — পুরনো /bonus লিংক ওখানেই রিডিরেক্ট করে।
app.get('/bonus', (req, res) => res.redirect('/profile/rewards'));

app.use('/coins', require('./routes/coins'));
app.use('/news', require('./routes/news'));
app.use('/profile', require('./routes/profile'));
app.use('/leaderboard', require('./routes/leaderboard'));
// Server Health — admin.js-এর আগে মাউন্ট (পুরনো broken handler এড়ানো)
app.use('/admin', require('./routes/adminHealthFix'));
app.use('/admin', require('./routes/admin'));
app.use('/admin/games', require('./middleware/auth').isAdmin, require('./routes/adminGames'));
app.use('/admin/tickets', require('./middleware/auth').isAdmin, require('./routes/adminTickets'));
app.use('/admin/telegram', require('./middleware/auth').isAdmin, require('./routes/adminTelegram'));
app.use('/admin/leaderboard', require('./middleware/auth').isAdmin, require('./routes/adminLeaderboard'));
app.use('/admin/agents', require('./routes/adminAgents'));
// এজেন্ট প্যানেল (/ag/<link_code>) — এজেন্টের নিজস্ব লগইন, মূল সাইটের সেশন-ইউজার থেকে আলাদা
app.use('/ag', require('./routes/agentPortal'));
// এজেন্ট-ইউজারের লগইন লিংক (/p/<code>)
app.use('/p', require('./routes/agentUserLogin'));
app.use('/notifications', require('./routes/notifications'));
app.use('/api/ticker', require('./routes/ticker'));
app.use('/help-center', require('./routes/help-center'));
app.use('/payment', require('./routes/payment'));
app.use('/games', require('./routes/games'));
// PHASE 2 — প্রোভাইডার seamless wallet কলব্যাক। ইচ্ছাকৃতভাবে ইউজার-ফেসিং
// রুটের পাশে মাউন্ট করা হয়নি বরং নিজস্ব /provider প্রিফিক্সে: এখানে কোনো
// সেশন, CSRF বা ভাষা-মিডলওয়্যার প্রযোজ্য নয়, অথেন্টিকেশন সম্পূর্ণ আলাদা
// (HMAC + IP allow-list — middleware/providerAuth.js)।
app.use('/provider', require('./routes/providerWallet'));
// PHASE 4 — ইভেন্ট টিকেট (ইউজার ও অ্যাডমিন)।
app.use('/tickets', require('./routes/tickets'));
app.use('/api/admin/feed-update', require('./routes/feedIngest'));
// Live Casino — Live Client Dock API (transfer wallet). Must be mounted before the generic /api router.
app.use('/api/live-casino', require('./routes/liveCasinoRoutes'));
// DB Live admin diagnostics (signature, reachability, sub-merchant status). 404 for non-admins.
app.use('/api/admin/db-live', require('./middleware/auth').isAdminOrNotFound, require('./services/rbac').requirePermission('games_manage'), require('./routes/dbLiveAdmin'));
// DB Gaming — Panda Sports / DB eSports / DB Slots (transfer wallet). Before the generic /api router.
app.use('/api/db-gaming', require('./routes/dbGaming'));
app.use('/api/admin/db-gaming', require('./middleware/auth').isAdminOrNotFound, require('./services/rbac').requirePermission('games_manage'), require('./routes/dbGamingAdmin'));
app.use('/api/admin/scorpio', require('./middleware/auth').isAdminOrNotFound, require('./services/rbac').requirePermission('games_manage'), require('./routes/scorpioAdmin'));
app.use('/api', require('./routes/api'));
// ==================== OpenAPI / Swagger UI ====================
const swaggerUi = require('swagger-ui-express');
const { swaggerSpec } = require('./services/swagger');
// PHASE 1 fix: আগে `/api/docs` ও `/api/docs.json` দুটোই সম্পূর্ণ unauthenticated
// ছিল — যেকোনো anonymous ব্যক্তি পুরো API surface (প্রতিটি route, parameter,
// auth scheme) পড়ে নিতে পারত, যা attacker-এর reconnaissance কাজ সহজ করে দেয়।
//
// তার চেয়েও গুরুতর: `/api/docs`-এ enforced CSP হেডারটি response থেকে মুছে
// ফেলা হত। উদ্দেশ্য ছিল Swagger UI-এর inline script/style চালানো, কিন্তু ফল
// দাঁড়াত — ওই path-এ enforced CSP সম্পূর্ণ অনুপস্থিত। spec-এর কোনো field বা
// Swagger bundle দিয়ে XSS হলে সেটা শূন্য CSP-র নিচে চলত।
//
// এখন দুই স্তর:
//   ১. Availability — production-এ default বন্ধ। ব্যবসায়িক প্রয়োজন থাকলে
//      ENABLE_API_DOCS=true দিয়ে ইচ্ছাকৃতভাবে খুলতে হয়। বন্ধ থাকলে 404 —
//      403 নয়, কারণ 403 বলে দেয় জিনিসটার অস্তিত্ব আছে।
//   ২. Authorization — খোলা থাকলেও isAdmin। middleware/auth.js-এর isAdmin
//      প্রতি রিকোয়েস্টে DB থেকে role + ban + deleted যাচাই করে, তাই ডিমোট বা
//      ব্যান করা admin-এর পুরনো session কাজ করে না।
//
// CSP আর মুছে ফেলা হয় না। বদলে এই path-এর জন্য একটা scoped policy বসানো হয়:
// Swagger UI-এর যতটুকু inline দরকার ততটুকুই, আর object-src/frame-ancestors
// শক্ত করে বাঁধা। global policy-র চেয়ে এটা সংকীর্ণ, অনুপস্থিত নয়।
// নীতিটা এখন তিন-মোডের, boolean নয়:
//   off    — রুট দুটো নেই-ই (404)
//   admin  — মাউন্ট করা, কিন্তু শুধু যাচাইকৃত admin; বাকিদের জন্য 404
//   public — সম্পূর্ণ খোলা (শুধু dev-এ ইচ্ছাকৃতভাবে চালু করার জন্য)
//
// ডিফল্ট: production → off; অন্যত্র → admin। অর্থাৎ কোনো পরিবেশেই
// anonymous ব্যক্তি spec পড়তে পারে না যদি না কেউ স্পষ্ট করে public লেখে।
// পুরনো ENABLE_API_DOCS=true এখনো কাজ করে (production-এ → admin), যাতে
// চালু deployment ভেঙে না যায়।
//
// মান একবারই পড়া হয় — module load-এ। রানটাইমে env বদলে নীতি শিথিল করা
// যায় না, আর প্রতিটা মোড আলাদা module registry-তে টেস্ট করতে হয়।
const API_DOCS_ACCESS = (() => {
  const raw = String(process.env.API_DOCS_ACCESS || '').trim().toLowerCase();
  if (raw === 'off' || raw === 'admin') return raw;
  if (raw === 'public' && process.env.NODE_ENV !== 'production') return raw;
  if (process.env.NODE_ENV === 'production') {
    return process.env.ENABLE_API_DOCS === 'true' ? 'admin' : 'off';
  }
  return 'admin';
})();

const apiDocsGate = (req, res, next) => {
  if (API_DOCS_ACCESS === 'off') return res.status(404).json({ success: false, error: 'Not found' });
  return next();
};

// public মোডে auth ধাপটা no-op, কিন্তু গার্ডের শৃঙ্খলটা একই থাকে।
const apiDocsAuth = API_DOCS_ACCESS === 'public'
  ? (req, res, next) => next()
  : require('./middleware/auth').isAdminOrNotFound;

const SWAGGER_CSP = [
  "default-src 'self'",
  "script-src 'self' 'unsafe-inline'",
  "style-src 'self' 'unsafe-inline' https://fonts.googleapis.com",
  "font-src 'self' https://fonts.gstatic.com data:",
  "img-src 'self' data:",
  "connect-src 'self'",
  "object-src 'none'",
  "base-uri 'self'",
  "form-action 'self'",
  "frame-ancestors 'none'"
].join('; ');

const swaggerCspHeader = (req, res, next) => {
  res.setHeader('Content-Security-Policy', SWAGGER_CSP);
  // Report-Only নীতিটাও এই path-এ প্রযোজ্য নয় (সেটা কড়া variant, Swagger-এর
  // inline নিয়ে অনর্থক রিপোর্টের বন্যা বইয়ে দিত) — তাই সরানো হয়, enforced
  // নীতিটা উপরে বসানোর *পরে*।
  res.removeHeader('Content-Security-Policy-Report-Only');
  return next();
};

app.get('/api/docs.json', apiDocsGate, apiDocsAuth, (req, res) => res.json(swaggerSpec));
app.use('/api/docs', apiDocsGate, apiDocsAuth, swaggerCspHeader, swaggerUi.serve, swaggerUi.setup(swaggerSpec, { customSiteTitle: 'Bet420 API Docs' }));
app.use('/accumulator', require('./routes/accumulator'));
app.use('/media', require('./routes/media'));
app.use('/chat', require('./routes/chat'));
app.use('/extra', require('./routes/extra'));
// ===============================================

app.get('/app/update', (req, res) => res.render('app/update'));

// Error Handling
sentryService.attachExpressErrorHandler(app); // HTTP এরর অটোমেটিক Sentry-তে রিপোর্ট হবে (নিজের error handler-এর আগে বসাতে হয়)
app.use((err, req, res, next) => {
  // ক্লায়েন্টের পাঠানো ত্রুটিপূর্ণ রিকোয়েস্ট (ভাঙা JSON, অতিরিক্ত বড় বডি, ভুল
  // content-type) body-parser থেকে err.status/err.statusCode সহ আসে — যেমন
  // SyntaxError হলে 400, entity.too.large হলে 413। আগে এই হ্যান্ডলার সেগুলো উপেক্ষা
  // করে সবকিছুকেই 500 বানাত। ফলে (ক) ক্লায়েন্ট বুঝত না দোষটা তার রিকোয়েস্টের,
  // (খ) প্রতিটা ভাঙা রিকোয়েস্ট error_logs ও Sentry-তে "সার্ভার ত্রুটি" হিসেবে জমা হয়ে
  // আসল সার্ভার বাগ ঢেকে দিত, আর (গ) কেউ ইচ্ছা করে ভাঙা বডি পাঠিয়ে error_logs
  // ফোলাতে পারত। 4xx হলে এখন সেটাই ফেরত যায় এবং error_logs-এ লেখা হয় না।
  const rawStatus = Number(err.status || err.statusCode);
  const isClientError = Number.isInteger(rawStatus) && rawStatus >= 400 && rawStatus < 500;
  const statusCode = isClientError ? rawStatus : 500;

  if (isClientError) {
    console.warn(`⚠️ Client error ${statusCode} on ${req.method} ${redactUrl(req.originalUrl)}: ${err.message}`);
  } else {
    console.error('❌ Unhandled Error:', err.stack);
  }

  // ক্লায়েন্টের ভুলে সার্ভারের error_logs ভরানো হয় না — শুধু আসল 5xx লগ হয়
  if (!isClientError) {
  pool.query(
    `INSERT INTO error_logs (message, stack, url, method, user_id) VALUES ($1, $2, $3, $4, $5)`,
    [
      err.message || 'Unknown error',
      err.stack || null,
      redactUrl(req.originalUrl) || null,
      req.method || null,
      (req.session && req.session.user) ? req.session.user.id : null
    ]
  ).catch(() => {});
  }

  // হেডার আগেই চলে গেলে (যেমন route res.redirect() করার পর express-session end()-এ হেডার ফ্লাশ করে PG-তে সেশন সেভ শুরু করে,
  // সেভ ব্যর্থ হলে — DB কানেকশন ফুরালে/ব্যর্থ হলে — next(err) আসে) আর কোনো রেসপন্স পাঠানো যায় না: res.status().render() এখানে
  // async render-callback-এ "Cannot set headers after they are sent" ছুড়ত → uncaughtException (server.js-এ প্রসেস বন্ধ হয়)।
  // ত্রুটিটা উপরে ইতিমধ্যে লগ (ও 5xx হলে error_logs/Sentry) হয়েছে। রেসপন্স শেষ না হয়ে থাকলে Express-এর ডিফল্ট হ্যান্ডলারে
  // ছাড়ি (সে সংযোগ বন্ধ করে, ঝুলে থাকে না); শেষ হয়ে গেলে আর কিছু করার নেই।
  if (res.headersSent) {
    return res.writableEnded ? undefined : next(err);
  }

  const serverErrorMsg = (res.locals && res.locals.t && res.locals.t.server_error) ? res.locals.t.server_error : 'Server Error / সার্ভার ত্রুটি';

  // fetch/AJAX/API কলে HTML পেজ ফেরত পাঠালে client-side JSON.parse ভেঙে যায়,
  // তাই সেসব ক্ষেত্রে JSON error দেওয়া হচ্ছে — raw error message/stack কখনোই client-এ যাচ্ছে না
  const wantsJson = req.xhr
    || (req.headers.accept && req.headers.accept.includes('application/json'))
    || req.path.startsWith('/api')
    || (req.headers['content-type'] || '').includes('json');
  // ক্লায়েন্ট-ত্রুটির জন্য সাধারণ বার্তা; err.message বা stack কখনো ক্লায়েন্টে যায় না
  const clientErrorMsg = statusCode === 413
    ? 'রিকোয়েস্টের আকার অনুমোদিত সীমার চেয়ে বড়।'
    : 'রিকোয়েস্টটি সঠিক ফরম্যাটে নেই।';
  const message = isClientError ? clientErrorMsg : serverErrorMsg;

  if (wantsJson) {
    return res.status(statusCode).json({ success: false, message });
  }

  res.status(statusCode).render('error', {
    message,
    siteName: 'Bet420'
  });
});

app.use((req, res) => {
  const notFoundMsg = (res.locals && res.locals.t && res.locals.t.page_not_found) ? res.locals.t.page_not_found : 'Page Not Found / পৃষ্ঠাটি পাওয়া যায়নি';
  res.status(404).render('error', {
    message: notFoundMsg,
    siteName: 'Bet420'
  });
});

// ==================== এক্সপোর্ট ====================
// এই ফাইল শুধু Express অ্যাপ্লিকেশন *অবজেক্ট* তৈরি করে — কোনো I/O শুরু করে না।
// DB কানেকশন, মাইগ্রেশন, ব্যাকগ্রাউন্ড ওয়ার্কার/শিডিউলার ও `listen()` সব
// server.js-এ সরানো হয়েছে।
//
// কেন: আগে app.js-এর একদম নিচে `startServer()` কল করা ছিল, তাই শুধু
// `require('../../app.js')` করলেই (যেমন প্রতিটা Jest টেস্ট হেল্পার করে)
// DB কানেকশন + মাইগ্রেশন + startup টাস্ক চালু হয়ে যেত। এর ফলে Jest teardown-এর
// পরেও async কাজ চলত ("Cannot log after tests are done" / "Jest environment has
// been torn down"), মাইগ্রেশন রেস হতো এবং সমান্তরাল টেস্টে কানেকশন contention
// থেকে ECONNRESET পর্যন্ত হতে পারত।
//
// এখন: `require('./app')` = শুধু একটা middleware/route যুক্ত Express অ্যাপ।
// প্রোডাকশন বুট = `node server.js`।
const httpServer = server;
app.set('httpServer', httpServer);
module.exports = app;
module.exports.httpServer = httpServer;
