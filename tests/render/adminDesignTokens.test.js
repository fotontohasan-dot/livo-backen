// tests/render/adminDesignTokens.test.js
// ---------------------------------------------------------------------------
// অ্যাডমিন ডিজাইন টোকেন (public/css/admin-tokens.css) — ব্রিফের "ডিজাইন সিস্টেম"
// অংশের রিগ্রেশন গার্ড।
//
//   • ব্রিফের প্রতিটা রঙের টোকেন হুবহু মানে আছে (ডার্ক ডিফল্ট)।
//   • লাইট সেট ([data-theme="light"]) প্রতিটা রঙের টোকেন আবার সংজ্ঞায়িত করে।
//   • লেখা/পেছনের কন্ট্রাস্ট অন্তত 4.5:1 (WCAG AA) — দুই থিমেই।
//   • ফাঁকা ৪-এর গুণিতকে, কোণ 16/10, মোশন 150ms / 200–250ms।
//   • কম্পোনেন্ট CSS-এ কোনো হেক্স কোড নেই — সব রং টোকেন থেকে।
//   • ফন্ট ও আইকন নিজেদের সার্ভারে, woff2, font-display: swap।
// ---------------------------------------------------------------------------

const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const TOKENS = fs.readFileSync(path.join(ROOT, 'public/css/admin-tokens.css'), 'utf8');
const UI_CSS = fs.readFileSync(path.join(ROOT, 'public/css/admin-ui.css'), 'utf8');

function stripComments(css) { return css.replace(/\/\*[\s\S]*?\*\//g, ''); }

// একটা সিলেক্টর-ব্লকের ভেতরের ঘোষণাগুলো
function block(css, selectorRe) {
  const clean = stripComments(css);
  const m = clean.match(new RegExp(selectorRe.source + '\\s*\\{([^}]*)\\}'));
  if (!m) return null;
  const out = {};
  m[1].split(';').forEach((decl) => {
    const i = decl.indexOf(':');
    if (i === -1) return;
    out[decl.slice(0, i).trim()] = decl.slice(i + 1).trim();
  });
  return out;
}

const DARK = block(TOKENS, /:root,\s*\[data-theme="dark"\]/);
const LIGHT = block(TOKENS, /\[data-theme="light"\]/);
const SHARED = block(TOKENS, /:root(?![,\s]*\[)/);

// ---- WCAG কন্ট্রাস্ট ----
function hexToRgb(hex) {
  const h = hex.replace('#', '');
  const full = h.length === 3 ? h.split('').map((c) => c + c).join('') : h;
  return [0, 2, 4].map((i) => parseInt(full.slice(i, i + 2), 16));
}
function lum([r, g, b]) {
  const f = (c) => { c /= 255; return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); };
  return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
}
function contrast(a, b) {
  const la = lum(hexToRgb(a)), lb = lum(hexToRgb(b));
  return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}
// ১৪% স্বচ্ছ রং পেছনের উপর মেশানো (ব্যাজের পেছন)
function mix(fg, bg, alpha) {
  const f = hexToRgb(fg), b = hexToRgb(bg);
  return '#' + f.map((c, i) => Math.round(c * alpha + b[i] * (1 - alpha)).toString(16).padStart(2, '0')).join('');
}

describe('ব্রিফের রঙের টোকেন — ডার্ক ডিফল্ট', () => {
  const EXPECTED = {
    '--bg-base': '#070A0F',
    '--bg-surface': '#0D1219',
    '--bg-card': '#121925',
    '--bg-elevated': '#1A2332',
    '--border': 'rgba(148,163,184,0.10)',
    '--text-1': '#F1F5F9',
    '--text-2': '#94A3B8',
    '--text-3': '#64748B',
    '--brand': '#14D2B8',
    '--brand-gradient': 'linear-gradient(135deg, #14D2B8, #22B8F0)',
    '--gold': '#F5B544',
    '--success': '#22C55E',
    '--warning': '#F59E0B',
    '--danger': '#F43F5E',
    '--info': '#3B82F6'
  };
  test('ডার্ক ব্লক পাওয়া গেছে', () => { expect(DARK).not.toBeNull(); });
  test.each(Object.entries(EXPECTED))('%s = %s', (k, v) => { expect(DARK[k]).toBe(v); });
});

describe('লাইট সেট ([data-theme="light"])', () => {
  const COLOR_TOKENS = ['--bg-base', '--bg-surface', '--bg-card', '--bg-elevated', '--border',
    '--text-1', '--text-2', '--text-3', '--brand', '--gold', '--success', '--warning', '--danger', '--info'];
  test('লাইট ব্লক আছে এবং প্রতিটা রঙের টোকেন আবার সংজ্ঞায়িত করে', () => {
    expect(LIGHT).not.toBeNull();
    for (const k of COLOR_TOKENS) expect(LIGHT[k]).toBeTruthy();
  });
});

describe('কন্ট্রাস্ট অন্তত 4.5:1 (WCAG AA)', () => {
  const themes = { dark: () => DARK, light: () => LIGHT };
  for (const [name, get] of Object.entries(themes)) {
    const T = get();
    for (const bg of ['--bg-base', '--bg-surface', '--bg-card', '--bg-elevated']) {
      for (const fg of ['--text-1', '--text-2']) {
        test(`${name}: ${fg} on ${bg}`, () => {
          expect(contrast(T[fg], T[bg])).toBeGreaterThanOrEqual(4.5);
        });
      }
      // লেখায় অবস্থার রং — *-text ধাপ (ব্রিফের --danger/--info গাঢ় পেছনে 4.5 ছোঁয় না)
      for (const fg of ['--success-text', '--warning-text', '--danger-text', '--info-text', '--brand', '--gold']) {
        test(`${name}: লেখার রং ${fg} on ${bg}`, () => {
          expect(contrast(T[fg], T[bg])).toBeGreaterThanOrEqual(4.5);
        });
      }
    }
    test(`${name}: ব্যাজ — পূর্ণ রঙের লেখা তার নিজের ১৪% পেছনে (কার্ডের উপর)`, () => {
      const pairs = [['--success-text', '--success'], ['--warning-text', '--warning'], ['--danger-text', '--danger'],
        ['--info-text', '--info'], ['--brand', '--brand'], ['--gold', '--gold']];
      for (const [fg, base] of pairs) {
        const badgeBg = mix(T[base], T['--bg-card'], 0.14);
        expect(contrast(T[fg], badgeBg)).toBeGreaterThanOrEqual(4.5);
      }
    });
    test(`${name}: Danger বোতাম — সাদা লেখা --danger-strong পেছনে`, () => {
      expect(contrast(T['--on-danger'], T['--danger-strong'])).toBeGreaterThanOrEqual(4.5);
    });
    test(`${name}: Success বোতাম — লেখা --success পেছনে`, () => {
      expect(contrast(T['--on-success'], T['--success'])).toBeGreaterThanOrEqual(4.5);
    });
  }
  test('প্রধান বোতাম: গ্রেডিয়েন্টের দুই প্রান্তেই লেখা পড়া যায়', () => {
    expect(contrast(DARK['--on-brand'], '#14D2B8')).toBeGreaterThanOrEqual(4.5);
    expect(contrast(DARK['--on-brand'], '#22B8F0')).toBeGreaterThanOrEqual(4.5);
  });
});

describe('ফাঁকা, কোণ, টাইপোগ্রাফি, মোশন', () => {
  test('ফাঁকা ৪-এর গুণিতকে: 4, 8, 12, 16, 24, 32', () => {
    expect([1, 2, 3, 4, 5, 6].map((i) => SHARED['--sp-' + i])).toEqual(['4px', '8px', '12px', '16px', '24px', '32px']);
  });
  test('কোণ: কার্ড 16px, বোতাম/ইনপুট 10px, ব্যাজ পুরো গোল', () => {
    expect(SHARED['--r-card']).toBe('16px');
    expect(SHARED['--r-ctl']).toBe('10px');
    expect(SHARED['--r-pill']).toBe('999px');
  });
  test('ফন্ট: Inter + Hind Siliguri একসাথে, মনোস্পেস JetBrains Mono', () => {
    expect(SHARED['--font-sans']).toMatch(/^'Inter', 'Hind Siliguri'/);
    expect(SHARED['--font-mono']).toMatch(/^'JetBrains Mono'/);
  });
  test('সাইজ: পেজ 24, কার্ড 15, মূল 14, ছোট 12, KPI 28–32', () => {
    expect(SHARED['--fs-page']).toBe('24px');
    expect(SHARED['--fs-card']).toBe('15px');
    expect(SHARED['--fs-body']).toBe('14px');
    expect(SHARED['--fs-small']).toBe('12px');
    const kpi = parseInt(SHARED['--fs-kpi'], 10);
    expect(kpi).toBeGreaterThanOrEqual(28);
    expect(kpi).toBeLessThanOrEqual(32);
  });
  test('বাংলা লেখা ১px বড়', () => {
    const bn = block(TOKENS, /html\[lang="bn"\]/);
    expect(bn['--fs-body']).toBe('15px');
    expect(bn['--fs-small']).toBe('13px');
    expect(bn['--fs-page']).toBe('25px');
  });
  test('মোশন: হোভার 150ms, প্যানেল 200–250ms, count-up 500ms', () => {
    expect(SHARED['--dur-fast']).toBe('150ms');
    const panel = parseInt(SHARED['--dur-panel'], 10);
    expect(panel).toBeGreaterThanOrEqual(200);
    expect(panel).toBeLessThanOrEqual(250);
    expect(SHARED['--dur-count']).toBe('500ms');
  });
  test('টাচ টার্গেট: বোতাম 40px, মোবাইলে অন্তত 44px', () => {
    expect(SHARED['--ctl-h']).toBe('40px');
    expect(SHARED['--ctl-h-touch']).toBe('44px');
  });
});

describe('কম্পোনেন্ট CSS শুধু টোকেন ব্যবহার করে', () => {
  const clean = stripComments(UI_CSS);
  test('admin-ui.css-এ কোনো হেক্স কোড নেই', () => {
    expect(clean.match(/#[0-9a-fA-F]{3,8}\b/g) || []).toEqual([]);
  });
  test('admin-ui.css-এ কোনো rgb()/rgba() লিটারাল নেই', () => {
    expect(clean.match(/rgba?\(/g) || []).toEqual([]);
  });
  test('prefers-reduced-motion চালু থাকলে সব মোশন বন্ধ', () => {
    expect(clean).toMatch(/@media \(prefers-reduced-motion: reduce\)[\s\S]*animation-duration: 0\.01ms[\s\S]*transition-duration: 0\.01ms/);
  });
  test('সব অঙ্কে tabular-nums, TrxID মনোস্পেস', () => {
    expect(clean).toMatch(/font-variant-numeric: tabular-nums/);
    expect(clean).toMatch(/\.u-mono, \.ui-trx \{ font-family: var\(--font-mono\)/);
  });
  test('কার্ড: ১px সীমানা আর উপরের সূক্ষ্ম আলোর রেখা (inset 0 1px 0 rgba(255,255,255,0.04))', () => {
    expect(clean).toMatch(/\.ui-card \{[^}]*border: 1px solid var\(--border\)[^}]*box-shadow: var\(--highlight\)/);
    expect(DARK['--highlight']).toBe('inset 0 1px 0 rgba(255,255,255,0.04)');
  });
});

describe('ফন্ট ও আইকন নিজেদের সার্ভার থেকে', () => {
  const faces = stripComments(TOKENS).match(/@font-face\s*\{[^}]*\}/g) || [];
  test('Inter, Hind Siliguri, JetBrains Mono — সবগুলোর @font-face আছে', () => {
    const fams = new Set(faces.map((f) => (f.match(/font-family: '([^']+)'/) || [])[1]));
    expect([...fams].sort()).toEqual(['Hind Siliguri', 'Inter', 'JetBrains Mono']);
  });
  test.each(faces.map((f, i) => [i, f]))('font-face #%s: woff2, swap, ফাইল আছে, বাইরের URL নয়', (i, f) => {
    expect(f).toMatch(/font-display: swap/);
    const url = (f.match(/url\('([^']+)'\)/) || [])[1];
    expect(url).toMatch(/^\/fonts\/admin\/[a-z0-9-]+\.woff2$/);
    expect(fs.existsSync(path.join(ROOT, 'public', url))).toBe(true);
  });
  test('Font Awesome নিজেদের সার্ভারে — শুধু লোকাল woff2, font-display: swap', () => {
    const fa = fs.readFileSync(path.join(ROOT, 'public/vendor/fontawesome/css/all.min.css'), 'utf8');
    const urls = (fa.match(/url\(([^)]+)\)/g) || []).map((u) => u.slice(4, -1).replace(/["']/g, ''));
    expect(urls.length).toBeGreaterThan(0);
    for (const u of urls) {
      expect(u).toMatch(/^\.\.\/webfonts\/fa-[a-z0-9-]+\.woff2$/);
      expect(fs.existsSync(path.join(ROOT, 'public/vendor/fontawesome/css', u))).toBe(true);
    }
    expect(fa).not.toMatch(/font-display:block/);
  });
});
