// Render ফ্রি প্ল্যানে Shell ছাড়াই বুটে সীমিত ডাটাবেস-রোল তৈরি (services/appRole.js)।
// আসল ডাটাবেসে মালিক ইউজার দিয়ে role তৈরি, idempotent, পাসওয়ার্ড লগে যায় না, এবং fail-safe।
const { Pool } = require('pg');
const { pool } = require('../../db');
const { ensureAppRole, buildSql } = require('../../services/appRole');

jest.setTimeout(60000);
const tag = `${process.pid}_${Date.now().toString(36)}`;
const DB = `aprole_${tag}`;
const ROLE = `livo_boot_${tag}`;
const PASS = 'Boot-Role-Pass-9f3a2b7c1d';

const urlFor = (user, password) => {
  const u = new URL(process.env.DATABASE_URL);
  if (user) { u.username = user; u.password = password; }
  u.pathname = `/${DB}`;
  return u.toString();
};
const envFor = (over = {}) => ({
  ...process.env, DATABASE_SSL: 'false',
  MIGRATION_DATABASE_URL: urlFor(), DATABASE_URL: urlFor(ROLE, PASS),
  APP_DB_USER: ROLE, APP_DB_PASSWORD: PASS, ...over
});

beforeAll(async () => { await pool.query(`CREATE DATABASE ${DB}`); });
afterAll(async () => {
  await pool.query(`DROP DATABASE IF EXISTS ${DB} WITH (FORCE)`);
  await pool.query(`DROP ROLE IF EXISTS ${ROLE}`);
  await pool.query(`DROP ROLE IF EXISTS ${ROLE}_logs`);
});

const roleExists = async (name) => (await pool.query('SELECT 1 FROM pg_roles WHERE rolname = $1', [name])).rowCount === 1;

test('মালিক-সংযোগ দিয়ে সীমিত role তৈরি হয়, এবং সেই ইউজারে লগইন করা যায়', async () => {
  expect(await roleExists(ROLE)).toBe(false);
  const r = await ensureAppRole(envFor());
  expect(r).toMatchObject({ ok: true, role: ROLE });
  expect(await roleExists(ROLE)).toBe(true);
  // সীমিত ইউজারে সংযোগ ও সাধারণ কোয়েরি চলে
  const app = new Pool({ connectionString: urlFor(ROLE, PASS), ssl: false, max: 1 });
  try { expect((await app.query('SELECT 1 AS ok')).rows[0].ok).toBe(1); } finally { await app.end(); }
});

test('আবার চালালে ক্ষতি নেই (idempotent), পাসওয়ার্ড নতুন বসে', async () => {
  const r = await ensureAppRole(envFor());
  expect(r.ok).toBe(true);
  expect(await roleExists(ROLE)).toBe(true);
});

test('সীমিত ইউজার টেবিল/role বানাতে বা DROP করতে পারে না (NOCREATEDB/NOCREATEROLE, REVOKE)', async () => {
  const app = new Pool({ connectionString: urlFor(ROLE, PASS), ssl: false, max: 1 });
  try {
    await expect(app.query('CREATE TABLE should_fail (id int)')).rejects.toMatchObject({ code: '42501' });
    await expect(app.query(`CREATE ROLE sneaky_${tag} LOGIN`)).rejects.toBeDefined();
  } finally { await app.end(); }
});

test('পাসওয়ার্ড কখনো লগে বা রিটার্ন-মানে যায় না', async () => {
  const lines = [];
  const spyLog = jest.spyOn(console, 'log').mockImplementation((...a) => lines.push(a.join(' ')));
  const spyWarn = jest.spyOn(console, 'warn').mockImplementation((...a) => lines.push(a.join(' ')));
  try {
    const r = await ensureAppRole(envFor());
    expect(JSON.stringify(r)).not.toContain(PASS);
    expect(lines.join('\n')).not.toContain(PASS);
  } finally { spyLog.mockRestore(); spyWarn.mockRestore(); }
  // buildSql-এও পাসওয়ার্ড শুধু dollar-quote-এ বসে, কিন্তু এটি লগ হয় না
  expect(buildSql(ROLE, PASS)).toContain(PASS);
});

test('fail-safe: APP_DB_PASSWORD নেই → কিছুই করে না, throw নয়', async () => {
  const r = await ensureAppRole(envFor({ APP_DB_PASSWORD: '' }));
  expect(r.ok).toBe(false);
  expect(r.skipped).toBeTruthy();
});

test('fail-safe: মালিক-সংযোগ নেই → skip, throw নয়', async () => {
  const r = await ensureAppRole(envFor({ MIGRATION_DATABASE_URL: '' }));
  expect(r).toMatchObject({ ok: false });
  expect(r.skipped).toBeTruthy();
});

test('fail-safe: দুর্বল পাসওয়ার্ড → role বানায় না', async () => {
  const r = await ensureAppRole(envFor({ APP_DB_USER: `${ROLE}_weak`, DATABASE_URL: urlFor(`${ROLE}_weak`, 'short'), APP_DB_PASSWORD: 'short' }));
  expect(r.ok).toBe(false);
  expect(await roleExists(`${ROLE}_weak`)).toBe(false);
});

test('fail-safe: অ্যাপ-ইউজার = মালিক-ইউজার হলে কিছুই করে না', async () => {
  const ownerUser = new URL(process.env.DATABASE_URL).username;
  const r = await ensureAppRole(envFor({ APP_DB_USER: ownerUser, DATABASE_URL: urlFor() }));
  expect(r.ok).toBe(false);
  expect(r.skipped).toBeTruthy();
});
