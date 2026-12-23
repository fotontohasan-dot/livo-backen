// tests/security/socketHandshakeLive.test.js
// প্রত্যাশিত আচরণ নিচের টেস্টগুলোর নামেই লেখা।

process.env.ALLOWED_ORIGINS = 'https://partner.example.test';
const { io: ioClient } = require('socket.io-client');
const request = require('supertest');
const bcrypt = require('bcryptjs');

// helpers/app.js একটি আলাদা http server বানায় যাতে Socket.IO যুক্ত নয়, তাই
// প্রকৃত handshake পরীক্ষার জন্য app.js-এর নিজস্ব httpServer ব্যবহার করা হয় —
// সেখানেই initSocket() যুক্ত, অর্থাৎ production wiring-এর সাথে অভিন্ন।
// testHarnessIntegrity-এর allowlist-এ এই ফাইলটি সেই কারণেই আছে।
const app = require('../../app');
const server = app.httpServer;
const { pool } = require('../../db');
const rbac = require('../../services/rbac');
const { invalidateSocketAuth, emitAdminAlert } = require('../../services/socket');
const { uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');

const PASSWORD = 'SecurePass123';

let baseUrl;

//     +      
async function makeUser(role = 'user') {
  const username = uniqueUsername('sh');
  const phone = uniquePhone();
  const hash = await bcrypt.hash(PASSWORD, 10);
  const r = await pool.query(
    `INSERT INTO users (username, phone, password, role) VALUES ($1,$2,$3,$4) RETURNING id`,
    [username, phone, hash, role]
  );
  return { id: r.rows[0].id, username, phone };
}

//    session cookie   ( login flow-  )
async function loginCookie(user) {
  const agent = request.agent(server);
  const page = await agent.get('/login');
  const m = /<meta name="csrf-token" content="([^"]*)"/.exec(page.text);
  const res = await agent.post('/login').set('User-Agent', REALISTIC_UA).type('form')
    .send({ identifier: user.phone, password: PASSWORD, _csrf: m ? m[1] : '' });
  const raw = res.headers['set-cookie'] || page.headers['set-cookie'] || [];
  return raw.map((c) => c.split(';')[0]).join('; ');
}

// suite শেষ হওয়ার পরে server teardown হলে খোলা socket গুলো 'websocket error'
// ছোড়ে, যা jest প্রতিটি test-এর সাথে যুক্ত করে suite fail করিয়ে দেয়।
// তাই প্রতিটি socket ট্র্যাক করা হয় এবং error নীরবে গিলে ফেলা হয়।
const openSockets = new Set();

function connect(cookie, headers = {}) {
  return new Promise((resolve, reject) => {
    const socket = ioClient(baseUrl, {
      transports: ['websocket'],
      extraHeaders: { Cookie: cookie, ...headers },
      reconnection: false,
      timeout: 8000,
    });
    const timer = setTimeout(() => { socket.close(); reject(new Error('connect timeout')); }, 9000);
    socket.on('error', () => { /* teardown-এর সময়কার noise উপেক্ষা */ });
    socket.on('connect', () => {
      clearTimeout(timer);
      openSockets.add(socket);
      resolve(socket);
    });
    socket.on('connect_error', (e) => { clearTimeout(timer); reject(e); });
  });
}

const wait = (ms) => new Promise((r) => setTimeout(r, ms));

//     event  ,   null
function waitForEvent(socket, event, ms = 1200) {
  return new Promise((resolve) => {
    const timer = setTimeout(() => resolve(null), ms);
    socket.once(event, (payload) => { clearTimeout(timer); resolve(payload); });
  });
}

beforeAll(async () => {
  if (!server.listening) {
    await new Promise((resolve) => server.listen(0, resolve));
  }
  baseUrl = `http://127.0.0.1:${server.address().port}`;
}, 30000);

afterAll(async () => {
  // server টি helpers/app.js-এর মালিকানাধীন, তাই এখানে বন্ধ করা হয় না —
  // শুধু এই suite-এর খোলা socket গুলো নিশ্চিতভাবে বন্ধ করা হয়।
  for (const socket of openSockets) {
    try { socket.removeAllListeners(); socket.close(); } catch (e) { /* already closed */ }
  }
  openSockets.clear();
  await new Promise((resolve) => setTimeout(resolve, 300));
}, 20000);

describe('Socket.IO live handshake authorization (PHASE 8 deep)', () => {
  describe('ban/demote live connection-এ কার্যকর হয়', () => {
    test('admin socket admins room-এর alert পায়', async () => {
      // admin হিসেবে /login করলে mandatory 2FA enrollment-এ পাঠানো হয়, তাই
      // সাধারণ user হিসেবে login করে DB-তে promote করা হয়। এতে বরং আরও
      // জোরালোভাবে প্রমাণ হয় যে privilege session snapshot নয়, DB state থেকে আসে।
      const admin = await makeUser('user');
      const cookie = await loginCookie(admin);

      await pool.query("UPDATE users SET role = 'admin', role_key = 'super_admin' WHERE id = $1", [admin.id]);
      invalidateSocketAuth(admin.id);

      const socket = await connect(cookie);
      await wait(600); // connection-এ DB verify শেষ হওয়ার সময়

      const received = waitForEvent(socket, 'admin_alert');
      emitAdminAlert('test', { message: 'hello-admin' });

      const payload = await received;
      expect(payload).not.toBeNull();
      expect(payload.message).toBe('hello-admin');
      socket.close();
    }, 30000);

    test('সাধারণ user admins room-এর alert পায় না (room isolation)', async () => {
      const user = await makeUser('user');
      const cookie = await loginCookie(user);
      const socket = await connect(cookie);
      await wait(400);

      const received = waitForEvent(socket, 'admin_alert');
      emitAdminAlert('test', { message: 'secret-admin-only' });

      expect(await received).toBeNull();
      socket.close();
    }, 30000);

    test('ban করার পরে নতুন socket connection admins room পায় না', async () => {
      const admin = await makeUser('user');
      const cookie = await loginCookie(admin);
      await pool.query("UPDATE users SET role = 'admin', role_key = 'super_admin' WHERE id = $1", [admin.id]);

      // session তৈরির পরে ban করা হয় — session snapshot এখনো admin বলবে
      await pool.query('UPDATE users SET is_banned = true WHERE id = $1', [admin.id]);
      invalidateSocketAuth(admin.id);

      const socket = await connect(cookie);
      await wait(500);

      const received = waitForEvent(socket, 'admin_alert');
      emitAdminAlert('test', { message: 'must-not-reach-banned' });

      expect(await received).toBeNull();
      socket.close();
    }, 30000);

    test('demote করার পরে নতুন connection admin privilege পায় না', async () => {
      const admin = await makeUser('user');
      const cookie = await loginCookie(admin);
      await pool.query("UPDATE users SET role = 'admin', role_key = 'super_admin' WHERE id = $1", [admin.id]);

      // session তৈরির পরে demote করা হয়
      await pool.query("UPDATE users SET role = 'user' WHERE id = $1", [admin.id]);
      invalidateSocketAuth(admin.id);

      const socket = await connect(cookie);
      await wait(500);

      const received = waitForEvent(socket, 'admin_alert');
      emitAdminAlert('test', { message: 'must-not-reach-demoted' });

      expect(await received).toBeNull();
      socket.close();
    }, 30000);

    test('join_admin event দিয়ে সাধারণ user admins room-এ ঢুকতে পারে না', async () => {
      const user = await makeUser('user');
      const cookie = await loginCookie(user);
      const socket = await connect(cookie);
      await wait(400);

      socket.emit('join_admin');
      await wait(600);

      const received = waitForEvent(socket, 'admin_alert');
      emitAdminAlert('test', { message: 'join-admin-bypass-attempt' });

      expect(await received).toBeNull();
      socket.close();
    }, 30000);
  });

  describe('cross-user message injection live', () => {
    test('non-admin receiverId পাঠালেও DB-তে receiver null থাকে', async () => {
      const sender = await makeUser('user');
      const victim = await makeUser('user');
      const cookie = await loginCookie(sender);
      const socket = await connect(cookie);
      await wait(400);

      const marker = `injection-attempt-${Date.now()}`;
      socket.emit('send_message', { message: marker, receiverId: victim.id });
      await wait(1200);

      const row = await pool.query(
        `SELECT sender_id, receiver_id, is_admin FROM chat_messages WHERE message = $1`,
        [marker]
      );

      if (row.rows.length > 0) {
        //   ,  victim-    
        expect(row.rows[0].receiver_id).toBeNull();
        expect(Number(row.rows[0].sender_id)).toBe(sender.id);
        expect(row.rows[0].is_admin).toBe(false);
      }

      //   victim-  history-   
      const victimHistory = await pool.query(
        `SELECT 1 FROM chat_messages WHERE (sender_id = $1 OR receiver_id = $1) AND message = $2`,
        [victim.id, marker]
      );
      expect(victimHistory.rowCount).toBe(0);

      socket.close();
    }, 30000);

    test('non-admin বার্তা isAdmin হিসেবে সংরক্ষিত হয় না', async () => {
      const sender = await makeUser('user');
      const cookie = await loginCookie(sender);
      const socket = await connect(cookie);
      await wait(400);

      const marker = `not-admin-${Date.now()}`;
      socket.emit('send_message', { message: marker, isAdmin: true, senderId: 999999 });
      await wait(1200);

      const row = await pool.query(
        `SELECT sender_id, is_admin FROM chat_messages WHERE message = $1`, [marker]
      );
      if (row.rows.length > 0) {
        expect(row.rows[0].is_admin).toBe(false);
        //  senderId  client payload   
        expect(Number(row.rows[0].sender_id)).toBe(sender.id);
      }
      socket.close();
    }, 30000);
  });

  describe('অ্যাডমিন role-এর অনুমতি ও সেশন বাতিল', () => {
    async function limitedAdmin(permissions) {
      const admin = await makeUser('user');
      const cookie = await loginCookie(admin);
      const role = await rbac.createRole({ name: `sock ${uniqueUsername('r')}`, permissions });
      await pool.query("UPDATE users SET role = 'admin', role_key = $2 WHERE id = $1", [admin.id, role.key]);
      invalidateSocketAuth(admin.id);
      return { admin, socket: await connect(cookie) };
    }
    const saved = async (marker) => (await pool.query('SELECT 1 FROM chat_messages WHERE message = $1', [marker])).rowCount;

    test('সাপোর্টের অনুমতি ছাড়া অ্যাডমিন চ্যাট দেখে না, পাঠাতেও পারে না', async () => {
      const { socket } = await limitedAdmin({ payments_view: true });
      const user = await makeUser('user');
      const userSocket = await connect(await loginCookie(user));
      await wait(500);
      const seen = [];
      socket.onAny((name) => seen.push(name));
      userSocket.emit('send_message', { message: 'private question' });
      const marker = `no-perm-${Date.now()}`;
      socket.emit('join_admin');
      socket.emit('send_message', { message: marker, receiverId: user.id });
      await wait(900);
      expect(seen).toEqual([]);
      expect(await saved(marker)).toBe(0);
      socket.close(); userSocket.close();
    }, 30000);

    test('অনুমতি থাকলে দেখে ও পাঠায়; role বদলালে খোলা সংযোগ সাথে সাথে বন্ধ', async () => {
      const { admin, socket } = await limitedAdmin({ support_view: true, support_reply: true });
      const user = await makeUser('user');
      await wait(500);
      const marker = `with-perm-${Date.now()}`;
      socket.emit('send_message', { message: marker, receiverId: user.id });
      await wait(700);
      expect(await saved(marker)).toBe(1);
      const closed = waitForEvent(socket, 'disconnect', 3000);
      await rbac.assignUserRole(admin.id, null);
      expect(await closed).not.toBeNull();
    }, 30000);

    test('সেশন বাতিল হলে ওই সেশনের সংযোগও বন্ধ', async () => {
      const user = await makeUser('user');
      const socket = await connect(await loginCookie(user));
      await wait(500);
      const closed = waitForEvent(socket, 'disconnect', 3000);
      await require('../../services/deviceTracking').revokeAllSessionsForUser(user.id, 'TEST');
      expect(await closed).not.toBeNull();
    }, 30000);
  });

  describe('দুই ইউজার একসাথে যুক্ত', () => {
    test('একজনের চ্যাট, ব্যালেন্স, বাজি ও নোটিফিকেশনের খবর অন্যজন পায় না', async () => {
      const [a, b] = [await makeUser(), await makeUser()];
      const [sa, sb] = [await connect(await loginCookie(a)), await connect(await loginCookie(b))];
      const got = { a: [], b: [] };
      sa.onAny((e, p) => got.a.push([e, JSON.stringify(p)])); sb.onAny((e, p) => got.b.push([e, JSON.stringify(p)]));
      await wait(500);
      // অন্যের ঘরে ঢোকার চেষ্টা
      for (const v of [a.id, `user:${a.id}`, { userId: a.id }]) { sb.emit('join', v); sb.emit('joinMatch', v); }
      sb.emit('join_admin', a.id);
      await wait(300);
      got.a.length = 0; got.b.length = 0;
      const { notifyUser, emitMyBetsChanged, emitBadgeUpdate } = require('../../services/notify');
      const { emitSupportReply } = require('../../services/socket');
      emitSupportReply(a.id, { senderId: 1, receiverId: a.id, message: 'secret-chat-A', isAdmin: true, createdAt: new Date() });
      await notifyUser(a.id, { title: 'secret-balance-A', message: 'secret-balance-A', type: 'payment' });
      emitMyBetsChanged(a.id, 'secret-bet-A');
      await emitBadgeUpdate(a.id);
      sa.emit('send_message', { message: 'secret-from-A' });
      await wait(900);
      expect(got.a.map((x) => x[1]).join()).toMatch(/secret-chat-A/);
      expect(got.a.map((x) => x[1]).join()).toMatch(/secret-balance-A/);
      expect(got.a.map((x) => x[1]).join()).toMatch(/secret-bet-A/);
      expect(got.b.filter(([, p]) => /secret-/.test(p || ''))).toEqual([]);
      expect(got.b.filter(([e]) => ['new_message', 'notification', 'myBetsChanged', 'badges:update'].includes(e))).toEqual([]);
      sa.close(); sb.close();
    }, 30000);
  });

  describe('ইভেন্টের সীমা ও গঠন', () => {
    const roomsOf = async (id) => (await require('../../services/socket').getIo().fetchSockets()).find((s) => s.id === id)?.rooms;

    test('ভুল গঠনের বা অচেনা ইভেন্টে কিছু হয় না, সংযোগ চলে', async () => {
      const user = await makeUser();
      const socket = await connect(await loginCookie(user));
      const count = async () => Number((await pool.query('SELECT COUNT(*) n FROM chat_messages WHERE sender_id = $1', [user.id])).rows[0].n);
      await wait(400);
      for (const v of [null, 'text', 5, [], { message: { $gt: '' } }, { message: ['x'] }]) socket.emit('send_message', v);
      for (const v of [{ a: 1 }, ['1'], '-1', 'abc', '1e999', null]) socket.emit('joinMatch', v);
      socket.emit('delete_everything', { all: true }); socket.emit('__proto__', 1); socket.emit('constructor', 1);
      await wait(500);
      expect(await count()).toBe(0);
      expect([...(await roomsOf(socket.id))].filter((r) => r.startsWith('match:'))).toEqual([]);
      socket.emit('send_message', { message: 'normal' });
      await wait(500);
      expect(await count()).toBe(1);
      socket.close();
    }, 30000);

    test('১০ সেকেন্ডে ৪০টার বেশি ইভেন্ট চলে না; বহুগুণ পাঠালে সংযোগ বন্ধ', async () => {
      const socket = await connect('');
      for (let i = 1; i <= 90; i++) socket.emit('joinMatch', i);
      await wait(500);
      expect([...(await roomsOf(socket.id))].filter((r) => r.startsWith('match:'))).toHaveLength(40);
      const closed = waitForEvent(socket, 'disconnect', 3000);
      for (let i = 1; i <= 150; i++) socket.emit('join_matches');
      expect(await closed).not.toBeNull();
    }, 30000);
  });

  describe('Origin যাচাই', () => {
    test.each(['https://evil.example', 'https://bet420-backen.onrender.com', 'null', 'https://127.0.0.1.evil.example'])('অচেনা Origin %s থেকে সংযোগ হয় না', async (origin) => {
      await expect(connect('', { Origin: origin })).rejects.toThrow();
    });

    test('সাইটের নিজের ও অনুমোদিত Origin থেকে সংযোগ হয়', async () => {
      for (const origin of [baseUrl, 'https://partner.example.test']) {
        const socket = await connect('', { Origin: origin });
        expect(socket.connected).toBe(true);
        socket.close();
      }
    });
  });

  describe('Payload limits live', () => {
    test('অতিরিক্ত লম্বা বার্তা সংরক্ষিত হয় না বা কেটে দেওয়া হয়', async () => {
      const sender = await makeUser('user');
      const cookie = await loginCookie(sender);
      const socket = await connect(cookie);
      await wait(400);

      const marker = `long-${Date.now()}`;
      socket.emit('send_message', { message: marker + 'A'.repeat(8000) });
      await wait(1200);

      const row = await pool.query(
        `SELECT message FROM chat_messages WHERE message LIKE $1`, [`${marker}%`]
      );
      if (row.rows.length > 0) {
        expect(row.rows[0].message.length).toBeLessThanOrEqual(4000);
      }
      socket.close();
    }, 30000);
  });
});
