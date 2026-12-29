// services/backupManager.js
// ---------------------------------------------------------------------------
// Backup & Restore System — Database / Uploaded Files / Configuration
// প্রতিটা ব্যাকআপ: gzip কম্প্রেশন + (কী দেওয়া থাকলে) AES-256-GCM এনক্রিপশন +
// SHA-256 checksum, লোকাল ডিস্কে সংরক্ষিত (BACKUP_DIR), মেটাডেটা DB-তে (backup_history)।
// এটা services/backup.js (পুরনো, GitHub-এ ডেইলি DB ব্যাকআপ) থেকে সম্পূর্ণ আলাদা ও
// স্বতন্ত্র — পুরনো সিস্টেম অপরিবর্তিত থাকছে, ব্যাকওয়ার্ড কম্প্যাটিবিলিটির জন্য।
const fs = require('fs');
const fsp = require('fs/promises');
const path = require('path');
const zlib = require('zlib');
const crypto = require('crypto');
const { spawn } = require('child_process');
const { pool } = require('../db');
const { loadPlan } = require('./restorePlan');
const { PublicError } = require('../utils/safeError');

const BACKUP_DIR = process.env.BACKUP_DIR || path.join(__dirname, '..', 'backups');
const ENC_KEY_RAW = process.env.BACKUP_ENCRYPTION_KEY || '';
const UPLOADS_DIR = path.join(__dirname, '..', 'public', 'uploads');

// SKIP_TABLES: সেশন/ভারী-লগ টাইপ টেবিল বাদ (services/backup.js এর সাথে সামঞ্জস্যপূর্ণ)
const SKIP_TABLES = ['session', 'sms_app_release', 'site_app_release'];
// SQL identifiers cannot be bound parameters; quote by doubling embedded
// quotes, and (on restore) only accept columns that exist on the table.
const quoteIdent = (name) => [].concat(name).map((n) => '"' + String(n).replace(/"/g, '""') + '"').join(', '); // অ্যারে = যৌথ কী
// রিস্টোরে বাদ: মুহূর্তের অবস্থা (লক, হার্টবিট) আর লগইন টোকেন — পুরনো ব্যাকআপ থেকে বাতিল হওয়া লগইন যেন আবার চালু না হয়
const RESTORE_SKIP = new Set([...SKIP_TABLES, 'process_heartbeat', 'rate_limits', 'wallet_move_locks', 'step_up_verifications', 'refresh_tokens']);

// ডুপ্লিকেট চেনার কী সাধারণত PRIMARY KEY। এগুলোর সারি migration নিজেই বসায় (id আলাদা হতে পারে), তাই নামের কী দিয়ে।
const TABLE_CONFLICT_KEY = { roles: ['key'] };

function ensureBackupDir() {
  if (!fs.existsSync(BACKUP_DIR)) fs.mkdirSync(BACKUP_DIR, { recursive: true });
}

// ব্যাকআপ ফাইলের নাম — শুধু Date.now() ব্যবহার করলে একই মিলিসেকেন্ডে তৈরি হওয়া দুইটা ব্যাকআপ
// হুবহু একই ফাইলনেম পেত: দ্বিতীয়টা প্রথমটার ফাইল ওভাররাইট করত, এবং যেকোনো একটা ডিলিট করলে
// অন্যটার রেকর্ড ডিস্কে ফাইলবিহীন হয়ে পড়ত (restore/download স্থায়ীভাবে ব্যর্থ)। তাই শেষে
// একটা ছোট র‍্যান্ডম সাফিক্স যোগ করা হয়, যাতে নাম সবসময় ইউনিক থাকে।
function backupFilename(prefix) {
  return `${prefix}-${Date.now()}-${crypto.randomBytes(3).toString('hex')}.bak`;
}

function isProduction() {
  return process.env.NODE_ENV === 'production';
}

// কী-এর দৈর্ঘ্য যাচাই: খুব ছোট পাসফ্রেজ scrypt দিয়ে ৩২ বাইটে ডিরাইভ হলেও
// এনট্রপি বাড়ে না। ১৬ অক্ষরের নিচে হলে প্রোডাকশনে গ্রহণ করা হয় না।
const MIN_KEY_LENGTH = 16;

function getEncryptionKey() {
  if (!ENC_KEY_RAW) return null;
  if (ENC_KEY_RAW.length < MIN_KEY_LENGTH && isProduction()) {
    throw new Error(`BACKUP_ENCRYPTION_KEY খুব ছোট — অন্তত ${MIN_KEY_LENGTH} অক্ষর দরকার।`);
  }
  // যেকোনো length-এর পাসফ্রেজকে scrypt দিয়ে ঠিক ৩২ বাইট AES-256 কী-তে ডিরাইভ করা হয়
  return crypto.scryptSync(ENC_KEY_RAW, 'bet420-backup-salt', 32);
}

// কী বদলানোর আগে নেওয়া ব্যাকআপ খোলার জন্য আগের কী — শুধু পড়া
function getPreviousKey() {
  const raw = process.env.BACKUP_ENCRYPTION_KEY_PREVIOUS || '';
  return raw ? crypto.scryptSync(raw, 'bet420-backup-salt', 32) : null;
}

/** এখনকার কী, না খুললে আগের কী। কোনোটায় না খুললে (ভুল কী/নষ্ট ফাইল) throw করে। */
function openWithKeys(key, iv, authTag, ciphertext) {
  const open = (k) => {
    const decipher = crypto.createDecipheriv('aes-256-gcm', k, iv);
    decipher.setAuthTag(authTag);
    return Buffer.concat([decipher.update(ciphertext), decipher.final()]);
  };
  try { return open(key); } catch (err) {
    const previous = getPreviousKey();
    if (!previous) throw err;
    return open(previous);
  }
}

function isEncryptionEnabled() {
  return !!getEncryptionKey();
}

/** buffer -> gzip -> (ঐচ্ছিক) AES-256-GCM এনক্রিপ্ট। ফরম্যাট: [1 byte flags][12 byte iv?][16 byte authTag?][ciphertext] */
function packBuffer(buffer) {
  const gzipped = zlib.gzipSync(buffer);
  const key = getEncryptionKey();
  if (!key) {
    // প্রোডাকশনে কী না থাকলে প্লেইনটেক্সট ব্যাকআপ লেখা হবে না — fail closed।
    // ব্যাকআপে users, payment_requests, kyc_requests, coin_transactions সব
    // থাকে; কী ছাড়া সেটা ডিস্কে প্লেইনটেক্সটে পড়ে থাকা মানে একটা ফাইল ফাঁস
    // হলেই পূর্ণ ডেটা ব্রিচ। নিঃশব্দে অরক্ষিত ব্যাকআপ তৈরি করার চেয়ে ব্যাকআপ
    // ব্যর্থ হওয়া ভালো — ব্যর্থতা অন্তত চোখে পড়ে।
    if (isProduction()) {
      throw new Error('BACKUP_ENCRYPTION_KEY সেট করা নেই — প্রোডাকশনে এনক্রিপশন ছাড়া ব্যাকআপ নেওয়া হয় না।');
    }
    return Buffer.concat([Buffer.from([0x00]), gzipped]); // flag 0 = শুধু কম্প্রেসড, এনক্রিপ্টেড নয় (ডেভ/টেস্ট)
  }
  const iv = crypto.randomBytes(12);
  const cipher = crypto.createCipheriv('aes-256-gcm', key, iv);
  const encrypted = Buffer.concat([cipher.update(gzipped), cipher.final()]);
  const authTag = cipher.getAuthTag();
  return Buffer.concat([Buffer.from([0x01]), iv, authTag, encrypted]); // flag 1 = কম্প্রেসড + এনক্রিপ্টেড
}

/** packBuffer()-এর বিপরীত। ভুল কী/কারাপ্টেড ফাইল হলে স্পষ্ট এরর থ্রো করে (Restore Verification-এর অংশ)। */
function unpackBuffer(buffer) {
  const flag = buffer[0];
  if (flag === 0x00) {
    return zlib.gunzipSync(buffer.subarray(1));
  }
  if (flag === 0x01) {
    const key = getEncryptionKey();
    if (!key) throw new Error('এই ব্যাকআপটি এনক্রিপ্টেড কিন্তু BACKUP_ENCRYPTION_KEY সেট নেই — ডিক্রিপ্ট করা যাবে না।');
    const iv = buffer.subarray(1, 13);
    const authTag = buffer.subarray(13, 29);
    const ciphertext = buffer.subarray(29);
    return zlib.gunzipSync(openWithKeys(key, iv, authTag, ciphertext));
  }
  throw new Error('অজানা ব্যাকআপ ফরম্যাট — ফাইল কারাপ্টেড হতে পারে।');
}

function sha256(buffer) {
  return crypto.createHash('sha256').update(buffer).digest('hex');
}

async function saveBackupRecord({ type, filename, sizeBytes, checksum, status, errorMessage, source, createdById, createdByUsername }) {
  const r = await pool.query(
    `INSERT INTO backup_history (type, filename, size_bytes, encrypted, compressed, checksum, status, error_message, source, created_by_id, created_by_username)
     VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) RETURNING *`,
    [type, filename, sizeBytes, isEncryptionEnabled(), true, checksum, status, errorMessage || null, source, createdById || null, createdByUsername || null]
  );
  return r.rows[0];
}

// ==================== Database Backup ====================
// এক মুহূর্তের ছবি: সব টেবিল একই ট্রানজেকশন থেকে পড়া, তাই ব্যাকআপ চলার সময় বাজি/ডিপোজিট হলেও ব্যালেন্স ও লেজার মেলে।
// কোনো টেবিল পড়া না গেলে ব্যাকআপ ব্যর্থ — অসম্পূর্ণ ব্যাকআপ "সফল" দেখানোর চেয়ে ভালো।
// পুরো ডাটাবেস একসাথে memory-তে নিলে 512 MB সার্ভারে OOM হয় (সব সারি +
// পুরো JSON string + gzip + encrypt কপি)। তাই cursor দিয়ে অল্প অল্প সারি
// পড়ে JSON সরাসরি gzip/encrypt stream হয়ে ফাইলে যায়; ফরম্যাট আগের মতোই
// ([flag][iv][authTag][ciphertext]), পুরোনো restore-ই পড়তে পারবে।
async function* databaseJsonChunks() {
  const client = await pool.connect();
  try {
    await client.query('BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY');
    const { order, tables } = await loadPlan(client);
    yield `{"type":"database","generated_at":${JSON.stringify(new Date().toISOString())},"tables":{`;
    let firstTable = true;
    for (const t of order) {
      if (SKIP_TABLES.includes(t)) continue;
      const list = tables.get(t).columns.map((c) => (tables.get(t).time.has(c) ? `${quoteIdent(c)}::text AS ${quoteIdent(c)}` : quoteIdent(c))).join(', ');
      yield `${firstTable ? '' : ','}${JSON.stringify(t)}:[`;
      firstTable = false;
      const cursor = `backup_cur_${crypto.randomBytes(4).toString('hex')}`;
      await client.query(`DECLARE ${cursor} CURSOR FOR SELECT ${list} FROM ${quoteIdent(t)}`);
      let firstRow = true;
      try {
        for (;;) {
          const { rows } = await client.query(`FETCH FORWARD 500 FROM ${cursor}`);
          if (!rows.length) break;
          let chunk = '';
          for (const row of rows) { chunk += `${firstRow ? '' : ','}${JSON.stringify(row)}`; firstRow = false; }
          yield chunk;
        }
      } finally {
        await client.query(`CLOSE ${cursor}`).catch(() => {});
      }
      yield ']';
    }
    yield '}}';
    await client.query('COMMIT');
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    throw err;
  } finally {
    client.release();
  }
}

async function writeDatabaseBackupFile(filePath) {
  const { pipeline } = require('stream/promises');
  const { Transform } = require('stream');
  const key = getEncryptionKey();
  if (!key && isProduction()) {
    throw new Error('BACKUP_ENCRYPTION_KEY সেট করা নেই — প্রোডাকশনে এনক্রিপশন ছাড়া ব্যাকআপ নেওয়া হয় না।');
  }
  const iv = key ? crypto.randomBytes(12) : null;
  const cipher = key ? crypto.createCipheriv('aes-256-gcm', key, iv) : null;
  // authTag stream শেষে জানা যায়; জায়গা রেখে পরে বসানো হয়
  const header = key ? Buffer.concat([Buffer.from([0x01]), iv, Buffer.alloc(16)]) : Buffer.from([0x00]);
  await fsp.writeFile(filePath, header);
  let bodyBytes = 0;
  const counter = new Transform({
    transform(chunk, _enc, cb) { bodyBytes += chunk.length; cb(null, chunk); }
  });
  const stages = [databaseJsonChunks(), zlib.createGzip()];
  if (cipher) stages.push(cipher);
  stages.push(counter, fs.createWriteStream(filePath, { flags: 'a' }));
  await pipeline(...stages);
  if (cipher) {
    const fh = await fsp.open(filePath, 'r+');
    try { await fh.write(cipher.getAuthTag(), 0, 16, 13); } finally { await fh.close(); }
  }
  const hash = crypto.createHash('sha256');
  for await (const chunk of fs.createReadStream(filePath)) hash.update(chunk);
  return { sizeBytes: header.length + bodyBytes, checksum: hash.digest('hex') };
}

async function createDatabaseBackup({ source = 'manual', createdById, createdByUsername } = {}) {
  ensureBackupDir();
  const filename = backupFilename('db');
  const filePath = path.join(BACKUP_DIR, filename);
  try {
    const { sizeBytes, checksum } = await writeDatabaseBackupFile(filePath);
    return await saveBackupRecord({
      type: 'database', filename, sizeBytes, checksum,
      status: 'completed', source, createdById, createdByUsername
    });
  } catch (err) {
    await fsp.unlink(filePath).catch(() => {});
    return await saveBackupRecord({
      type: 'database', filename: '-', sizeBytes: 0, checksum: null,
      status: 'failed', errorMessage: err.message, source, createdById, createdByUsername
    });
  }
}

// ==================== Uploaded Files Backup ====================
function tarGzipDirectory(sourceDir) {
  return new Promise((resolve, reject) => {
    const parent = path.dirname(sourceDir);
    const base = path.basename(sourceDir);
    const chunks = [];
    const proc = spawn('tar', ['-C', parent, '-czf', '-', base]);
    proc.stdout.on('data', (c) => chunks.push(c));
    proc.stderr.on('data', () => {}); // tar-এর সাধারণ stderr নয়েজ উপেক্ষা
    proc.on('error', reject); // tar বাইনারি না থাকলে
    proc.on('close', (code) => {
      if (code === 0) resolve(Buffer.concat(chunks));
      else reject(new Error(`tar exited with code ${code}`));
    });
  });
}

async function createUploadsBackup({ source = 'manual', createdById, createdByUsername } = {}) {
  ensureBackupDir();
  try {
    if (!fs.existsSync(UPLOADS_DIR)) {
      throw new Error('public/uploads ফোল্ডার পাওয়া যায়নি — কিছু ব্যাকআপ করার নেই।');
    }
    const tarball = await tarGzipDirectory(UPLOADS_DIR); // ইতিমধ্যে gzip-কম্প্রেসড (tar -z)
    // এখানে আর দ্বিতীয়বার gzip করা হচ্ছে না (ডাবল-কম্প্রেশনে লাভ নেই), শুধু এনক্রিপশন ফ্ল্যাগ ফরম্যাট মেলাতে packBuffer রিইউজ করা হচ্ছে —
    // কিন্তু packBuffer গজিপও করে, তাই সরাসরি নিজস্ব র‍্যাপার ব্যবহার করা হলো uploads-এর জন্য।
    const key = getEncryptionKey();
    let packed;
    if (!key) {
      if (process.env.NODE_ENV === 'production') throw new Error('BACKUP_ENCRYPTION_KEY required in production');
      packed = Buffer.concat([Buffer.from([0x02]), tarball]);
    } else {
      const iv = crypto.randomBytes(12);
      const cipher = crypto.createCipheriv('aes-256-gcm', key, iv);
      const encrypted = Buffer.concat([cipher.update(tarball), cipher.final()]);
      const authTag = cipher.getAuthTag();
      packed = Buffer.concat([Buffer.from([0x03]), iv, authTag, encrypted]); // flag 3 = tar.gz + এনক্রিপ্টেড
    }
    const checksum = sha256(packed);
    const filename = backupFilename('uploads');
    await fsp.writeFile(path.join(BACKUP_DIR, filename), packed);
    return await saveBackupRecord({
      type: 'uploads', filename, sizeBytes: packed.length, checksum,
      status: 'completed', source, createdById, createdByUsername
    });
  } catch (err) {
    return await saveBackupRecord({
      type: 'uploads', filename: '-', sizeBytes: 0, checksum: null,
      status: 'failed', errorMessage: err.message, source, createdById, createdByUsername
    });
  }
}

function unpackUploadsBuffer(buffer) {
  const flag = buffer[0];
  if (flag === 0x02) return buffer.subarray(1); // tar.gz, plain
  if (flag === 0x03) {
    const key = getEncryptionKey();
    if (!key) throw new Error('এই আপলোড-ব্যাকআপটি এনক্রিপ্টেড কিন্তু BACKUP_ENCRYPTION_KEY সেট নেই।');
    const iv = buffer.subarray(1, 13);
    const authTag = buffer.subarray(13, 29);
    const ciphertext = buffer.subarray(29);
    return openWithKeys(key, iv, authTag, ciphertext);
  }
  throw new Error('অজানা uploads ব্যাকআপ ফরম্যাট।');
}

// ==================== Configuration Backup ====================
// নিরাপত্তার জন্য .env-এর আসল মান কখনো ব্যাকআপে যায় না — শুধু কোন কোন key ব্যবহৃত হয় তার তালিকা
// (env.example থেকে) + site_settings টেবিলের ডেটা (যেটা secret না, সাইট কনফিগারেশন)।
async function createConfigBackup({ source = 'manual', createdById, createdByUsername } = {}) {
  ensureBackupDir();
  try {
    let envKeys = [];
    try {
      const exampleContent = await fsp.readFile(path.join(__dirname, '..', '.env.example'), 'utf8');
      envKeys = exampleContent.split('\n')
        .map(l => l.trim())
        .filter(l => l && !l.startsWith('#') && l.includes('='))
        .map(l => l.split('=')[0]);
    } catch (e) {}

    const settingsRes = await pool.query('SELECT key, value, updated_at FROM site_settings ORDER BY key');
    let pkg = {};
    try { pkg = JSON.parse(await fsp.readFile(path.join(__dirname, '..', 'package.json'), 'utf8')); } catch (e) {}

    const payload = {
      type: 'config',
      generated_at: new Date().toISOString(),
      node_version: process.version,
      app_version: pkg.version || null,
      env_var_names: envKeys, // শুধু নাম, কোনো secret value না
      site_settings: settingsRes.rows
    };
    const json = JSON.stringify(payload);
    const packed = packBuffer(Buffer.from(json, 'utf8'));
    const checksum = sha256(packed);
    const filename = backupFilename('config');
    await fsp.writeFile(path.join(BACKUP_DIR, filename), packed);
    return await saveBackupRecord({
      type: 'config', filename, sizeBytes: packed.length, checksum,
      status: 'completed', source, createdById, createdByUsername
    });
  } catch (err) {
    return await saveBackupRecord({
      type: 'config', filename: '-', sizeBytes: 0, checksum: null,
      status: 'failed', errorMessage: err.message, source, createdById, createdByUsername
    });
  }
}

// ==================== Restore ====================
/** ফাইল ডিস্কে ঠিক আছে কিনা যাচাই করে (Restore Verification) — checksum মিলছে কিনা, ফরম্যাট ভ্যালিড কিনা। */
async function verifyBackupFile(record) {
  const filePath = getBackupFilePath(record); // containment-চেক করা পাথ
  if (!fs.existsSync(filePath)) throw new Error('ব্যাকআপ ফাইল ডিস্কে পাওয়া যায়নি।');
  const buffer = await fsp.readFile(filePath);
  const actualChecksum = sha256(buffer);
  if (record.checksum && actualChecksum !== record.checksum) {
    throw new Error('Checksum মিলছে না — ফাইলটি কারাপ্টেড বা পরিবর্তিত হয়ে থাকতে পারে। রিস্টোর বাতিল করা হলো।');
  }
  return buffer;
}

async function restoreDatabaseBackup(record) {
  const buffer = await verifyBackupFile(record);
  const unpacked = unpackBuffer(buffer);
  const parsed = JSON.parse(unpacked.toString('utf8')); // JSON.parse ব্যর্থ হলেই এখানে থ্রো করবে — দ্বিতীয় verification layer
  if (!parsed || parsed.type !== 'database' || !parsed.tables) {
    throw new Error('ব্যাকআপ ফাইলের গঠন প্রত্যাশিত ফরম্যাটের সাথে মেলেনি।');
  }

  const plan = await loadPlan();
  const wanted = plan.order.filter((t) => Array.isArray(parsed.tables[t]) && !RESTORE_SKIP.has(t));
  // নতুন (খালি) ডাটাবেস: সব সারি ব্যাকআপেরটাই বসে, এক ট্রানজেকশনে — হয় পুরোটা, নয় কিছুই না।
  // চালু ডাটাবেস: যা আছে তাতে হাত পড়ে না, শুধু হারানো সারি ফেরে।
  if (await isEmptySite()) return finishRestore(record, await restoreIntoEmpty(plan, wanted, parsed.tables, record));
  await assertSamePeople(parsed.tables.users);
  // চালু সাইটে শেষ হয়ে মুছে যাওয়া পুরনো জব আবার চালানো নয়
  return finishRestore(record, await insertTables(pool, plan, wanted.filter((t) => t !== 'job_queue'), parsed.tables));
}

/** অ্যাডমিন ছাড়া কোনো ইউজার, লেনদেন বা পেমেন্ট নেই */
async function isEmptySite() {
  const r = await pool.query(`SELECT EXISTS (SELECT 1 FROM users WHERE role <> 'admin') OR EXISTS (SELECT 1 FROM coin_transactions)
    OR EXISTS (SELECT 1 FROM payment_requests) AS used`);
  return !r.rows[0].used;
}

/** একই id-তে অন্য মানুষ থাকলে (নতুন সাইটে নতুন রেজিস্ট্রেশনের পরে পুরনো ব্যাকআপ) লেনদেন ভুল লোকের নামে বসত */
async function assertSamePeople(users) {
  const old = new Map((users || []).filter((u) => u.created_at).map((u) => [Number(u.id), new Date(u.created_at).getTime()]));
  if (!old.size) return;
  const now = await pool.query('SELECT id, created_at FROM users WHERE id = ANY($1::int[])', [[...old.keys()]]);
  const clash = now.rows.filter((u) => u.created_at && Math.abs(new Date(u.created_at).getTime() - old.get(u.id)) > 1000);
  if (clash.length) throw new Error(`রিস্টোর বাতিল: ${clash.length}টা ইউজার-নম্বরে এখন অন্য অ্যাকাউন্ট আছে। খালি ডাটাবেসে রিস্টোর করুন।`);
}

async function restoreIntoEmpty(plan, wanted, data, record) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    // migration-এর বসানো ডিফল্ট সারি (সেটিংস, রোল, লেভেল, প্রথম অ্যাডমিন) সরিয়ে ব্যাকআপেরগুলো।
    // যে টেবিল ব্যাকআপে নেই কিন্তু মোছা টেবিলের ওপর নির্ভরশীল, সেটাও খালি করতে হয়।
    const clear = new Set(wanted.filter((t) => t !== 'backup_history'));
    for (const t of plan.order) if (t !== 'backup_history' && [...plan.tables.get(t).parents].some((p) => clear.has(p))) clear.add(t);
    for (const t of [...plan.order].reverse()) if (clear.has(t)) await client.query(`DELETE FROM ${quoteIdent(t)}`);
    const results = await insertTables(client, plan, wanted, data);
    const lost = lostMoneyRows(results._skipped);
    if (lost.length && !partialAllowed()) { results._cancelled = true; await client.query('ROLLBACK'); return results; }
    // পরের নতুন সারি যেন ফেরানো সারির id-তে ধাক্কা না খায়
    for (const t of wanted) {
      for (const { column, seq } of plan.tables.get(t).serials) {
        await client.query(`SELECT setval($1::regclass, GREATEST((SELECT COALESCE(MAX(${quoteIdent(column)}), 0) FROM ${quoteIdent(t)}), 1))`, [seq]);
      }
    }
    await client.query('COMMIT');
    return results;
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    await pool.query(`UPDATE backup_history SET status = 'restore_failed', error_message = $2 WHERE id = $1`, [record.id, err.message]).catch(() => {});
    throw err;
  } finally {
    client.release();
  }
}

/** db = pool (চালু সাইট) বা ট্রানজেকশনের client; client হলে প্রতিটা ব্যাচ/সারি SAVEPOINT-এ, যাতে একটা খারাপ সারি বাকিটা না আটকায় */
async function insertTables(db, plan, wanted, data) {
  const results = {};
  const skipped = {};
  const attempt = async (sql, params) => {
    if (db === pool) return pool.query(sql, params);
    await db.query('SAVEPOINT r');
    try {
      const r = await db.query(sql, params);
      await db.query('RELEASE SAVEPOINT r');
      return r;
    } catch (e) { await db.query('ROLLBACK TO SAVEPOINT r'); throw e; }
  };
  // ব্যাচপ্রতি এতগুলো সারি একটাই multi-row INSERT-এ (tests/integration/restorePerformance.test.js)। ব্যাচ ব্যর্থ হলে শুধু
  // সেই ব্যাচ সারি ধরে ধরে আবার, যাতে একটা খারাপ সারি বাকি সারিগুলোকে না আটকায়।
  const BATCH_SIZE = 500;
  for (const table of wanted) {
    const meta = plan.tables.get(table);
    let rows = data[table];
    // K2: ইমপোর্ট/রিস্টোরও holder_name-এর সার্ভার-ভ্যালিডেটর মানে — পুরনো ব্যাকআপে সাধারণ টেক্সটে থাকা পাসওয়ার্ড-সদৃশ মান ফিরে আসে না
    // (অবৈধ হলে শুধু ওই ঘর NULL; কার্ড সারি বাদ যায় না)।
    if (table === 'bank_cards' && rows.length) rows = require('../utils/holderName').sanitizeImportedRows(rows).rows;
    if (rows.length === 0) { results[table] = 0; continue; }
    const columns = Object.keys(rows[0]).filter((c) => meta.columns.includes(c));
    if (!columns.length) { results[table] = 0; skipped[table] = rows.length; continue; }
    const colList = columns.map(quoteIdent).join(', ');
    // migration এক সারি ডিফল্ট মান বসিয়ে রাখে; অ্যাডমিন কখনো না বদলালে সেটার জায়গায় ব্যাকআপের মান বসে
    if (table === 'sms_settings') await attempt('DELETE FROM sms_settings WHERE updated_by IS NULL');
    const conflictKey = TABLE_CONFLICT_KEY[table] || meta.pk;
    const onConflict = conflictKey.length ? `ON CONFLICT (${quoteIdent(conflictKey)}) DO NOTHING` : 'ON CONFLICT DO NOTHING';
    // নিজের টেবিলকেই দেখানো কলাম (users.referred_by_id): সব সারি ঢোকার পরে বসে
    const deferred = meta.selfRefs.filter((c) => columns.includes(c));
    const valueOf = (row, c) => {
      const v = row[c];
      if (v === null || v === undefined || deferred.includes(c)) return null;
      if (meta.json.has(c)) return JSON.stringify(v); // pg অ্যারেকে JSON নয়, PostgreSQL অ্যারে হিসেবে পাঠায়; তাই নিজে লেখা
      if (meta.bytea.has(c)) return Buffer.from(v.data || v);
      return v;
    };
    const insert = (chunk) => {
      const params = [];
      const tuples = chunk.map((row) => `(${columns.map((c) => { params.push(valueOf(row, c)); return `$${params.length}`; }).join(', ')})`);
      return attempt(`INSERT INTO ${quoteIdent(table)} (${colList}) VALUES ${tuples.join(', ')} ${onConflict}`, params);
    };
    // PostgreSQL এক কোয়েরিতে ৬৫,৫৩৫টার বেশি মান নেয় না
    const size = Math.min(BATCH_SIZE, Math.floor(65000 / columns.length));
    let inserted = 0;
    let failed = 0;
    for (let i = 0; i < rows.length; i += size) {
      const chunk = rows.slice(i, i + size);
      try {
        inserted += (await insert(chunk)).rowCount;
      } catch (e) {
        for (const row of chunk) {
          try { inserted += (await insert([row])).rowCount; } catch (err) { failed++; console.error(`restore: ${table} row skip —`, err.message); }
        }
      }
    }

    // দ্বিতীয় পাস — সব সারি ঢোকার পর self-referencing কলামগুলোর আসল মান বসানো হয়।
    for (const col of deferred) {
      const links = rows.filter((row) => row[col] !== null && row[col] !== undefined);
      const key = conflictKey[0];
      const link = (chunk) => attempt(
        `UPDATE ${quoteIdent(table)} AS t SET ${quoteIdent(col)} = v.val
           FROM unnest($1::bigint[], $2::bigint[]) AS v(k, val) WHERE t.${quoteIdent(key)} = v.k AND t.${quoteIdent(col)} IS NULL`,
        [chunk.map((r) => r[key]), chunk.map((r) => r[col])]);
      for (let i = 0; i < links.length; i += BATCH_SIZE) {
        const chunk = links.slice(i, i + BATCH_SIZE);
        try { await link(chunk); } catch (e) {
          for (const row of chunk) await link([row]).catch((err) => console.error(`restore: ${table}.${col} backfill skip —`, err.message));
        }
      }
    }

    results[table] = inserted;
    // ব্যর্থ সারি গুনে রিপোর্ট হয়, যাতে আংশিক রিস্টোর "সফল" না দেখায়
    if (failed > 0) skipped[table] = failed;
  }
  if (Object.keys(skipped).length) results._skipped = skipped;
  return results;
}

const partialAllowed = () => String(process.env.BACKUP_ALLOW_PARTIAL_RESTORE || '').toLowerCase() === 'true';
// আর্থিক টেবিলে একটা সারিও হারানো চলে না।
//
// আগে যেকোনো টেবিলের ব্যর্থ সারি শুধু গোনা হতো, রিস্টোর তবু "সম্পন্ন" ধরা
// হতো। ব্যালেন্স, লেজার বা পেমেন্ট রেকর্ডের ক্ষেত্রে এটা বিপজ্জনক: users
// রিস্টোর হলো কিন্তু coin_transactions-এর কিছু সারি বাদ পড়ল — তখন ব্যালেন্স
// ও লেজার আর মেলে না, অথচ অ্যাডমিন জানেন রিস্টোর সফল হয়েছে।
//
// এখন এসব টেবিলে সারি বাদ পড়লে রিস্টোর স্পষ্টভাবে ব্যর্থ হয়। জরুরি
// পুনরুদ্ধারে আংশিক ডেটা নিয়েও এগোতে হলে BACKUP_ALLOW_PARTIAL_RESTORE=true
// দিয়ে সচেতনভাবে অনুমতি দিতে হবে — নিঃশব্দে নয়।
const FINANCIAL_TABLES = new Set([
  'users', 'coin_transactions', 'payment_requests', 'bets', 'accumulators', 'accumulator_selections', 'kyc_requests', 'loyalty_ledger', 'bank_cards',
  'agents', 'agent_ledger', 'deposit_turnovers', 'provider_transactions', 'live_wallet_transfers', 'dbg_transfers', 'live_bad_debts',
  'deposit_reversals', 'referral_rewards', 'referral_reward_adjustments', 'referral_deposit_cycles'
]);
const lostMoneyRows = (skipped) => Object.entries(skipped || {}).filter(([table]) => FINANCIAL_TABLES.has(table));

async function finishRestore(record, results) {
  const financialLoss = lostMoneyRows(results._skipped);
  if (financialLoss.length && !partialAllowed()) {
    const detail = financialLoss.map(([t, n]) => `${t}: ${n}টি সারি`).join(', ');
    await pool.query(
      `UPDATE backup_history SET status = 'restore_failed', error_message = $2 WHERE id = $1`,
      [record.id, `আর্থিক টেবিলে সারি হারিয়েছে — ${detail}`]
    ).catch(() => {});
    const err = new Error(
      `রিস্টোর বাতিল: আর্থিক টেবিলে সারি রিস্টোর হয়নি (${detail})। ` +
      'ব্যালেন্স ও লেজার অসামঞ্জস্যপূর্ণ থেকে যেত। ব্যাকআপ ফাইল যাচাই করুন, ' +
      'অথবা জেনেশুনে এগোতে চাইলে BACKUP_ALLOW_PARTIAL_RESTORE=true দিন।'
    );
    err.restoreReport = results;
    throw err;
  }

  await pool.query('UPDATE backup_history SET restored_at = NOW() WHERE id = $1', [record.id]);
  return results;
}

async function restoreUploadsBackup(record) {
  const buffer = await verifyBackupFile(record);
  const tarball = unpackUploadsBuffer(buffer);
  const tmpFile = path.join(BACKUP_DIR, `restore-${Date.now()}.tar.gz`);
  await fsp.writeFile(tmpFile, tarball);
  try {
    await new Promise((resolve, reject) => {
      // public/-এ এক্সট্র্যাক্ট করা হয়, tarball-এর ভেতরে uploads/ ফোল্ডারসহ পাথ আছে
      const proc = spawn('tar', ['-C', path.join(__dirname, '..', 'public'), '-xzf', tmpFile]);
      proc.on('error', reject);
      proc.on('close', (code) => code === 0 ? resolve() : reject(new Error(`tar extract exited with code ${code}`)));
    });
  } finally {
    await fsp.unlink(tmpFile).catch(() => {});
  }
  await pool.query('UPDATE backup_history SET restored_at = NOW() WHERE id = $1', [record.id]);
  return { restored: true };
}

async function restoreConfigBackup(record) {
  const buffer = await verifyBackupFile(record);
  const unpacked = unpackBuffer(buffer);
  const parsed = JSON.parse(unpacked.toString('utf8'));
  if (!parsed || parsed.type !== 'config' || !Array.isArray(parsed.site_settings)) {
    throw new Error('কনফিগ ব্যাকআপের গঠন প্রত্যাশিত ফরম্যাটের সাথে মেলেনি।');
  }
  for (const s of parsed.site_settings) {
    await pool.query(
      `INSERT INTO site_settings (key, value, updated_at) VALUES ($1, $2, NOW())
       ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()`,
      [s.key, s.value]
    );
  }
  try {
    const { invalidateSettingsCache } = require('./settings');
    if (invalidateSettingsCache) await invalidateSettingsCache();
  } catch (e) {}
  await pool.query('UPDATE backup_history SET restored_at = NOW() WHERE id = $1', [record.id]);
  return { restoredSettings: parsed.site_settings.length };
}

async function restoreBackup(record) {
  if (record.status !== 'completed') throw new Error('শুধু সফলভাবে সম্পন্ন হওয়া ব্যাকআপ রিস্টোর করা যাবে।');
  if (record.type === 'database') return restoreDatabaseBackup(record);
  if (record.type === 'uploads') return restoreUploadsBackup(record);
  if (record.type === 'config') return restoreConfigBackup(record);
  throw new Error('অজানা ব্যাকআপ টাইপ।');
}

// ==================== History / Delete / Download ====================
async function listBackups({ type = '', limit = 50 } = {}) {
  const params = [];
  let where = '';
  if (type) { params.push(type); where = `WHERE type = $${params.length}`; }
  params.push(limit);
  const r = await pool.query(
    `SELECT * FROM backup_history ${where} ORDER BY created_at DESC LIMIT $${params.length}`,
    params
  );
  return r.rows;
}

/** পাতার তালিকা: প্রতি ধরনের নতুন perType-টা। যেটার ফাইল সার্ভারে আর নেই (নতুন deploy-এ মুছে যায়) সেটা নামানো বা ফেরানো যায় না, তাই বাদ; ইতিহাসের সারি থাকে। */
async function listUsableBackups({ type = '', perType = 3 } = {}) {
  const count = {};
  return (await listBackups({ type, limit: 200 })).filter((b) => {
    if ((count[b.type] || 0) >= perType) return false;
    if (b.status === 'completed') {
      try { if (!fs.existsSync(getBackupFilePath(b))) return false; } catch (_) { return false; }
    }
    count[b.type] = (count[b.type] || 0) + 1;
    return true;
  });
}

/**
 * আগে ডাউনলোড করে রাখা ব্যাকআপ ফাইল আবার তালিকায় তোলা (নতুন সার্ভারে ডিস্ক খালি থাকে)। রিস্টোর আলাদা বাটনে।
 * শুধু এই সাইটের কী দিয়ে বানানো (AES-GCM) ফাইল নেওয়া হয়: নইলে বানানো ফাইল দিয়ে যে কেউ অ্যাডমিন ঢোকাতে পারত।
 */
async function importBackupFile(buffer, { createdById, createdByUsername } = {}) {
  const flag = buffer && buffer.length ? buffer[0] : -1;
  const encrypted = flag === 0x01 || flag === 0x03;
  if (!encrypted && (isEncryptionEnabled() || isProduction())) throw new PublicError('এটা এই সাইটের ব্যাকআপ ফাইল নয়।');
  let type = 'uploads';
  try {
    if (flag === 0x02 || flag === 0x03) unpackUploadsBuffer(buffer);
    else type = JSON.parse(unpackBuffer(buffer).toString('utf8')).type;
  } catch (e) {
    throw new PublicError('ফাইলটা খোলা গেল না: অসম্পূর্ণ, অথবা অন্য কী দিয়ে বানানো।');
  }
  if (!['database', 'config', 'uploads'].includes(type)) throw new PublicError('এটা এই সাইটের ব্যাকআপ ফাইল নয়।');
  ensureBackupDir();
  const filename = backupFilename(type === 'database' ? 'db' : type);
  await fsp.writeFile(path.join(BACKUP_DIR, filename), buffer);
  return saveBackupRecord({ type, filename, sizeBytes: buffer.length, checksum: sha256(buffer), status: 'completed', source: 'manual', createdById, createdByUsername });
}

async function getBackupById(id) {
  const r = await pool.query('SELECT * FROM backup_history WHERE id = $1', [id]);
  return r.rows[0] || null;
}

async function deleteBackup(id) {
  const record = await getBackupById(id);
  if (!record) throw new Error('ব্যাকআপ পাওয়া যায়নি।');
  // filename অবৈধ (ডিরেক্টরির বাইরে) হলে ডিস্কে হাত দেওয়া হয় না, কিন্তু DB রেকর্ডটা যেন
  // মুছে ফেলা যায় — নাহলে একটা খারাপ সারি চিরকাল অ্যাডমিন প্যানেলে আটকে থাকত।
  try {
    await fsp.unlink(getBackupFilePath(record)).catch(() => {}); // ফাইল আগে থেকে না থাকলেও সমস্যা নেই
  } catch (e) {
    console.error('deleteBackup: ফাইল পাথ প্রত্যাখ্যাত —', e.message);
  }
  await pool.query('DELETE FROM backup_history WHERE id = $1', [id]);
  return true;
}

// filename সবসময় backupFilename() দিয়ে সার্ভার-সাইডে তৈরি হয়, তাই এখানে path traversal-এর
// কোনো পরিচিত রিচেবল পাথ নেই। কিন্তু backup_history নিজেই একটা রিস্টোরযোগ্য টেবিল — অর্থাৎ
// ব্যাকআপ পে-লোড থেকে আসা মান এই কলামে বসতে পারে। তাই defense-in-depth হিসেবে দুই স্তরের যাচাই:
//   ১) লেক্সিক্যাল — রিজলভ করা পাথ BACKUP_DIR-এর সরাসরি সন্তান হতে হবে ('../', অ্যাবসোলিউট
//      পাথ, নেস্টেড সাবডিরেক্টরি — সবই বাতিল)।
//   ২) realpath — path.resolve() সিমলিংক অনুসরণ করে না, তাই BACKUP_DIR-এর ভেতরে বসানো একটা
//      সিমলিংক লেক্সিক্যাল চেক পাস করেও বাইরের ফাইল পড়তে/মুছতে পারত। ফাইলটা আসলে থাকলে তার
//      realpath-ও ডিরেক্টরির ভেতরে আছে কিনা মিলিয়ে দেখা হয়। BACKUP_DIR নিজে সিমলিংক হলে
//      (যেমন কন্টেইনারে মাউন্ট করা ভলিউম) সমস্যা হয় না, কারণ দুই পাশেই realpath নেওয়া হয়।
function getBackupFilePath(record) {
  const filename = String(record && record.filename ? record.filename : '');
  const root = path.resolve(BACKUP_DIR);
  const resolved = path.resolve(root, filename);
  if (!/^[A-Za-z0-9._-]+$/.test(filename) || resolved !== path.join(root, path.basename(resolved)) || !resolved.startsWith(root + path.sep)) {
    throw new Error('ব্যাকআপ ফাইলের নাম অবৈধ — ব্যাকআপ ডিরেক্টরির বাইরের পাথ গ্রহণ করা হয় না।');
  }

  let realResolved;
  try {
    realResolved = fs.realpathSync(resolved);
  } catch (e) {
    return resolved; // ফাইল এখনো নেই — লেক্সিক্যাল চেকই যথেষ্ট (তৈরি হওয়ার পথ)
  }
  let realRoot;
  try {
    realRoot = fs.realpathSync(root);
  } catch (e) {
    realRoot = root;
  }
  if (realResolved !== path.join(realRoot, path.basename(realResolved)) || !realResolved.startsWith(realRoot + path.sep)) {
    throw new Error('ব্যাকআপ ফাইলের নাম অবৈধ — সিমলিংক ব্যাকআপ ডিরেক্টরির বাইরে নির্দেশ করছে।');
  }
  return resolved;
}

// ==================== Scheduled Backup ====================
//
// আগে এই রানার প্রতিটা create*Backup() কল করে ফলাফল ফেলে দিত এবং শেষে সবসময়
// "✅ Scheduled backup সম্পন্ন।" ছাপাত। create*Backup() নিজে throw করে না — ব্যর্থ হলে
// status:'failed' রেকর্ড ফেরত দেয়। ফলে ডিস্ক ভরে যাওয়া, পারমিশন সমস্যা বা pg কানেকশন
// হারানোর মতো কারণে রাতের পর রাত ব্যাকআপ ব্যর্থ হলেও অ্যাডমিন কিছুই জানতেন না — শুধু
// /admin/backups খুলে দেখলে ধরা পড়ত। এখন ব্যর্থ/আংশিক ফলাফলে একবারই Telegram অ্যালার্ট
// যায় (category 'system')। সফল ব্যাকআপে কোনো নোটিফিকেশন যায় না — স্প্যাম এড়াতে।

// Telegram-এ পাঠানোর আগে এরর মেসেজ ছোট করা ও টোকেন-সদৃশ লম্বা স্ট্রিং ঢেকে দেওয়া হয়,
// যাতে ভুল করেও কোনো সিক্রেট/ইন্টারনাল ডিটেইল নোটিফিকেশনে চলে না যায়।
function sanitizeAlertText(message) {
  return String(message || 'অজানা ত্রুটি')
    .replace(/[A-Za-z0-9_\-]{24,}/g, '***')
    .replace(/\s+/g, ' ')
    .slice(0, 160);
}

async function runScheduledBackups() {
  console.log('🗄️ Scheduled backup শুরু হচ্ছে...');
  const failures = [];

  const steps = [
    ['database', createDatabaseBackup],
    ['uploads', createUploadsBackup],
    ['config', createConfigBackup]
  ];

  // একটা টাইপ ব্যর্থ হলেও বাকিগুলো যেন চলে — আগে throw হলে পরেরগুলো বাদ পড়ে যেত
  for (const [type, fn] of steps) {
    try {
      const record = await fn({ source: 'scheduled' });
      if (!record || record.status !== 'completed') {
        failures.push({ type, error: sanitizeAlertText(record && record.error_message) });
      }
    } catch (err) {
      failures.push({ type, error: sanitizeAlertText(err.message) });
    }
  }

  try {
    await pruneOldScheduledBackups();
  } catch (err) {
    failures.push({ type: 'prune', error: sanitizeAlertText(err.message) });
  }

  if (failures.length === 0) {
    console.log('✅ Scheduled backup সম্পন্ন।');
    return { ok: true, failures: [] };
  }

  const summary = failures.map((f) => `• <b>${f.type}</b>: ${f.error}`).join('\n');
  console.error(`❌ Scheduled backup আংশিক/সম্পূর্ণ ব্যর্থ (${failures.length}টি):\n${summary}`);

  try {
    const { notifyTelegram } = require('./telegramNotify');
    await notifyTelegram(
      `🚨 <b>Scheduled Backup ব্যর্থ</b>\n${failures.length}টি ধাপ ব্যর্থ হয়েছে:\n${summary}\n\n<i>/admin/backups থেকে বিস্তারিত দেখুন।</i>`,
      { category: 'system' }
    );
  } catch (e) {
    // Telegram না পাঠাতে পারলেও ব্যাকআপ রানার নিজে ক্র্যাশ করবে না
    console.error('backup alert পাঠানো যায়নি:', e.message);
  }

  return { ok: false, failures };
}

let scheduleHandle = null;
let firstRunHandle = null;

// ---------------------------------------------------------------------------
// Multi-instance guard (Task 2.1)
//
// একাধিক worker/instance চললে প্রতিটার নিজস্ব টাইমার আছে, তাই আগে সবাই একই scheduled
// backup চালাত। এখন প্রতিটা রান আগে একটা DB transaction-এ `pg_try_advisory_xact_lock`
// নেয় এবং backup_history দেখে যে সম্প্রতি কেউ করেছে কি না।
//
//  • xact-scoped lock (session-scoped নয়): PgBouncer transaction-mode-এ নিরাপদ — lock ও
//    transaction একই server connection-এ বাঁধা থাকে এবং COMMIT/ROLLBACK/disconnect-এ
//    আপনা-আপনি ছাড়ে, তাই worker crash করলে lock আটকে থাকে না।
//  • lock ধরা অবস্থায় একই সময়ের দ্বিতীয় রান skip হয় (overlap বন্ধ)।
//  • lock ছাড়ার পর দেরিতে আসা টাইমার (অন্য instance) backup_history-তে সদ্য-সম্পন্ন
//    scheduled database backup দেখে skip করে (back-to-back duplicate বন্ধ)।
//  • backup নিজে আগের মতোই নিজস্ব pool connection-এ চলে; আর্থিক কোনো টেবিলে হাত নেই।
// ---------------------------------------------------------------------------
const BACKUP_LOCK_KEY = 'bet420:scheduled-backup';

function backupLockId() {
  // কী থেকে স্থিতিশীল 32-bit signed int (pg_try_advisory_xact_lock-এর single-key ফর্মে যায়)
  const crypto = require('crypto');
  return crypto.createHash('sha256').update(BACKUP_LOCK_KEY).digest().readInt32BE(0);
}

async function runScheduledBackupsOnce({ intervalMs, runner = inBackup(runScheduledBackups), minGapMs } = {}) {
  // সর্বনিম্ন ব্যবধান: interval-এর অর্ধেক (ডিফল্ট), অন্তত ১ মিনিট
  const gap = minGapMs != null ? minGapMs : Math.max(60 * 1000, Math.floor((intervalMs || 24 * 3600 * 1000) / 2));
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const got = await client.query('SELECT pg_try_advisory_xact_lock($1) AS locked', [backupLockId()]);
    if (!got.rows[0] || got.rows[0].locked !== true) {
      await client.query('ROLLBACK');
      console.log('🗄️ Scheduled backup skipped — অন্য instance এখন চালাচ্ছে।');
      return { skipped: true, reason: 'locked' };
    }
    const recent = await client.query(
      `SELECT 1 FROM backup_history
        WHERE source = 'scheduled' AND type = 'database' AND status = 'completed'
          AND created_at > NOW() - ($1::bigint * INTERVAL '1 millisecond')
        LIMIT 1`,
      [gap]
    );
    if (recent.rowCount > 0) {
      await client.query('ROLLBACK');
      console.log('🗄️ Scheduled backup skipped — সম্প্রতি অন্য instance সম্পন্ন করেছে।');
      return { skipped: true, reason: 'recent' };
    }
    try {
      const result = await runner();
      await client.query('COMMIT');
      return result;
    } catch (err) {
      await client.query('ROLLBACK').catch(() => {});
      throw err;
    }
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    throw err;
  } finally {
    client.release();
  }
}

function scheduleAutoBackup() {
  if (scheduleHandle) return;
  const hours = parseInt(process.env.BACKUP_SCHEDULE_HOURS || '24', 10);
  if (!hours || hours <= 0) return; // 0/negative দিয়ে বন্ধ করা যায়
  const intervalMs = hours * 60 * 60 * 1000;
  // rejection যেন কখনো unhandled না হয় — টাইমার কলব্যাকে reject হলে প্রসেস ক্র্যাশ করতে পারে
  // একাধিক worker/instance থাকলে একই সময়ে একটাই scheduled backup চলবে (runScheduledBackupsOnce)
  const run = () => runScheduledBackupsOnce({ intervalMs })
    .catch((e) => console.error('scheduled backup runner error:', e.message));
  firstRunHandle = setTimeout(run, 5 * 60 * 1000); // সার্ভার স্টার্টের ৫ মিনিট পর প্রথমবার
  scheduleHandle = setInterval(run, intervalMs);
  if (scheduleHandle.unref) scheduleHandle.unref();
}

/** শাটডাউন/টেস্টের জন্য — প্রথম-রানের timeout ও interval দুটোই বন্ধ করে। চলমান ব্যাকআপে হাত দেয় না। */
function stopAutoBackup() {
  if (firstRunHandle) clearTimeout(firstRunHandle);
  firstRunHandle = null;
  if (scheduleHandle) clearInterval(scheduleHandle);
  scheduleHandle = null;
}

// ডিস্ক ভরে যাওয়া এড়াতে scheduled ব্যাকআপ প্রতি টাইপে সর্বোচ্চ ১৪টা রাখা হয়, বাকিগুলো ডিলিট
async function pruneOldScheduledBackups() {
  for (const type of ['database', 'uploads', 'config']) {
    const rows = await pool.query(
      `SELECT id FROM backup_history WHERE type = $1 AND source = 'scheduled' ORDER BY created_at DESC OFFSET 14`,
      [type]
    );
    for (const row of rows.rows) await deleteBackup(row.id).catch(() => {});
  }
}

// ব্যাকআপে সব সারি লাগে; নইলে সারি-ভিত্তিক সুরক্ষায় চুপচাপ ফাঁকা ব্যাকআপ হতো
const inBackup = (fn) => (...args) => require('./dbContext').runAs('backup', () => fn(...args));
module.exports = { quoteIdent,
  createDatabaseBackup: inBackup(createDatabaseBackup), createUploadsBackup, createConfigBackup,
  restoreBackup: inBackup(restoreBackup), importBackupFile: inBackup(importBackupFile), listBackups, listUsableBackups, getBackupById, deleteBackup, getBackupFilePath,
  scheduleAutoBackup, stopAutoBackup, runScheduledBackups: inBackup(runScheduledBackups), runScheduledBackupsOnce, isEncryptionEnabled, BACKUP_DIR, packBuffer, unpackBuffer
};
