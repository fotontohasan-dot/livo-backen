// services/queue.js
// Postgres-backed ব্যাকগ্রাউন্ড জব কিউ। Redis-এর মতো বাইরের সার্ভিসের উপর নির্ভর করে না —
// একই DB ব্যবহার করে বলে আলাদা কোনো ইনফ্রাস্ট্রাকচার লাগে না, এবং job_queue টেবিলেই
// জব-গুলো persist থাকে (সার্ভার রিস্টার্ট হলেও হারায় না)।
//
// ডিজাইনের মূলনীতি: enqueue() কখনো throw করে না এবং কখনো caller-কে ব্লক করে না।
// ওয়ার্কার লুপ ব্যাকগ্রাউন্ডে আলাদাভাবে চলে; ওয়ার্কার ক্র্যাশ করলে বা কিউ বন্ধ থাকলে
// ওয়েবসাইটের কোনো রিকোয়েস্ট-রেসপন্স ফ্লো প্রভাবিত হয় না।

const { pool } = require('../db');
const sentryService = require('./sentry');

const POLL_INTERVAL_MS = parseInt(process.env.QUEUE_POLL_INTERVAL_MS || '2000', 10);
const BATCH_SIZE = parseInt(process.env.QUEUE_BATCH_SIZE || '5', 10);
const DEFAULT_MAX_ATTEMPTS = parseInt(process.env.QUEUE_MAX_ATTEMPTS || '3', 10);
const QUEUE_ENABLED = String(process.env.QUEUE_ENABLED || 'true').toLowerCase() !== 'false';
// 'processing'-এ কত পুরোনো হলে জব stalled ধরা হবে (ওয়ার্কার ক্র্যাশ/রিস্টার্ট রিকভারি ও হেলথ চেক — দুটোতেই ব্যবহৃত)
const STALLED_THRESHOLD_MS = parseInt(process.env.QUEUE_STALLED_THRESHOLD_MS || '300000', 10); // ৫ মিনিট

// এই ওয়ার্কার প্রক্রিয়ার পরিচয় — কোন ইনস্ট্যান্স কোন জব ধরেছে তা জানার জন্য।
// stalled recovery ও ডিবাগিং দুটোতেই কাজে লাগে (job_queue.worker_id)।
const WORKER_ID = `${process.env.HOSTNAME || 'local'}:${process.pid}:${Date.now().toString(36)}`;

// চলমান জব started_at তাজা রাখে, যাতে ধীর কিন্তু জীবিত জব stalled হিসেবে
// ভুলভাবে ফেরত না নেওয়া হয়। heartbeat থেমে যাওয়া মানেই প্রক্রিয়াটা আর নেই।
const HEARTBEAT_MS = Math.max(5000, Math.floor(STALLED_THRESHOLD_MS / 3));

function startHeartbeat(jobId) {
  const timer = setInterval(() => {
    pool.query('UPDATE job_queue SET started_at = NOW() WHERE id = $1 AND status = $2', [jobId, 'processing'])
      .catch((e) => console.error(`[queue] heartbeat #${jobId} ব্যর্থ:`, e.message));
  }, HEARTBEAT_MS);
  if (timer.unref) timer.unref();
  return timer;
}

const handlers = new Map(); // type -> async (payload) => void
// চলমান processOneBatch() গুলো — গ্রেসফুল শাটডাউনে drain করার জন্য
const inflightTicks = new Set();
const state = {
  running: false,
  timer: null,
  lastTickAt: null,
  lastError: null,
  lastErrorAt: null,
  processedCount: 0,
  failedCount: 0
};

function registerHandler(type, fn) {
  handlers.set(type, fn);
}

/**
 * নতুন জব কিউতে যোগ করে। কখনো throw করে না — DB সমস্যা হলেও caller-এর ফ্লো ভাঙে না।
 * ব্যর্থ হলে null রিটার্ন করে, caller চাইলে ফলব্যাক হিসেবে সরাসরি সিঙ্ক্রোনাসভাবে কাজটা করতে পারে।
 */
async function enqueue(type, payload = {}, opts = {}) {
  try {
    const maxAttempts = opts.maxAttempts || DEFAULT_MAX_ATTEMPTS;
    const availableAt = opts.delaySeconds ? new Date(Date.now() + opts.delaySeconds * 1000) : new Date();
    const r = await pool.query(
      `INSERT INTO job_queue (type, payload, max_attempts, available_at) VALUES ($1,$2,$3,$4) RETURNING id`,
      [type, JSON.stringify(payload), maxAttempts, availableAt]
    );
    return r.rows[0]?.id || null;
  } catch (err) {
    console.error('[queue] enqueue error (non-blocking):', err.message);
    return null;
  }
}

function backoffSeconds(attempts) {
  // exponential backoff: 10s, 40s, 90s, ... ক্যাপ ৩০ মিনিট
  return Math.min(10 * Math.pow(2, attempts), 1800);
}

async function processOneBatch() {
  // FOR UPDATE SKIP LOCKED — একাধিক ওয়ার্কার/ইনস্ট্যান্স একই সাথে চললেও একই জব দুইবার প্রসেস হবে না
  const client = await pool.connect();
  let jobs = [];
  try {
    await client.query('BEGIN');
    // Stalled job recovery — কন্টেইনার রিস্টার্ট/ক্র্যাশে (Docker SIGTERM, redeploy) যেসব জব
    // 'processing' অবস্থায় আটকে ছিল সেগুলো আর কখনো তোলা হতো না, কারণ নিচের কোয়েরি শুধু
    // 'pending' খোঁজে। থ্রেশহোল্ডের চেয়ে পুরোনো হলে আবার pending-এ ফেরত পাঠানো হচ্ছে যাতে
    // অন্তত একবার প্রসেস হওয়ার নিশ্চয়তা থাকে (attempts বাড়ে না — এটা ওয়ার্কার ব্যর্থতা,
    // জব ব্যর্থতা নয়; max-attempts লজিক অপরিবর্তিত)।
    // Stalled recovery — কিন্তু শুধু সেই জব যেটার ওয়ার্কার আর বেঁচে নেই।
    //
    // আগে শুধু সময় দেখা হতো: থ্রেশহোল্ডের চেয়ে পুরনো 'processing' জব pending
    // করে দেওয়া হতো। কিন্তু ওয়ার্কার হয়তো সত্যিই এখনো চালাচ্ছে (ধীর SMTP,
    // বড় রিপোর্ট) — তখন একই জব দ্বিতীয়বার শুরু হয়ে যেত। ইমেইল দুবার যেত,
    // আর আর্থিক হ্যান্ডলারের ক্ষেত্রে প্রভাব আরও খারাপ হতো।
    //
    // এখন প্রতিটা ওয়ার্কার জব ধরার সময় নিজের lease টোকেন (worker_id) বসায়
    // এবং চলাকালীন heartbeat দিয়ে started_at তাজা রাখে। heartbeat বন্ধ মানে
    // প্রক্রিয়াটা সত্যিই আর নেই — তখনই কেবল জব ফেরত নেওয়া হয়।
    await client.query(
      `UPDATE job_queue SET status = 'pending', started_at = NULL, worker_id = NULL
       WHERE status = 'processing'
         AND started_at < NOW() - ($1 || ' milliseconds')::interval`,
      [STALLED_THRESHOLD_MS]
    );
    const picked = await client.query(
      `SELECT * FROM job_queue
       WHERE status = 'pending' AND available_at <= NOW()
       ORDER BY id ASC
       LIMIT $1
       FOR UPDATE SKIP LOCKED`,
      [BATCH_SIZE]
    );
    jobs = picked.rows;
    if (jobs.length) {
      const ids = jobs.map(j => j.id);
      await client.query(
        `UPDATE job_queue SET status = 'processing', started_at = NOW(), worker_id = $2 WHERE id = ANY($1::int[])`,
        [ids, WORKER_ID]
      );
    }
    await client.query('COMMIT');
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    throw err;
  } finally {
    client.release();
  }

  for (const job of jobs) {
    await runJob(job);
  }
  return jobs.length;
}

async function runJob(job) {
  const handler = handlers.get(job.type);
  const startedAt = job.started_at ? new Date(job.started_at) : new Date();
  const heartbeat = startHeartbeat(job.id);
  try {
    if (!handler) throw new Error(`কোনো হ্যান্ডলার রেজিস্টার করা নেই টাইপের জন্য: "${job.type}"`);
    const payload = typeof job.payload === 'string' ? JSON.parse(job.payload) : job.payload;
    await require('./dbContext').runAs('job', () => handler(payload, job));
    const durationMs = Date.now() - startedAt.getTime();
    await pool.query(
      `UPDATE job_queue SET status = 'completed', completed_at = NOW(), attempts = attempts + 1, duration_ms = $2 WHERE id = $1`,
      [job.id, durationMs]
    );
    state.processedCount++;
  } catch (err) {
    const attempts = job.attempts + 1;
    const errMsg = (err && err.message) ? err.message.slice(0, 500) : String(err).slice(0, 500);
    console.error(`[queue] job #${job.id} (${job.type}) failed (attempt ${attempts}/${job.max_attempts}):`, errMsg);

    // কনসোল লগ ও dead_letter_jobs রেকর্ডিং-এর পাশাপাশি Sentry-তেও রিপোর্ট — services/sentry.js-এর
    // captureException() নিজে কখনো থ্রো করে না এবং DSN/SENTRY_ENABLED না থাকলে no-op, তাই queue-এর
    // retry/DLQ লজিক এতে প্রভাবিত হয় না।
    sentryService.captureException(err instanceof Error ? err : new Error(errMsg), {
      source: 'queue.runJob', jobId: job.id, jobType: job.type, attempts, maxAttempts: job.max_attempts
    });

    if (attempts >= job.max_attempts) {
      const durationMs = Date.now() - startedAt.getTime();
      await pool.query(
        `UPDATE job_queue SET status = 'failed', attempts = $1, last_error = $2, completed_at = NOW(), duration_ms = $3 WHERE id = $4`,
        [attempts, errMsg, durationMs, job.id]
      );
      state.failedCount++;
      await moveToDeadLetter(job, attempts, errMsg);
    } else {
      const retryAt = new Date(Date.now() + backoffSeconds(attempts) * 1000);
      await pool.query(
        `UPDATE job_queue SET status = 'pending', attempts = $1, last_error = $2, available_at = $3, worker_id = NULL WHERE id = $4`,
        [attempts, errMsg, retryAt, job.id]
      );
    }
  } finally {
    clearInterval(heartbeat);
  }
}

/** স্থায়ীভাবে ব্যর্থ জব (max_attempts শেষ) DLQ-তে আর্কাইভ করে — job_queue row অপরিবর্তিত থাকে */
async function moveToDeadLetter(job, attempts, errMsg) {
  try {
    await pool.query(
      `INSERT INTO dead_letter_jobs (original_job_id, type, payload, attempts, max_attempts, last_error, job_created_at)
       VALUES ($1,$2,$3,$4,$5,$6,$7)`,
      [job.id, job.type, typeof job.payload === 'string' ? job.payload : JSON.stringify(job.payload), attempts, job.max_attempts, errMsg, job.created_at]
    );
  } catch (err) {
    console.error('[queue] failed to archive job into dead letter queue (non-blocking):', err.message);
  }
}

// ==================== কিউ worker-এর জীবিত-থাকার চিহ্ন ====================
// যে প্রসেস সত্যিই জব প্রসেস করে, সে প্রতি ৩০s-এ process_heartbeat-এ role='queue' রো আপডেট করে।
// ওয়েব-অনলি ইনস্ট্যান্স (PROCESS_ROLE=web বা DISABLE_BACKGROUND_WORKER=true) এটা দেখে বোঝে
// কেউ কিউ খালি করছে কিনা — কেউ না থাকলে ইমেইলের মতো জরুরি কাজ সরাসরি (inline) করে।
const QUEUE_HEARTBEAT_MS = 30 * 1000;
let lastQueueHeartbeat = 0;
function queueHeartbeat() {
  if (Date.now() - lastQueueHeartbeat < QUEUE_HEARTBEAT_MS) return;
  lastQueueHeartbeat = Date.now();
  pool.query(
    `INSERT INTO process_heartbeat (instance_id, role, booted_at, last_seen)
     VALUES ($1, 'queue', NOW(), NOW())
     ON CONFLICT (instance_id) DO UPDATE SET last_seen = NOW()`,
    [`queue:${WORKER_ID}`]
  ).catch(() => {});
}

let liveCache = { at: 0, value: false };
/** এই প্রসেসে বা অন্য কোথাও গত ২ মিনিটে কোনো কিউ worker চলেছে কিনা (১৫s ক্যাশ)। কখনো throw করে না। */
async function hasLiveQueueWorker() {
  if (state.running && QUEUE_ENABLED) return true;
  if (Date.now() - liveCache.at < 15000) return liveCache.value;
  let value = false;
  try {
    const r = await pool.query(
      `SELECT 1 FROM process_heartbeat WHERE role = 'queue' AND last_seen > NOW() - INTERVAL '2 minutes' LIMIT 1`
    );
    value = r.rows.length > 0;
  } catch (_) {
    value = false;
  }
  liveCache = { at: Date.now(), value };
  return value;
}

async function tick() {
  state.lastTickAt = new Date();
  queueHeartbeat();
  const batch = processOneBatch();
  inflightTicks.add(batch);
  try {
    await batch;
  } catch (err) {
    state.lastError = err.message;
    state.lastErrorAt = new Date();
    console.error('[queue] worker tick error (non-blocking, will retry next tick):', err.message);
  } finally {
    inflightTicks.delete(batch);
  }
}

function startWorker() {
  if (!QUEUE_ENABLED) {
    console.log('[queue] disabled via .env (QUEUE_ENABLED=false) — জব শুধু জমা হবে, প্রসেস হবে না');
    return;
  }
  if (state.running) return;
  state.running = true;
  // সামনের Rust সার্ভার কিউ চালায় (server-rs/src/queue.rs); এখানে শুধু জানানো হয় যে এই সার্ভারে চলার কথা
  if (process.env.LIVO_QUEUE === '1') return;
  state.timer = setInterval(() => { tick().catch(() => {}); }, POLL_INTERVAL_MS);
  console.log(`[queue] worker started (poll every ${POLL_INTERVAL_MS}ms, batch ${BATCH_SIZE})`);
}

function stopWorker() {
  if (state.timer) clearInterval(state.timer);
  state.timer = null;
  state.running = false;
}

/**
 * নতুন poll বন্ধ করে, তারপর চলমান batch শেষ হওয়ার জন্য অপেক্ষা করে (timeoutMs পর্যন্ত)।
 * ক্লেইম করা জব মাঝপথে ফেলে দেওয়া হয় না। সময় পেরোলে যা বাকি থাকে তা আগের মতোই
 * stalled-recovery (heartbeat বন্ধ হলে pending-এ ফেরত) দিয়ে পুনরুদ্ধার হবে।
 */
async function stopWorkerAndDrain(timeoutMs = parseInt(process.env.QUEUE_DRAIN_TIMEOUT_MS || '20000', 10)) {
  stopWorker();
  if (inflightTicks.size === 0) return { drained: true, pending: 0 };
  let timer;
  const timeout = new Promise((resolve) => { timer = setTimeout(() => resolve('timeout'), timeoutMs); });
  const done = Promise.allSettled([...inflightTicks]).then(() => 'done');
  const outcome = await Promise.race([done, timeout]);
  clearTimeout(timer);
  const pending = inflightTicks.size;
  if (outcome === 'timeout') console.warn(`[queue] drain সময়সীমা পেরিয়েছে — ${pending}টা batch এখনো চলছে (stalled recovery সামলাবে)`);
  return { drained: outcome === 'done', pending };
}

/** ব্যর্থ জব আবার pending-এ ফেরত পাঠায় (ম্যানুয়াল রিট্রাই, অ্যাডমিন প্যানেল থেকে) */
// ম্যানুয়াল রিট্রাই attempts শূন্যে নামায়।
//
// আগে শুধু status 'pending' করা হতো, attempts আগের মতোই থাকত। কিন্তু জব
// 'failed' হয় তখনই যখন attempts >= max_attempts — তাই রিট্রাই করা জব পরের
// রানেই আবার সেই সীমায় পড়ে সঙ্গে সঙ্গে ব্যর্থ হতো। অ্যাডমিন "রিট্রাই" চাপতেন,
// জব এক মুহূর্তের জন্য pending দেখাত, তারপর আবার failed — কার্যত রিট্রাই
// বোতামটা কাজই করত না।
//
// attempts_before_retry-তে আগের সংখ্যা রেখে দেওয়া হয় যাতে অডিট ইতিহাস
// হারিয়ে না যায়; last_error মুছে ফেলা হয় কারণ ওটা আগের রানের।
async function retryJob(jobId) {
  const r = await pool.query(
    `UPDATE job_queue
       SET status = 'pending', available_at = NOW(), last_error = NULL,
           attempts = 0, started_at = NULL
     WHERE id = $1 AND status = 'failed' RETURNING id`,
    [jobId]
  );
  return r.rows.length > 0;
}

async function retryAllFailed(type = null) {
  const params = type ? [type] : [];
  const where = type ? `WHERE status = 'failed' AND type = $1` : `WHERE status = 'failed'`;
  const r = await pool.query(`UPDATE job_queue SET status = 'pending', available_at = NOW(), last_error = NULL, attempts = 0, started_at = NULL ${where} RETURNING id`, params);
  return r.rows.length;
}

async function getStats() {
  const [r, dlq] = await Promise.all([
    pool.query(`SELECT status, COUNT(*) FROM job_queue GROUP BY status`),
    pool.query(`SELECT COUNT(*) FROM dead_letter_jobs`)
  ]);
  const counts = { pending: 0, processing: 0, completed: 0, failed: 0 };
  for (const row of r.rows) counts[row.status] = parseInt(row.count, 10);
  counts.deadLetter = parseInt(dlq.rows[0].count, 10);
  return counts;
}

/** টাইপ অনুযায়ী ব্রেকডাউন — অ্যাডমিন প্যানেলের মনিটরিং সেকশনের জন্য */
async function getStatsByType() {
  const r = await pool.query(`
    SELECT type,
           COUNT(*) FILTER (WHERE status = 'pending') AS pending,
           COUNT(*) FILTER (WHERE status = 'processing') AS processing,
           COUNT(*) FILTER (WHERE status = 'completed') AS completed,
           COUNT(*) FILTER (WHERE status = 'failed') AS failed,
           ROUND(AVG(duration_ms) FILTER (WHERE status = 'completed'))::int AS avg_duration_ms
    FROM job_queue
    GROUP BY type
    ORDER BY type
  `);
  return r.rows.map(row => ({
    type: row.type,
    pending: parseInt(row.pending, 10),
    processing: parseInt(row.processing, 10),
    completed: parseInt(row.completed, 10),
    failed: parseInt(row.failed, 10),
    avgDurationMs: row.avg_duration_ms || 0
  }));
}

/** গত N ঘণ্টার প্রতি ঘণ্টায় সম্পন্ন হওয়া জবের সংখ্যা — থ্রুপুট চার্টের জন্য */
async function getThroughput(hours = 24) {
  const r = await pool.query(
    `SELECT date_trunc('hour', completed_at) AS hour,
            COUNT(*) FILTER (WHERE status = 'completed') AS completed,
            COUNT(*) FILTER (WHERE status = 'failed') AS failed
     FROM job_queue
     WHERE completed_at >= NOW() - ($1 || ' hours')::interval
     GROUP BY hour ORDER BY hour ASC`,
    [hours]
  );
  return r.rows.map(row => ({
    hour: row.hour,
    completed: parseInt(row.completed, 10),
    failed: parseInt(row.failed, 10)
  }));
}


/** web প্রসেসে consumer ইচ্ছাকৃতভাবে বন্ধ কিনা: PROCESS_ROLE=web অথবা DISABLE_BACKGROUND_WORKER=true/1 */
function consumerIntentionallyOff() {
  const d = String(process.env.DISABLE_BACKGROUND_WORKER || '').toLowerCase();
  return process.env.PROCESS_ROLE === 'web' || d === 'true' || d === '1';
}

/** কিউ হেলথ স্ট্যাটাস — Healthy/Warning/Error, System Diagnostics পেজেও ব্যবহৃত হয় */
async function getHealthStatus() {
  const issues = [];
  let level = 'healthy';

  if (!QUEUE_ENABLED) {
    level = 'error';
    issues.push('কিউ ওয়ার্কার .env-এ ডিসেবল করা আছে (QUEUE_ENABLED=false)');
  } else if (!state.running && !consumerIntentionallyOff()) {
    // PROCESS_ROLE=web বা DISABLE_BACKGROUND_WORKER=true/1 (render.yaml-এর web)-এ consumer
    // ইচ্ছাকৃতভাবে চলে না (আলাদা worker প্রসেস চালায়)।
    // সেখানে worker মরেছে কি না নিচের DB-ভিত্তিক চেক (stalled / oldest pending) ধরবে।
    level = 'error';
    issues.push('কিউ ওয়ার্কার চালু নেই');
  } else if (state.lastTickAt && (Date.now() - state.lastTickAt.getTime()) > POLL_INTERVAL_MS * 5) {
    level = 'warning';
    issues.push('ওয়ার্কার প্রত্যাশিত সময়ে টিক করেনি — সম্ভবত স্টল হয়ে আছে');
  }

  let stalledJobs = 0, oldestPendingAgeSec = 0;
  try {
    const [stalled, oldest] = await Promise.all([
      pool.query(
        `SELECT COUNT(*) FROM job_queue WHERE status = 'processing' AND started_at < NOW() - ($1 || ' milliseconds')::interval`,
        [STALLED_THRESHOLD_MS]
      ),
      pool.query(
        `SELECT EXTRACT(EPOCH FROM (NOW() - MIN(available_at)))::int AS age
         FROM job_queue WHERE status = 'pending'`
      )
    ]);
    stalledJobs = parseInt(stalled.rows[0].count, 10);
    if (stalledJobs > 0) {
      if (level === 'healthy') level = 'warning';
      issues.push(`${stalledJobs}টি জব ${Math.round(STALLED_THRESHOLD_MS / 60000)} মিনিটের বেশি সময় ধরে "processing"-এ আটকে আছে`);
    }

    oldestPendingAgeSec = oldest.rows[0].age || 0;
    if (oldestPendingAgeSec > 900) {
      if (level === 'healthy') level = 'warning';
      issues.push(`সবচেয়ে পুরনো pending জব ${Math.round(oldestPendingAgeSec / 60)} মিনিট ধরে অপেক্ষায় আছে`);
    }
  } catch (err) {
    level = 'error';
    issues.push('হেলথ চেক ব্যর্থ: ' + err.message);
  }

  return {
    level, // healthy | warning | error
    issues,
    enabled: QUEUE_ENABLED,
    running: state.running,
    lastTickAt: state.lastTickAt,
    stalledJobs,
    oldestPendingAgeSec
  };
}

function getStatus() {
  return {
    enabled: QUEUE_ENABLED,
    running: state.running,
    registeredTypes: [...handlers.keys()],
    lastTickAt: state.lastTickAt,
    lastError: state.lastError,
    lastErrorAt: state.lastErrorAt,
    processedCount: state.processedCount,
    failedCount: state.failedCount
  };
}

// ==================== Dead Letter Queue ম্যানেজমেন্ট ====================
async function getDeadLetterJobs({ type = '' } = {}, limit = 25, offset = 0) {
  const params = [];
  let where = '';
  if (type) { params.push(type); where = `WHERE type = $${params.length}`; }
  const listParams = [...params, limit, offset];
  const [r, countR] = await Promise.all([
    pool.query(
      `SELECT * FROM dead_letter_jobs ${where} ORDER BY id DESC LIMIT $${listParams.length - 1} OFFSET $${listParams.length}`,
      listParams
    ),
    pool.query(`SELECT COUNT(*) FROM dead_letter_jobs ${where}`, params)
  ]);
  return { rows: r.rows, total: parseInt(countR.rows[0].count, 10) };
}

/** DLQ থেকে জব আবার active কিউতে (pending) ফেরত পাঠায় */
async function requeueDeadLetter(dlqId) {
  const r = await pool.query(`SELECT * FROM dead_letter_jobs WHERE id = $1`, [dlqId]);
  const row = r.rows[0];
  if (!row) return false;

  await pool.query(
    `INSERT INTO job_queue (type, payload, max_attempts, available_at, status)
     VALUES ($1,$2,$3,NOW(),'pending')`,
    [row.type, row.payload, row.max_attempts]
  );
  await pool.query(`DELETE FROM dead_letter_jobs WHERE id = $1`, [dlqId]);
  return true;
}

async function purgeDeadLetter(dlqId) {
  const r = await pool.query(`DELETE FROM dead_letter_jobs WHERE id = $1 RETURNING id`, [dlqId]);
  return r.rows.length > 0;
}

async function purgeAllDeadLetter(olderThanDays = null) {
  const params = [];
  let where = '';
  if (olderThanDays) { params.push(olderThanDays); where = `WHERE dead_lettered_at < NOW() - ($1 || ' days')::interval`; }
  const r = await pool.query(`DELETE FROM dead_letter_jobs ${where} RETURNING id`, params);
  return r.rows.length;
}

module.exports = {
  registerHandler,
  enqueue,
  hasLiveQueueWorker,
  processOneBatch,
  startWorker,
  stopWorker,
  stopWorkerAndDrain,
  isStarted: () => state.running,
  retryJob,
  retryAllFailed,
  getStats,
  getStatsByType,
  getThroughput,
  getHealthStatus,
  getStatus,
  getDeadLetterJobs,
  requeueDeadLetter,
  purgeDeadLetter,
  purgeAllDeadLetter
};
