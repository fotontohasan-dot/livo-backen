// tests/e2e/zzStoredXss.spec.js
// নামে zz: ডাটাবেসের সব টেবিলে আক্রমণের লেখা থেকে যায়, তাই সবার শেষে চলে।
// জমা রাখা XSS: ডাটাবেসের প্রতিটা লেখার ঘরে HTML ও JS বসিয়ে ইউজার, অ্যাডমিন ও এজেন্টের সব পাতা খোলা হয়।
// লেখাটা ট্যাগ, অ্যাট্রিবিউট, স্ক্রিপ্ট বা লিংকে ঢুকে গেলে টেস্ট পড়ে। CSP-এর ওপর ভরসা করা হয় না।
const { test, expect } = require('@playwright/test'); const { BASE, pool, q, one, send, newUser, newAdmin, newAgent, routes, why, poison } = require('./attackTools');
const LONG = `zz'"</script></title></textarea></style>--><zx zonx=1>`; const SHORT = `zz'"><zx>`; const LINK = 'javascript:zz()';
/** পাতাটা ব্রাউজারের আসল পার্সার দিয়ে পড়ে আক্রমণের চিহ্ন খোঁজা */
const inspect = (html) => {
  const doc = typeof html === 'string' ? new DOMParser().parseFromString(html, 'text/html') : document; const bad = []; const near = (e) => (e.parentElement || e).outerHTML.slice(0, 220);
  for (const e of doc.querySelectorAll('zx, [zonx]')) bad.push(`ট্যাগ: ${near(e)}`);
  for (const e of doc.querySelectorAll('*')) for (const a of e.attributes) { if (/^on/i.test(a.name) && /zz'"/.test(a.value)) bad.push(`${a.name}: ${a.value.slice(0, 160)}`); if (/^\s*javascript:zz/i.test(a.value) && (/^(href|action|formaction|xlink:href|data)$/i.test(a.name) || (a.name === 'src' && /^(iframe|script|embed|frame)$/i.test(e.tagName)))) bad.push(`লিংক ${a.name}: ${e.outerHTML.slice(0, 200)}`); if (a.name === 'style' && /javascript:zz/.test(a.value)) bad.push(`style: ${a.value.slice(0, 160)}`); }
  for (const s of doc.scripts) if (!/json/.test(s.type) && /zz'"/.test(s.textContent)) bad.push(`স্ক্রিপ্ট: …${s.textContent.slice(Math.max(0, s.textContent.indexOf(`zz'"`) - 80), s.textContent.indexOf(`zz'"`) + 60)}`);
  return [...new Set(bad)].slice(0, 6);
};

test('জমা রাখা XSS কোনো পাতায় চলে না', async ({ browser }) => {
  test.setTimeout(20 * 60000);
  const agent = await newAgent(); const user = await newUser({ full_name: LONG, admin_note: LONG, last_ip: SHORT, last_device: LONG, avatar: LINK, agent_id: agent.id }); const plain = await newUser({ full_name: LONG, avatar: LONG }); const admin = await newAdmin({ full_name: LONG });
  const skip = ['users', 'agents', 'user_sessions', 'site_settings', 'feature_flags', 'roles', 'rate_limits', 'firewall_bans', 'ip_rules', 'media_files', 'site_app_release', 'sms_app_release', 'schema_migrations', 'process_heartbeat', 'telegram_settings', 'job_queue', 'refresh_tokens', 'permission_catalog'];
  const tables = (await q("SELECT table_name AS t FROM information_schema.tables WHERE table_schema = 'public' AND table_type = 'BASE TABLE' ORDER BY 1")).map((r) => r.t).filter((t) => !skip.includes(t)); const made = {};
  for (let pass = 0; pass < 2; pass++) for (const t of tables) if (!made[t]) made[t] = await poison(t, pass ? plain : user, { long: LONG, short: SHORT, link: LINK });
  for (const t of ['payment_requests', 'bank_cards', 'chat_messages', 'notifications', 'bets', 'ticket_orders', 'device_sessions', 'login_logs']) await poison(t, plain, { long: LONG, short: SHORT, link: LINK });
  const empty = Object.keys(made).filter((t) => !made[t]); console.log(`বিষ দেওয়া টেবিল ${Object.keys(made).length - empty.length}/${Object.keys(made).length}; বাকি:\n${empty.map((t) => `  ${t}: ${why[t]}`).join('\n')}`); expect(empty.length).toBeLessThan(15);

  // ঠিকানার ঘরগুলোতে আসল নম্বর
  const first = async (t, c = 'id') => ((await one(`SELECT ${c} AS v FROM ${t} ORDER BY 1 DESC LIMIT 1`).catch(() => null)) || { v: 1 }).v; const ids = { matches: await first('matches'), markets: await first('matches'), tournaments: await first('tournaments'), news: await first('news'), 'audit-logs': await first('audit_logs'), 'notification-templates': await first('notification_templates'), roles: await first('roles'), agents: agent.id, event: await first('ticket_events'), report: await first('chat_reports') };
  const real = (p) => p.replace(/\{\/:\w+\}/, '').split('/').map((s, i, all) => { if (!s.includes(':')) return s; const n = s.slice(0, s.startsWith(':') ? 1 : 0); if (!n) return s; const name = /:(\w+)(.*)/.exec(s); if (name[1] === 'code' && all[1] === 'ag') return agent.link_code; if (name[1] === 'code' && all[1] === 'p') return agent.user_link_code; if (/^(userId|uid)$/.test(name[1]) || all[i - 1] === 'users') return user.id; if (name[1] === 'lang') return 'bn'; if (name[1] === 'name') return 'cashback'; return (ids[all[i - 1]] || 1) + name[2]; }).join('/');
  const gets = [...routes('get'), '/profile/security/devices', '/?q=zz'].filter((p) => !/logout|google|download|\.apk|export|\/provider\/|launch|\/health$|ping$|probe|egress|images$|popular$/.test(p));
  const ctx = await browser.newContext(); const page = await ctx.newPage(); const faults = []; let html = 0; let hot = 0;
  // ঠিকানা ও খোঁজার ঘর থেকেও (reflected)
  const query = `?q=${encodeURIComponent(LONG)}&search=${encodeURIComponent(LONG)}&error=${encodeURIComponent(LONG)}&success=${encodeURIComponent(LONG)}&next=${encodeURIComponent(LINK)}&redirect=${encodeURIComponent(LINK)}&returnTo=${encodeURIComponent(LINK)}&tab=${encodeURIComponent(LONG)}&status=${encodeURIComponent(LONG)}&type=${encodeURIComponent(LONG)}`;
  for (const [who, w, list] of [['অতিথি', null, gets.filter((p) => !/^\/(admin|payment\/admin|chat\/admin|api\/admin|ag\/)/.test(p))], ['ইউজার', user, gets.filter((p) => !/admin|^\/ag\//.test(p))], ['অ্যাডমিন', admin, gets.filter((p) => /admin/.test(p))], ['এজেন্ট', agent, gets.filter((p) => /^\/ag\//.test(p))]]) for (const p of list) for (const extra of ['', query]) {
    const url = real(p) + extra; const r = await send('GET', url, { cookie: w && w.cookie }); if (r.status >= 500 && !/^\/api\//.test(p)) faults.push(`${who} ${url.slice(0, 80)}: ${r.status}`);
    if (!/html/.test(r.headers['content-type'] || '')) { if (/<zx/.test(r.body) && r.headers['x-content-type-options'] !== 'nosniff') faults.push(`${who} ${url.slice(0, 80)}: ${r.headers['content-type']} nosniff ছাড়া`); continue; }
    html++; if (/zz&#(39|x27);/.test(r.body)) hot++; for (const b of await page.evaluate(inspect, r.body)) faults.push(`${who} ${p}${extra && ' (ঠিকানা থেকে)'}: ${b}`);
  }
  console.log(`HTML পাতা ${html}, যেগুলোতে আক্রমণের লেখা নিরাপদভাবে দেখা গেছে ${hot}`); expect(html).toBeGreaterThan(200); expect(hot).toBeGreaterThan(40);

  // ব্রাউজারে পাতার নিজের JS চলার পরে (DOM XSS)
  for (const [who, w, list] of [['ইউজার', user, ['/', '/matches', `/matches/${ids.matches}`, '/profile', '/profile/chat', '/chat', '/notifications', '/profile/transactions', '/profile/cards', '/payment/withdraw', '/payment/deposit', '/payment/history', '/my-bets', '/games', '/leaderboard', '/tournaments', '/profile/security/devices', '/tickets', '/news', '/accumulator']], ['অ্যাডমিন', admin, ['/admin', '/admin/dashboard', '/admin/support', '/chat/admin', '/admin/users', `/admin/users/${user.id}`, '/payment/admin/deposits', '/admin/withdrawals', '/admin/bets', '/admin/notifications', '/admin/audit-logs', '/admin/fraud-monitoring', '/admin/password-resets', '/admin/login-history', '/admin/announcements', '/admin/popups', '/admin/api-logs', '/payment/admin/sms-deposit', '/admin/leaderboard']], ['এজেন্ট', agent, [`/ag/${agent.link_code}/panel`, `/ag/${agent.link_code}/users/${user.id}`]]]) {
    const c = await browser.newContext(); await c.addCookies([{ name: 'connect.sid', value: w.cookie.slice(12), domain: BASE.hostname, path: '/' }]); const t = await c.newPage(); await t.route((u) => u.host !== BASE.host, (r) => r.abort());
    for (const p of list) { await t.setExtraHTTPHeaders({ 'x-forwarded-for': `10.9.${who.length}.${list.indexOf(p) + 1}` }); await t.goto(BASE.origin + p, { waitUntil: 'load', timeout: 10000 }).catch(() => {}); await t.waitForTimeout(900); for (const b of await t.evaluate(inspect, null)) faults.push(`ব্রাউজারে ${who} ${p}: ${b}`); } await c.close();
  }
  expect([...new Set(faults)].join('\n')).toBe('');
});
