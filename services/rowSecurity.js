// services/rowSecurity.js
// ডাটাবেসের সারি-ভিত্তিক সুরক্ষা: কোডে ভুল হলেও এক ইউজারের সারি আরেকজনের কাছে যায় না।
//
// চালু: সীমিত ডাটাবেস ইউজার (scripts/sql/app_role.sql) + RLS_TABLES=bank_cards,…
// প্রতিটা বুটের migration তালিকার টেবিলে সুরক্ষা চালু করে, তালিকার বাইরের গুলোয় বন্ধ করে।
// তাই ফেরাতে শুধু নামটা RLS_TABLES থেকে মুছে আবার ডিপ্লয় করতে হয়; কোনো তথ্য বদলায় না।
//
// কার সারি, তা প্রতিটা transaction-এর ভেতরে set_config(…, true) দিয়ে বসে, তাই pool-এর সংযোগে কখনো থেকে যায় না।
const context = require('./dbContext');
const { limitedUser } = require('../utils/dbUsers');

// own: ইউজারের নিজের সারি চেনার কলাম (app.user_id-এর সাথে মেলে); ownAgent: এজেন্টের নিজের সারি চেনার
// কলাম (app.agent_id-এর সাথে মেলে, এজেন্ট-মালিকানার খাতা); all: যে scope সব সারি পড়ে ও লেখে; read: যে scope শুধু পড়ে
const TABLES = {
  bank_cards: { own: ['user_id'], all: ['staff', 'job', 'backup'], read: [] },
  payment_requests: { own: ['user_id'], all: ['staff', 'callback', 'job', 'backup'], read: [] },
  coin_transactions: { own: ['user_id'], agent: true, all: ['staff', 'callback', 'job', 'backup'], read: ['public'] },
  chat_messages: { own: ['sender_id', 'receiver_id'], all: ['staff', 'job', 'backup'], read: [] },
  bets: { own: ['user_id'], all: ['staff', 'callback', 'job', 'backup'], read: ['public'] },
  device_sessions: { own: ['user_id'], all: ['staff', 'job', 'backup'], read: [] },
  // টাকা ও বোনাস: ইউজার নিজেরটা দেখে; অ্যাডমিন/গেটওয়ে-callback/ব্যাকগ্রাউন্ড কাজ সব সারি লেখে
  deposit_turnovers: { own: ['user_id'], all: ['staff', 'callback', 'job', 'backup'], read: [] },
  free_bets: { own: ['user_id'], all: ['staff', 'callback', 'job', 'backup'], read: [] },
  // বিজ্ঞপ্তি: ইউজার নিজেরটা পড়ে; ব্রডকাস্ট প্রতিটা ইউজারের জন্য আলাদা সারি (staff), কখনো user_id NULL নয়
  notifications: { own: ['user_id'], all: ['staff', 'callback', 'job', 'backup'], read: [] },
  // PIN লগ ও লগইন লগ: ইউজার-নিজের context বা staff/job-এ লেখা হয়, user_id সবসময় বসানো থাকে
  withdraw_pin_logs: { own: ['user_id'], all: ['staff', 'job', 'backup'], read: [] },
  login_logs: { own: ['user_id'], all: ['staff', 'job', 'backup'], read: [] },
  // auth টোকেন ও রিসেট কোড: hash দিয়ে খোঁজা হয় (সেশনের আগে), তাই সার্ভিস 'job' scope-এ চলে — services/refreshTokens.js, services/passwordResetCodes.js
  refresh_tokens: { own: ['user_id'], all: ['staff', 'job', 'backup'], read: [] },
  password_reset_requests: { own: ['user_id'], all: ['staff', 'job', 'backup'], read: [] },
  // এজেন্টের খাতা: মালিক এজেন্ট (agent_id = app.agent_id); অ্যাডমিন/ব্যাকগ্রাউন্ড কাজ সব সারি
  agent_ledger: { ownAgent: ['agent_id'], all: ['staff', 'job', 'backup'], read: [] }
};
// SMS মিলিয়ে ডিপোজিট (services/smsDeposit): কোনো ইউজারের নিজের সারি নেই, তাই ইউজারের পথে সব বন্ধ।
// always: সীমিত ডাটাবেস ইউজার থাকলে RLS_TABLES-এ না লিখলেও চালু
for (const t of ['sms_devices', 'sms_pair_codes', 'sms_nonces', 'sms_accounts', 'sms_records', 'sms_formats', 'sms_settings', 'sms_alerts', 'sms_app_release']) {
  TABLES[t] = { always: true, all: ['staff', 'callback', 'job', 'backup'], read: [] };
}
// সরানো টেবিল: RLS_TABLES-এ নামটা থেকে গেলেও বুট আটকায় না; পুরনো ডাটাবেসে তার সুরক্ষা যেমন ছিল তেমনই থাকে
const RETIRED = ['kyc_requests'];
const ALWAYS = Object.keys(TABLES).filter((t) => TABLES[t].always);

function enabledTables(env = process.env) {
  const list = String(env.RLS_TABLES || '').split(',').map((t) => t.trim()).filter((t) => t && !RETIRED.includes(t));
  const unknown = list.filter((t) => !Object.hasOwn(TABLES, t));
  if (unknown.length) throw new Error(`RLS_TABLES-এ অচেনা টেবিল: ${unknown.join(', ')}`);
  return limitedUser(env) ? [...new Set([...list, ...ALWAYS])] : [];
}

// (SELECT …) করে লেখা, যাতে মানটা প্রতি সারিতে নয়, একবারই পড়া হয়
const APPLY_SQL = `DO $do$
DECLARE
  cfg JSONB := current_setting('livo.rls')::jsonb;
  app TEXT := current_setting('livo.app_role');
  uid CONSTANT TEXT := $q$(SELECT NULLIF(current_setting('app.user_id', true), '')::int)$q$;
  scope CONSTANT TEXT := $q$(SELECT NULLIF(current_setting('app.scope', true), ''))$q$;
  agent CONSTANT TEXT := $q$(SELECT NULLIF(current_setting('app.agent_id', true), '')::int)$q$;
  t TEXT; p TEXT; own TEXT; ownagent TEXT; j JSONB;
BEGIN
  FOR t, j IN SELECT * FROM jsonb_each(cfg) LOOP
    FOR p IN SELECT policyname FROM pg_policies WHERE schemaname = 'public' AND tablename = t AND policyname LIKE 'livo\\_%' LOOP
      EXECUTE format('DROP POLICY %I ON public.%I', p, t);
    END LOOP;
    IF NOT (j->>'on')::boolean THEN
      EXECUTE format('ALTER TABLE public.%I DISABLE ROW LEVEL SECURITY', t);
      CONTINUE;
    END IF;
    IF jsonb_array_length(coalesce(j->'own', '[]'::jsonb)) > 0 THEN
      SELECT string_agg(format('%I = %s', c, uid), ' OR ') INTO own FROM jsonb_array_elements_text(j->'own') c;
      EXECUTE format('CREATE POLICY livo_own ON public.%I TO %I USING (%s) WITH CHECK (%s)', t, app, own, own);
    END IF;
    IF jsonb_array_length(coalesce(j->'ownAgent', '[]'::jsonb)) > 0 THEN
      SELECT string_agg(format('%I = %s', c, agent), ' OR ') INTO ownagent FROM jsonb_array_elements_text(j->'ownAgent') c;
      EXECUTE format('CREATE POLICY livo_ownagent ON public.%I TO %I USING (%s) WITH CHECK (%s)', t, app, ownagent, ownagent);
    END IF;
    EXECUTE format('CREATE POLICY livo_all ON public.%I TO %I USING (%s = ANY (%L::text[])) WITH CHECK (%s = ANY (%L::text[]))',
      t, app, scope, ARRAY(SELECT jsonb_array_elements_text(j->'all')), scope, ARRAY(SELECT jsonb_array_elements_text(j->'all')));
    IF jsonb_array_length(j->'read') > 0 THEN
      EXECUTE format('CREATE POLICY livo_read ON public.%I FOR SELECT TO %I USING (%s = ANY (%L::text[]))',
        t, app, scope, ARRAY(SELECT jsonb_array_elements_text(j->'read')));
    END IF;
    IF (j->>'agent')::boolean THEN
      EXECUTE format('CREATE POLICY livo_agent ON public.%I TO %I USING (EXISTS (SELECT 1 FROM public.users u WHERE u.id = user_id AND u.agent_id = %s)) WITH CHECK (EXISTS (SELECT 1 FROM public.users u WHERE u.id = user_id AND u.agent_id = %s))',
        t, app, agent, agent);
    END IF;
    EXECUTE format('ALTER TABLE public.%I ENABLE ROW LEVEL SECURITY', t);
  END LOOP;
END $do$`;

/** মালিক ইউজারের সংযোগে, একটাই transaction-এ (migrations.js) */
async function applyRowSecurity(db, env = process.env) {
  const app = limitedUser(env);
  const on = enabledTables(env);
  if (!app) return on;
  const cfg = Object.fromEntries(Object.entries(TABLES).map(([t, c]) => [t, { ...c, agent: !!c.agent, on: on.includes(t) }]));
  await db.query("SELECT set_config('livo.app_role', $1, false), set_config('livo.rls', $2, false)", [app, JSON.stringify(cfg)]);
  await db.query(APPLY_SQL);
  return on;
}

const SET_SQL = "SELECT set_config('app.user_id', $1, true), set_config('app.agent_id', $2, true), set_config('app.scope', $3, true)";
const BEGIN = /^\s*(BEGIN|START\s+TRANSACTION)\b/i;
const END = /^\s*(COMMIT|END|ROLLBACK(?!\s+TO\b)|ABORT)\b/i;
const ROLLBACK_TO = /^\s*ROLLBACK\s+TO\b/i;

let lastWarn = 0;
function warnNoContext(text) {
  if (Date.now() - lastWarn < 60000) return;
  lastWarn = Date.now();
  console.warn('⚠️ ইউজার বা scope ছাড়া সুরক্ষিত টেবিলের কোয়েরি, কোনো সারি আসবে না:', text.replace(/\s+/g, ' ').slice(0, 120));
}

/** pool-এর প্রতিটা সংযোগে সুরক্ষিত টেবিলের কোয়েরির আগে, transaction-এর ভেতরে, কার সারি তা বসায় */
function guardPool(pool, tables = enabledTables()) {
  if (!tables.length) return pool;
  const re = new RegExp(`\\b(${[...tables, ...RETIRED].join('|')})\\b`, 'i');
  const textOf = (q) => (typeof q === 'string' ? q : (q && typeof q.submit !== 'function' && q.text) || '');

  function guardClient(client) {
    const raw = (...args) => Object.getPrototypeOf(client).query.apply(client, args);
    let inTx = false; // এই সংযোগে BEGIN চলছে
    let key = null;   // এই transaction-এ এখন কার context বসানো
    let chain = Promise.resolve();

    async function run(text, values, q, rest) {
      if (BEGIN.test(text)) { inTx = true; key = null; } else if (END.test(text)) { inTx = false; key = null; } else if (ROLLBACK_TO.test(text)) key = null;
      if (!values) return raw(q, ...rest);
      if (inTx) {
        if (key !== values.join('|')) { await raw(SET_SQL, values); key = values.join('|'); }
        return raw(q, ...rest);
      }
      await raw('BEGIN');
      try {
        await raw(SET_SQL, values);
        const out = await raw(q, ...rest);
        await raw('COMMIT');
        return out;
      } catch (e) {
        await raw('ROLLBACK').catch(() => {});
        throw e;
      }
    }
    client.query = function query(q, ...rest) {
      const text = textOf(q);
      if (typeof rest[rest.length - 1] === 'function' || (q && typeof q.submit === 'function')) return raw(q, ...rest);
      let values = null;
      if (re.test(text)) {
        const c = context.current();
        if (!c.userId && !c.agentId && !c.scope) warnNoContext(text);
        values = [c.userId, c.agentId, c.scope];
      }
      // একই সংযোগের সব কোয়েরি ডাকার ক্রমেই চলে (await না করলেও), যাতে COMMIT আগে গিয়ে context না মেশে
      const p = chain.then(() => run(text, values, q, rest));
      chain = p.catch(() => {});
      return p;
    };
  }
  pool.on('connect', guardClient);

  const rawQuery = pool.query.bind(pool);
  pool.query = function query(q, ...rest) {
    if (!re.test(textOf(q))) return rawQuery(q, ...rest);
    const cb = typeof rest[rest.length - 1] === 'function' ? rest.pop() : null;
    const p = (async () => {
      const client = await pool.connect();
      let bad;
      try { return await client.query(q, ...rest); } catch (e) { if (!e.code || /^(08|57P)/.test(e.code)) bad = e; throw e; } finally { client.release(bad); }
    })();
    if (!cb) return p;
    p.then((r) => cb(null, r), (e) => cb(e));
    return undefined;
  };
  return pool;
}

module.exports = { TABLES, ALWAYS, enabledTables, applyRowSecurity, guardPool };
