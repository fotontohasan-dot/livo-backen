// http → https বদলের নির্দেশ শুধু production-এ যায়; http-তে চলা টেস্ট সার্ভারে গেলে ফর্মের redirect ভাঙে।
const { spawnSync } = require('node:child_process');
const { randomBytes } = require('node:crypto');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const secret = () => randomBytes(32).toString('hex');
const SCRIPT = `
  const app = require('./app'); const http = require('http');
  const s = http.createServer(app).listen(0, '127.0.0.1', () => {
    http.get({ port: s.address().port, path: '/health' }, (r) => {
      console.log('CSP=' + r.headers['content-security-policy']); process.exit(0);
    });
  });`;

function cspIn(NODE_ENV) {
  const r = spawnSync(process.execPath, ['-e', SCRIPT], {
    cwd: ROOT, encoding: 'utf8', timeout: 50000,
    env: {
      ...process.env, NODE_ENV, REDIS_ENABLED: 'false', REDIS_URL: '', PUBLIC_APP_URL: 'https://site.example',
      SESSION_SECRET: secret(), KYC_ENCRYPTION_KEY: secret(), SETTINGS_ENCRYPTION_KEY: secret(), BACKUP_ENCRYPTION_KEY: secret()
    }
  });
  const m = /CSP=(.*)/.exec(r.stdout);
  if (!m) throw new Error(`no header: ${(r.stdout + r.stderr).slice(-600)}`);
  return m[1];
}

test.each([['production', true], ['test', false]])('%s: upgrade-insecure-requests = %s', (env, expected) => {
  const csp = cspIn(env);
  expect(csp).toMatch(/default-src 'self'/);
  expect(csp.includes('upgrade-insecure-requests')).toBe(expected);
}, 60000);
