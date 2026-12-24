// ব্যাকআপ পাতার তালিকা: প্রতি ধরনের নতুন ৩টা, আর শুধু যেগুলোর ফাইল সার্ভারে আছে।
const fs = require('fs');
const path = require('path');
const { pool } = require('../../db');
const bm = require('../../services/backupManager');

const names = [];
const add = async (minute, { file = true, status = 'completed' } = {}) => {
  const filename = `db-list-${process.pid}-${minute}.bak`;
  names.push(filename);
  if (file) { fs.mkdirSync(bm.BACKUP_DIR, { recursive: true }); fs.writeFileSync(path.join(bm.BACKUP_DIR, filename), 'x'); }
  await pool.query("INSERT INTO backup_history (type, filename, status, source, created_at) VALUES ('database',$1,$2,'manual', NOW() + make_interval(days => 300, mins => $3))", [filename, status, minute]);
  return filename;
};
afterAll(async () => {
  await pool.query('DELETE FROM backup_history WHERE filename = ANY($1)', [names]);
  for (const n of names) fs.rmSync(path.join(bm.BACKUP_DIR, n), { force: true });
});

test('ফাইল নেই এমনটা বাদ, ব্যর্থটা দেখায়, মোট ৩টা, নতুন আগে; ইতিহাস মোছে না', async () => {
  await add(1);
  const b = await add(2);
  const failed = await add(3, { file: false, status: 'failed' });
  const d = await add(4);
  const gone = await add(5, { file: false });
  const list = (await bm.listUsableBackups({ type: 'database' })).map((r) => r.filename);
  expect(list).toEqual([d, failed, b]);
  expect((await pool.query('SELECT 1 FROM backup_history WHERE filename = $1', [gone])).rowCount).toBe(1);
});
