// render.staging.yaml সোর্স-লেভেল গার্ড: staging production থেকে আলাদা ও নিরাপদ থাকে (Render/DB ছাড়াই চলে)।
const fs = require('fs');
const path = require('path');
const ROOT = path.join(__dirname, '..', '..');
const yml = fs.readFileSync(path.join(ROOT, 'render.staging.yaml'), 'utf8');
const prod = fs.readFileSync(path.join(ROOT, 'render.yaml'), 'utf8');
const code = yml.split('\n').filter((l) => !/^\s*#/.test(l)).join('\n'); // কমেন্ট বাদ

describe('render.staging.yaml', () => {
  test('production-এর কোনো সার্ভিস/DB/গ্রুপের নাম শেয়ার করে না', () => {
    for (const n of ['livo-web', 'livo-worker', 'livo-redis', 'livo-redis-cache', 'livo-postgres', 'livo-shared']) {
      expect(code).not.toMatch(new RegExp(`name:\\s*${n}\\s*$`, 'm'));
      expect(code).not.toMatch(new RegExp(`(name|fromGroup):\\s*${n}\\s*$`, 'm'));
    }
    expect(prod).not.toMatch(/staging/);
  });
  test('কোড আসে rust-migration ব্রাঞ্চ থেকে, নিজে নিজে ডিপ্লয় হয় না', () => {
    expect(code.match(/^\s+branch:.*$/gm).map((l) => l.trim())).toEqual(['branch: rust-migration']);
    expect(code.match(/autoDeploy:.*?(?=\s*(#|$))/gm)).toEqual(['autoDeploy: false']);
  });
  test('একটাই সার্ভিস, এক ইনস্ট্যান্স; Redis, worker বা অন্য সার্ভিস নেই', () => {
    expect(code.match(/^\s+- type:.*$/gm).map((l) => l.trim())).toEqual(['- type: web']);
    expect(code).toMatch(/numInstances:\s*1\b/);
    expect(code).not.toMatch(/keyvalue|worker\.js|REDIS_URL|maxmemoryPolicy/);
    expect((code.match(/fromGroup:\s*livo-shared-staging/g) || []).length).toBe(1);
  });
  test('আলাদা ডাটাবেস, বাইরে থেকে বন্ধ', () => {
    expect(code).toMatch(/fromDatabase:\n\s+name:\s*livo-postgres-staging/);
    expect(code.slice(code.indexOf('\ndatabases:'))).toMatch(/name:\s*livo-postgres-staging\n\s+ipAllowList:\s*\[\]/);
  });
  test('সামনে Rust সার্ভার, Docker ইমেজে; production এখনো শুধু Node', () => {
    expect(code).toMatch(/runtime: docker[^\n]*\n\s+dockerfilePath: \.\/Dockerfile\n\s+dockerContext: \.\n\s+dockerCommand: livo_server/);
    const dockerfile = fs.readFileSync(path.join(ROOT, 'Dockerfile'), 'utf8');
    expect(dockerfile.slice(dockerfile.lastIndexOf('\nFROM '))).toMatch(/^\nFROM production-rust\n/); // Render শেষ stage-টাই নেয়
    expect(prod).toMatch(/runtime: node\b/);
  });
  test('production-এর সাথে মেলে: পার্থক্য শুধু নাম, ব্রাঞ্চ, চালানোর ধরন, APP_ENV, SSLCZ_IS_LIVE ও TRUST_PROXY_HOPS', () => {
    const flat = (src) => src.split('\n').map((l) => l.replace(/\s+#.*$/, '').trimEnd()).filter((l) => l.trim() && !/^\s*#/.test(l)).join('\n').replace(/-staging\b/g, '');
    const noRuntime = (src) => src.replace(/\n\s+(runtime|dockerfilePath|dockerContext|dockerCommand|buildCommand|startCommand):.*/g, '').replace(/\n\s+- key: NODE_VERSION\n\s+value:.*/, '');
    const rest = noRuntime(flat(yml)).replace(/\n\s+branch:.*/, '').replace(/\n\s+- key: (APP_ENV|SSLCZ_IS_LIVE)\n\s+value:.*/g, '')
      .replace(/(TRUST_PROXY_HOPS\n\s+)value: "1"/, '$1sync: false');
    expect(rest.split('\n')).toEqual(noRuntime(flat(prod)).split('\n'));
  });
  test('secret নেই: SESSION_SECRET/generateValue/আসল key কমিট করা নেই, SSLCommerz স্যান্ডবক্স', () => {
    expect(code).not.toMatch(/SESSION_SECRET/);
    expect(code).not.toMatch(/generateValue/);
    expect(code).not.toMatch(/(ghp_|sk_live|postgres:\/\/)/);
    expect(code).toMatch(/SSLCZ_IS_LIVE\n\s+value:\s*"false"/);
  });
});
