const { Server } = require("socket.io");
const { pool } = require('../db');
const dbContext = require('./dbContext');
const rustBus = require('./rustBus');
const { notifySupportMessage } = require('./telegramNotifications');
const cache = require('./cache');
const { guardBus } = require('./responseGuard');
const { isAllowedOrigin, isSameHost } = require('../utils/allowedOrigins');
const { originVerified } = require('../middleware/edgeGuard');

// ===== চ্যাট মেসেজ রেট-লিমিট =====
// HTTP রুটগুলো সবই কোনো না কোনো rate limiter-এর পেছনে, কিন্তু Socket.IO ইভেন্ট একটা আলাদা চ্যানেল
// যেখানে আগে কোনো সীমা ছিল না — একটা অ্যাকাউন্ট থেকে দ্রুতগতিতে send_message পাঠালে প্রতিটাই DB-তে
// ইনসার্ট হতো, সব admin-এর লাইভ সেশনে broadcast হতো, আর Telegram bot API-তেও কল যেত (bot-এর নিজের
// rate limit শেষ করে দেওয়া সম্ভব)। এখন প্রতি ইউজারে প্রতি উইন্ডোতে বার্তার সংখ্যা সীমিত করা হচ্ছে।
const CHAT_RATE_LIMIT = 15;      // প্রতি উইন্ডোতে সর্বোচ্চ বার্তা
const CHAT_RATE_WINDOW_SEC = 10; // ১০ সেকেন্ড উইন্ডো
// Redis অনুপলব্ধ থাকলে (cache.incrWithExpiry null দেয়) ইন-প্রসেস fallback — multi-instance
// deployment-এ perfectly synchronized না হলেও single-instance/dev/test-এ কার্যকর সুরক্ষা দেয়,
// আর Redis চালু থাকলে সেটাই আসল উৎস (সব instance জুড়ে সমন্বিত)।
const inMemoryChatRate = new Map();
const CHAT_RATE_MAX_ENTRIES = 10000;

// মেয়াদ পেরোনো window গুলো সরায় (Redis fallback path-এ ব্যবহৃত)
function pruneChatRate(now) {
  const windowMs = CHAT_RATE_WINDOW_SEC * 1000;
  for (const [key, entry] of inMemoryChatRate) {
    if (now - entry.start > windowMs) inMemoryChatRate.delete(key);
  }
}
async function allowChatMessage(userId) {
  const key = `chat:msg:${userId}`;
  const result = await cache.incrWithExpiry(key, CHAT_RATE_WINDOW_SEC);
  if (result) return result.count <= CHAT_RATE_LIMIT;

  const now = Date.now();
  const windowMs = CHAT_RATE_WINDOW_SEC * 1000;
  const entry = inMemoryChatRate.get(userId);
  if (!entry || now - entry.start > windowMs) {
    if (inMemoryChatRate.size >= CHAT_RATE_MAX_ENTRIES) pruneChatRate(now);
    inMemoryChatRate.set(userId, { start: now, count: 1 });
    return true;
  }
  entry.count += 1;
  return entry.count <= CHAT_RATE_LIMIT;
}

// ===== "দেখা হয়েছে" (Seen) রিসিট — Messenger-এর মতো রিয়েল-টাইম নোটিফিকেশন =====
const notifyUserSeen = (userId) => {
  const bus = emitBus(); if (!bus || !userId) return;
  try { bus.to(`user:${userId}`).emit('messages_seen', { by: 'admin' }); }
  catch (err) { console.error('notifyUserSeen error:', err.message); }
};

// Telegram থেকে পাঠানো সাপোর্ট উত্তর — ইউজার ও খোলা অ্যাডমিন চ্যাট প্যানেল দুই জায়গাতেই রিয়েল-টাইমে
const emitSupportReply = (userId, payload) => {
  const bus = emitBus(); if (!bus || !userId) return;
  const p = payload || {};
  const message = {
    senderId: p.senderId ?? null, receiverId: p.receiverId ?? null, message: p.message, isAdmin: p.isAdmin === true,
    fileUrl: p.fileUrl ?? null, fileType: p.fileType ?? null, createdAt: p.createdAt
  };
  try { bus.to(`user:${userId}`).to('support').emit('new_message', message); }
  catch (err) { console.error('emitSupportReply error:', err.message); }
};

// HTTP রুট থেকে (ক্যাটাগরি/ফর্ম) জমা হওয়া ইউজারের মেসেজ অ্যাডমিন প্যানেলে রিয়েল-টাইমে দেখানো
const emitUserSupportMessage = (userId, chat) => {
  const bus = emitBus(); if (!bus || !userId || !chat) return;
  try {
    bus.to('support').emit('new_message', {
      senderId: Number(userId), receiverId: null, message: chat.message, isAdmin: false,
      fileUrl: null, fileType: null, createdAt: chat.createdAt
    });
    emitAdminAlert('chat', { title: 'নতুন সাপোর্ট মেসেজ', message: chat.message });
  } catch (err) { console.error('emitUserSupportMessage error:', err.message); }
};

// চ্যাটে মেসেজ আদান-প্রদান হলে কথোপকথন "সক্রিয়" হয়: অ্যাডমিন উত্তর দিলে connected,
// ইউজার লিখলে (সক্রিয় অনুরোধ না থাকলে) waiting। ব্যর্থ হলেও মেসেজ পাঠানো আটকায় না।
async function advanceSupportStatus(userId, fromAdmin) {
  try {
    const next = fromAdmin ? 'connected' : 'waiting';
    const guard = fromAdmin
      ? `support_status IS DISTINCT FROM 'connected'`
      : `support_status NOT IN ('waiting', 'connected')`;
    const r = await pool.query(
      `UPDATE users SET support_status = $2, support_status_updated_at = NOW()
        WHERE id = $1 AND role != 'admin' AND ${guard}`,
      [userId, next]
    );
    if (r.rowCount) notifySupportStatus(userId, next);
  } catch (err) {
    console.error('support status advance error:', err.message);
  }
}

const notifyAdminsSeen = (userId) => {
  const bus = emitBus(); if (!bus || !userId) return;
  try { bus.to('support').emit('messages_seen', { by: Number(userId) }); }
  catch (err) { console.error('notifyAdminsSeen error:', err.message); }
};

// ===== লাইভ সাপোর্ট স্ট্যাটাস =====
// বিদ্যমান user:<id> room-এ ইউজারকে, ও বিদ্যমান admins room-এ সব admin-কে পাঠানো হয় —
// নতুন কোনো রুম/চ্যানেল তৈরি করা হয়নি।
const notifySupportStatus = (userId, status) => {
  const bus = emitBus(); if (!bus || !userId) return;
  try {
    bus.to(`user:${userId}`).emit('support_status', { status });
    bus.to('support').emit('support_status', { userId: Number(userId), status });
  } catch (err) { console.error('notifySupportStatus error:', err.message); }
};

let io;

// ==================== Worker → Socket: Redis emitter ====================
// worker.js কোনো Socket.IO সার্ভার চালায় না (io == null), তাই আগে স্কোর/অডস/সেটেলমেন্ট ইভেন্ট
// worker থেকে সংযুক্ত ক্লায়েন্টদের কাছে কখনো পৌঁছাত না। এখন io না থাকলে @socket.io/redis-emitter দিয়ে
// একই Redis Pub/Sub-এ publish করা হয়, যেখান থেকে web ইনস্ট্যান্সের redis-adapter তুলে নিয়ে নিজ নিজ
// ক্লায়েন্টদের পাঠায়। অ্যাডাপ্টার ও এমিটার *একই* Redis (REDIS_URL = noeviction স্টোর) ও একই key prefix
// (ডিফল্ট "socket.io") ব্যবহার করে — CACHE_REDIS_URL (allkeys-lru) নয়: Pub/Sub মেসেজ evict হয় না, তবু
// কাজের ধরন ও সংযোগ-সংখ্যা সেশন/কিউ স্টোরের সাথেই মেলানো।
let emitter = null;
let emitterInitTried = false;

function getEmitter() {
  if (rustBus.enabled()) return rustBus.bus;
  if (emitter || emitterInitTried) return emitter;
  emitterInitTried = true;
  const enabled = String(process.env.REDIS_ENABLED || 'true').toLowerCase() !== 'false';
  const url = process.env.REDIS_URL;
  if (!enabled || !url) return null;
  try {
    const { Emitter } = require('@socket.io/redis-emitter');
    const Redis = require('ioredis');
    // offline queue চালু (ডিফল্ট): প্রথম কানেকশন সম্পন্ন হওয়ার আগের publish সারিতে থেকে কানেক্ট হলে যায়;
    // Redis ডাউন থাকলে maxRetriesPerRequest:1 দিয়ে দ্রুত reject হয় (নিচের র‍্যাপার সেটা গিলে ফেলে)।
    const client = new Redis(url, { maxRetriesPerRequest: 1 });
    client.on('error', (err) => console.warn('[socket-emitter] redis error:', err.message));
    // Emitter publish() ফলাফল await করে না — Redis ডাউন থাকলে rejected promise unhandledRejection হতো।
    // তাই পাতলা র‍্যাপার: ব্যর্থ publish নিঃশব্দে (লগ সহ) গিলে ফেলা হয়, ইভেন্ট হারায় কিন্তু প্রসেস নয়।
    const safeClient = {
      publish: (channel, msg) => client.publish(channel, msg).catch((err) => {
        console.warn('[socket-emitter] publish failed (event dropped):', err.message);
        return 0;
      })
    };
    emitter = new Emitter(safeClient);
    console.log('✅ Socket.io Redis emitter ready (worker → clients via adapter)');
  } catch (err) {
    console.warn('⚠️ Socket.io Redis emitter init failed:', err.message);
    emitter = null;
  }
  return emitter;
}

// ইভেন্ট পাঠানোর টার্গেট: web প্রসেসে সরাসরি io, worker-এ Redis emitter (দুটোরই .to(room).emit / .emit একই আকৃতি)।
const emitBus = () => guardBus(io || getEmitter());

// Redis adapter clients (pub/sub)
let pubClient = null;
let subClient = null;

// ===== অ্যাডমিন প্যানেলে রিয়েল-টাইম নোটিফিকেশন (ডিপোজিট/উইথড্র/চ্যাট) =====
// type: 'deposit' | 'withdraw' | 'chat'
const emitAdminAlert = (type, data = {}) => {
  const bus = emitBus(); if (!bus) return;
  try {
    // চ্যাটের লেখা শুধু সাপোর্ট দেখার অনুমতি যাদের আছে; বাকি অ্যালার্ট সব অ্যাডমিন
    const room = type === 'chat' ? bus.to('support') : bus.to('admins');
    room.emit('admin_alert', {
      type,
      title: data.title || '',
      message: data.message || '',
      createdAt: new Date()
    });
  } catch (err) {
    console.error('emitAdminAlert error:', err.message);
  }
};

// প্রতিটি privileged সিদ্ধান্ত DB state থেকে নেওয়া হয়, session snapshot থেকে নয়।
const AUTH_CACHE_TTL_MS = 10 * 1000;
// PHASE 8: এই দুটি Map user-নিয়ন্ত্রিত key নিয়ে বাড়ে। সীমা না থাকলে দীর্ঘ
// uptime-এ distinct user সংখ্যার সমান হয়ে memory খেয়ে ফেলবে। তাই সীমা +
// মেয়াদোত্তীর্ণ entry ছাঁটাই।
const AUTH_CACHE_MAX_ENTRIES = 5000;
const socketAuthCache = new Map();

// মেয়াদ শেষ হওয়া entry সরায়; তাতেও জায়গা না হলে সবচেয়ে পুরনো গুলো বাদ দেয়
function pruneAuthCache() {
  const now = Date.now();
  for (const [key, entry] of socketAuthCache) {
    if (now - entry.at >= AUTH_CACHE_TTL_MS) socketAuthCache.delete(key);
  }
  if (socketAuthCache.size <= AUTH_CACHE_MAX_ENTRIES) return;
  // Map insertion order অনুসরণ করে, তাই প্রথম key গুলোই সবচেয়ে পুরনো
  const excess = socketAuthCache.size - AUTH_CACHE_MAX_ENTRIES;
  let removed = 0;
  for (const key of socketAuthCache.keys()) {
    socketAuthCache.delete(key);
    if (++removed >= excess) break;
  }
}

async function verifyUserState(userId) {
  const cached = socketAuthCache.get(Number(userId));
  if (cached && Date.now() - cached.at < AUTH_CACHE_TTL_MS) return cached.value;

  let value = null;
  try {
    const r = await pool.query(
      'SELECT id, username, role, is_banned, deleted_at FROM users WHERE id = $1',
      [userId]
    );
    const row = r.rows[0];
    if (row && !row.is_banned && !row.deleted_at) {
      const isAdmin = row.role === 'admin';
      const perms = isAdmin ? await require('./rbac').getUserPermissions(row.id) : null;
      const can = (key) => !!perms && (perms.isSuperAdmin || perms.permissions[key] === true);
      value = {
        id: row.id, username: row.username, role: row.role, isAdmin,
        canViewSupport: can('support_view'), canReplySupport: can('support_reply')
      };
    }
  } catch (err) {
    console.error('socket verifyUserState error:', err.message);
    return null; // fail-closed
  }

  if (socketAuthCache.size >= AUTH_CACHE_MAX_ENTRIES) pruneAuthCache();
  socketAuthCache.set(Number(userId), { at: Date.now(), value });
  return value;
}

// ban/demote/role বদল সঙ্গে সঙ্গে কার্যকর: cache মোছা + খোলা সংযোগ বন্ধ (room-এ থাকলে বার্তা পেতেই থাকত)
function invalidateSocketAuth(userId) {
  socketAuthCache.delete(Number(userId));
  if (rustBus.enabled()) rustBus.forget(userId);
  disconnectRoom(`user:${Number(userId)}`);
}

function disconnectRoom(room) {
  const bus = emitBus(); if (!bus) return;
  try { bus.in(room).disconnectSockets(true); } catch (err) { console.error('socket disconnect error:', err.message); }
}

/** সেশন বাতিল/লগআউট হলে ওই সেশনের খোলা সংযোগও বন্ধ */
const disconnectSession = (sid) => { if (sid) disconnectRoom(`sid:${sid}`); };

function joinAdminRooms(socket, verified) {
  socket.join('admins');
  if (verified.canViewSupport) socket.join('support');
}

const { ADMIN_MAX_MS } = require('../middleware/sessionLifetime');

// ===== প্রতি সংযোগে সব ইভেন্টের সীমা =====
const EVENTS = { // ইভেন্ট → পাঠানো মানের সাধারণ যাচাই
  joinMatch: (v) => ['string', 'number'].includes(typeof v),
  join_matches: () => true,
  leave_matches: () => true,
  join: () => true,
  join_admin: () => true,
  send_message: (v) => v !== null && typeof v === 'object' && !Array.isArray(v) && typeof v.message === 'string'
};
const EVENT_LIMIT = 40; // ১০ সেকেন্ডে
const EVENT_WINDOW_MS = 10 * 1000;
const MAX_ROOMS = 100;

function eventGate(socket) {
  let start = Date.now();
  let count = 0;
  return ([event, value], next) => {
    const now = Date.now();
    if (now - start > EVENT_WINDOW_MS) { start = now; count = 0; }
    count += 1;
    if (count > EVENT_LIMIT * 5) return socket.disconnect(true); // থামছে না এমন সংযোগ বন্ধ
    if (count > EVENT_LIMIT || !Object.hasOwn(EVENTS, event) || !EVENTS[event](value)) return undefined;
    return next();
  };
}

const initSocket = (server, sessionMiddleware) => {
  if (rustBus.enabled()) return rustBus.bus; // সংযোগ ধরে সামনের Rust সার্ভার (server-rs/src/hub.rs)
  // ===== নিরাপত্তা: Socket.IO-র origin পলিসি এখন মূল অ্যাপের সাথে অভিন্ন =====
  // এখন utils/allowedOrigins.js-এর একই allow-list দুই লেয়ারেই প্রযোজ্য, আর fail-closed — তালিকায় না থাকলে সংযোগ
  // প্রত্যাখ্যাত।
  io = new Server(server, {
    // শুধু WebSocket: একাধিক web ইনস্ট্যান্সে HTTP long-polling "Session ID unknown" ঘটায় (sticky session নেই)।
    // ক্লায়েন্টের তালিকা public/js/socket-client.js-এ — দুটো একসাথে বদলাতে হবে।
    transports: ['websocket'],
    // মেসেজ সাইজ লিমিট: ডিফল্ট 1MB-ও একটা সকেট থেকে বড় পে-লোড স্প্যাম করার সুযোগ দেয়;
    // চ্যাট মেসেজ/ইভেন্ট পে-লোডের জন্য 64KB যথেষ্ট (ফাইল আপলোড আলাদা HTTP রুটে হয়)।
    maxHttpBufferSize: 64 * 1024,
    // CORS হেডার WebSocket handshake আটকায় না, তাই Origin এখানেই যাচাই হয়: অনুমোদিত তালিকা বা এই সাইট নিজে।
    allowRequest(req, callback) {
      const { origin, host } = req.headers;
      callback(null, originVerified(req.headers) && (isAllowedOrigin(origin, { allowMissing: true }) || isSameHost(origin, host)));
    },
    cors: {
      origin(origin, callback) {
        // ব্রাউজার WebSocket/polling handshake-এ সবসময় Origin পাঠায়। Origin না থাকা মানে
        // নন-ব্রাউজার ক্লায়েন্ট (নেটিভ অ্যাপ/সার্ভার-টু-সার্ভার) — HTTP লেয়ারের মতোই অনুমোদিত,
        // কারণ সেখানে ব্রাউজারের অ্যাম্বিয়েন্ট কুকি স্বয়ংক্রিয়ভাবে যুক্ত হয় না।
        callback(null, isAllowedOrigin(origin, { allowMissing: true }));
      },
      credentials: true,
      methods: ["GET", "POST"]
    }
  });

  // ===== নিরাপত্তা: socket handshake-এর সাথে Express session যুক্ত করা =====
  // এর ফলে socket.request.session.user থেকে আসল লগইন করা ইউজার/রোল পাওয়া যাবে,
  // ক্লায়েন্ট যা দাবি করে (senderId, isAdmin) তা আর বিশ্বাস করা হবে না।
  if (sessionMiddleware) {
    io.engine.use(sessionMiddleware);
  }

  io.on("connection", (socket) => {
    socket.use(eventGate(socket));
    socket.use((_packet, next) => dbContext.runForSession(() => socket.request.session, next));
    console.log("🟢 User connected:", socket.id);

    const getSessionUser = () => {
      const s = socket.request && socket.request.session;
      return (s && s.user) ? s.user : null;
    };

    // লগইন করা থাকলে সাথে সাথে নিজের চ্যাট রুমে ও (অ্যাডমিন হলে) admins রুমে জয়েন করানো
    // connection-এ room join করার আগে DB থেকে প্রকৃত state যাচাই করা হয়
    const sessionUser = getSessionUser();
    const { adminLoginAt } = (socket.request && socket.request.session) || {};
    if (adminLoginAt) { // অ্যাডমিন সেশনের সর্বোচ্চ মেয়াদ সকেটেও চলে
      // setTimeout ২৪ দিনের বেশি ধরে না (বেশি দিলে সাথে সাথে চলে); তত দিন একটানা খোলা সকেট আবার যুক্ত হয়
      const end = setTimeout(() => socket.disconnect(true), Math.min(2 ** 31 - 1, Math.max(0, adminLoginAt + ADMIN_MAX_MS - Date.now())));
      if (end.unref) end.unref();
      socket.on('disconnect', () => clearTimeout(end));
    }
    if (sessionUser) {
      verifyUserState(sessionUser.id).then((verified) => {
        if (!verified) {
          // ban/deleted অ্যাকাউন্ট কোনো room পাবে না
          try { socket.disconnect(true); } catch (e) { /* already gone */ }
          return;
        }
        socket.join(`user:${verified.id}`);
        if (socket.request.sessionID) socket.join(`sid:${socket.request.sessionID}`);
        if (verified.isAdmin) joinAdminRooms(socket, verified);
      }).catch((err) => console.error('socket connection verify error:', err.message));
    }

    // ===== ম্যাচ রুম (লাইভ স্কোর) — পাবলিক তথ্য, লগইন লাগবে না =====
    socket.on("joinMatch", (matchId) => {
      // room name-এ যা খুশি ঢোকানো যেত; শুধু positive integer গ্রহণ করা হয়
      const id = Number(matchId);
      if (!Number.isSafeInteger(id) || id <= 0 || socket.rooms.size >= MAX_ROOMS) return;
      socket.join(`match:${id}`);
    });
    socket.on("join_matches", () => socket.join("matches"));
    socket.on("leave_matches", () => socket.leave("matches"));

    // ===== ইউজার নিজের চ্যাট রুমে জয়েন — শুধু নিজের রুমে, session দিয়ে যাচাই করে =====
    socket.on("join", async () => {
      const u = getSessionUser();
      if (!u) return;
      const verified = await verifyUserState(u.id);
      if (!verified) return;
      socket.join(`user:${verified.id}`);
    });

    // ===== অ্যাডমিন চ্যাট রুম — শুধু আসল admin session হলেই =====
    socket.on("join_admin", async () => {
      const u = getSessionUser();
      if (!u) return;
      // session-এর role নয়, DB-র বর্তমান role দেখে সিদ্ধান্ত
      const verified = await verifyUserState(u.id);
      if (!verified || !verified.isAdmin) return;
      joinAdminRooms(socket, verified);
    });

    // ===== চ্যাট মেসেজ পাঠানো/গ্রহণ =====
    socket.on("send_message", async (data) => {
      try {
        const u = getSessionUser();
        if (!u) return; // লগইন ছাড়া মেসেজ পাঠানো যাবে না

        // sender-এর প্রকৃত অবস্থা DB থেকে যাচাই
        const verified = await verifyUserState(u.id);
        if (!verified) return;

        const senderId = verified.id; // senderId কখনো client থেকে নেওয়া হয় না

        if (!(await allowChatMessage(senderId))) return; // রেট-লিমিট

        const isAdmin = verified.isAdmin;
        // সাধারণ user-এর বার্তা সবসময় support-এর উদ্দেশ্যে, তাই receiver null রাখা হয়।
        let receiverId = null;
        if (isAdmin) {
          if (!verified.canReplySupport) return;
          const parsedReceiver = Number(data && data.receiverId);
          if (!Number.isSafeInteger(parsedReceiver) || parsedReceiver <= 0) return;
          receiverId = parsedReceiver;
        }
        const message = (data && data.message) || null;
        // শুধু লেখা — ক্লায়েন্টের পাঠানো fileUrl/fileType উপেক্ষিত
        if (typeof message !== 'string' || !message.trim()) return;

        // সার্ভার-সাইড দৈর্ঘ্য সীমা — ক্লায়েন্টের textarea-র maxlength বিশ্বাসযোগ্য নয়;
        // সীমা ছাড়া একটামাত্র মেসেজেই DB row/broadcast/Telegram পে-লোড ফুলিয়ে দেওয়া যেত।
        const MAX_MESSAGE_LEN = 4000;
        if (message.length > MAX_MESSAGE_LEN) return;

        const createdAt = new Date();

        // ডেটাবেসে সেভ
        const saved = await pool.query(
          `INSERT INTO chat_messages (sender_id, receiver_id, message, is_admin, created_at)
           VALUES ($1, $2, $3, $4, $5) RETURNING id`,
          [senderId, receiverId, message, isAdmin, createdAt]
        );

        const payload = {
          senderId,
          receiverId,
          message,
          isAdmin,
          fileUrl: null,
          fileType: null,
          createdAt
        };

        if (isAdmin) {
          // অ্যাডমিন → নির্দিষ্ট ইউজারের কাছে
          if (receiverId) {
            emitBus().to(`user:${receiverId}`).emit("new_message", payload);
            await advanceSupportStatus(receiverId, true);
            // 'ইনটারনাল মেসেজ' আইকনের ব্যাজ সাথে সাথে আপডেট (chat_messages আনরিড কাউন্ট)
            try {
              const { emitBadgeUpdate } = require('./notify');
              emitBadgeUpdate(receiverId);
            } catch (e) { console.error('chat badge emit error:', e.message); }
          }
        } else {
          // ইউজার → সব অ্যাডমিনের কাছে
          emitBus().to("support").emit("new_message", payload);
          emitAdminAlert('chat', {
            title: 'নতুন সাপোর্ট মেসেজ',
            message
          });
          notifySupportMessage({
            userId: senderId,
            username: u.username,
            messageId: saved && saved.rows && saved.rows[0] ? saved.rows[0].id : null,
            message
          });
          await advanceSupportStatus(senderId, false);
        }
      } catch (err) {
        console.error("send_message error:", err.message);
      }
    });

    socket.on("disconnect", () => {
      console.log("🔴 User disconnected:", socket.id);
    });
  });

  // ===== মাল্টি-ইনস্ট্যান্স স্কেলিং: Redis Pub/Sub Adapter সংযোজন =====
  // একাধিক নোড ইনস্ট্যান্স (Render Web Instance A ও B) থাকলে যাতে Instance A-তে
  // তৈরি হওয়া স্কোর বা অডস পরিবর্তন Instance B-তে যুক্ত ক্লায়েন্টদের কাছে
  // তাৎক্ষণিকভাবে পৌঁছায়। Redis না থাকলে স্বয়ংক্রিয়ভাবে in-memory মোডে চলে।
  const redisEnabled = String(process.env.REDIS_ENABLED || 'true').toLowerCase() !== 'false';
  const redisUrl = process.env.REDIS_URL;

  if (redisEnabled && redisUrl) {
    try {
      const { createAdapter } = require('@socket.io/redis-adapter');
      const Redis = require('ioredis');

      pubClient = new Redis(redisUrl, { maxRetriesPerRequest: null, lazyConnect: true });
      subClient = pubClient.duplicate();

      Promise.all([pubClient.connect(), subClient.connect()]).then(() => {
        io.adapter(createAdapter(pubClient, subClient));
        console.log("✅ Socket.io Redis adapter connected (multi-instance sync active)");
      }).catch((err) => {
        console.warn("⚠️ Socket.io Redis adapter connection error (falling back to memory):", err.message);
      });

      pubClient.on('error', (err) => console.warn('[socket-redis-pub] error:', err.message));
      subClient.on('error', (err) => console.warn('[socket-redis-sub] error:', err.message));
    } catch (err) {
      console.warn("⚠️ Socket.io Redis adapter initialization failed:", err.message);
    }
  }

  console.log("✅ Socket.io initialized");
  return io;
};

// অন্য মডিউল (যেমন services/notify.js) থেকে ইতিমধ্যে ইনিশিয়ালাইজড io ইনস্ট্যান্স পেতে
const getIo = () => io;

// Push a feed update to everyone watching the match / the match list.
// match: { id, status, score_a, score_b, overs }  markets: [{ id, type, name, status, odds, depth }]
const emitFeedUpdate = (match, markets = []) => {
  const bus = emitBus(); if (!bus || !match || !match.id) return;
  try {
    bus.to(`match:${match.id}`).emit('scoreUpdate', {
      matchId: match.id, score_a: match.score_a, score_b: match.score_b,
      overs: match.overs, status: match.status, timestamp: new Date()
    });
    if (match.live) bus.to(`match:${match.id}`).emit('liveUpdate', { matchId: match.id, live: match.live, timestamp: Date.now() });
    if (markets.length) {
      bus.to(`match:${match.id}`).emit('marketUpdate', { matchId: match.id, markets });
      emitOddsAndStatus(match.id, markets);
    }
    bus.to('matches').emit('matchListUpdate', {
      matchId: match.id, status: match.status, score_a: match.score_a, score_b: match.score_b, overs: match.overs
    });
  } catch (err) { console.error('emitFeedUpdate error:', err.message); }
};

// ===== Odds + suspension broadcasting =====
// oddsUpdate          { matchId, markets: [{ marketId, status, runners: [{ key, back, lay, backSize, laySize, status }] }] }
// marketStatusChange  { matchId, marketId, status }          (only when the status actually changed)
// runnerStatusChange  { matchId, marketId, runner, status }  (only when it actually changed)
// The client compares `back`/`lay` with what is on screen to pick the green/red flash,
// so the server does not need to remember previous prices — only previous statuses.
const lastStatus = new Map(); // marketId -> { status, runners: { key: status } }

function runnersOf(m) {
  const odds = (m.odds && typeof m.odds === 'object' && !Array.isArray(m.odds)) ? m.odds : {};
  const depth = (m.depth && typeof m.depth === 'object') ? m.depth : {};
  const rs = (m.runner_status && typeof m.runner_status === 'object') ? m.runner_status : {};
  const keys = new Set([...Object.keys(odds), ...Object.keys(depth), ...Object.keys(rs)]);
  return [...keys].map((key) => {
    const d = depth[key] || {};
    const back = odds[key] !== undefined ? Number(odds[key]) : (d.back != null ? Number(d.back) : null);
    return {
      key,
      back: Number.isFinite(back) ? back : null,
      lay: d.lay != null && Number.isFinite(Number(d.lay)) ? Number(d.lay) : null,
      backSize: d.back_size != null ? Number(d.back_size) : null,
      laySize: d.lay_size != null ? Number(d.lay_size) : null,
      status: String(rs[key] || 'open').toLowerCase() === 'suspended' ? 'suspended' : 'open'
    };
  });
}

function emitOddsAndStatus(matchId, markets) {
  const bus = emitBus(); if (!bus || !matchId || !Array.isArray(markets) || !markets.length) return;
  try {
    const room = `match:${matchId}`;
    const payload = markets.map((m) => ({ marketId: m.id, status: m.status, runners: runnersOf(m) }));
    bus.to(room).emit('oddsUpdate', { matchId, markets: payload, timestamp: Date.now() });

    for (const m of payload) {
      const prev = lastStatus.get(m.marketId);
      if (!prev || prev.status !== m.status) {
        bus.to(room).emit('marketStatusChange', { matchId, marketId: m.marketId, status: m.status });
      }
      const cur = {};
      for (const r of m.runners) {
        cur[r.key] = r.status;
        if (!prev || (prev.runners[r.key] || 'open') !== r.status) {
          bus.to(room).emit('runnerStatusChange', { matchId, marketId: m.marketId, runner: r.key, status: r.status });
        }
      }
      lastStatus.set(m.marketId, { status: m.status, runners: cur });
    }
    if (lastStatus.size > 20000) lastStatus.clear(); // crude bound; worst case = one redundant emit
  } catch (err) { console.error('emitOddsAndStatus error:', err.message); }
}

// For admin actions (suspend/open a whole market, suspend a single runner).
function emitMarketStatusChange(matchId, marketId, status) {
  const bus = emitBus(); if (!bus) return;
  try {
    bus.to(`match:${matchId}`).emit('marketStatusChange', { matchId, marketId, status });
    const prev = lastStatus.get(marketId) || { runners: {} };
    lastStatus.set(marketId, { status, runners: prev.runners });
  } catch (err) { console.error('emitMarketStatusChange error:', err.message); }
}
function emitRunnerStatusChange(matchId, marketId, runner, status) {
  const bus = emitBus(); if (!bus) return;
  try {
    bus.to(`match:${matchId}`).emit('runnerStatusChange', { matchId, marketId, runner, status });
    const prev = lastStatus.get(marketId) || { status: 'open', runners: {} };
    lastStatus.set(marketId, { status: prev.status, runners: { ...prev.runners, [runner]: status } });
  } catch (err) { console.error('emitRunnerStatusChange error:', err.message); }
}

// ===== লাইভ স্কোর আপডেট (আগের মতোই) =====
const updateLiveScore = async (matchId, scoreData) => {
  const bus = emitBus(); if (!bus) return;
  try {
    await pool.query(
      `UPDATE matches
       SET score_a = $1, score_b = $2, overs = $3, status = 'live'
       WHERE id = $4`,
      [scoreData.score_a, scoreData.score_b, scoreData.overs, matchId]
    );

    bus.to(`match:${matchId}`).emit("scoreUpdate", {
      matchId,
      score_a: scoreData.score_a,
      score_b: scoreData.score_b,
      overs: scoreData.overs,
      timestamp: new Date()
    });
  } catch (err) {
    console.error("Live score update error:", err.message);
  }
};

// ===== ডেমো (প্র্যাকটিস) কারেন্সি স্ট্যাটস — অ্যাডমিন ড্যাশবোর্ড =====
// মোট ডেমো সংখ্যাটি স্থায়ীভাবে নির্ধারিত (ফিক্সড) — এটি কোনো হিসাব থেকে আসে না,
// কেউ এটি পরিবর্তন/কমাতে-বাড়াতে পারবে না।
// বাকি তিনটি স্ট্যাট এখন সরাসরি ইউজারের আসল ব্যালেন্স (coins) ও বাজি থেকে
// রিয়েল-টাইম হিসাব হয় — তাই এটা ইউজারের প্রোফাইলে দেখা ব্যালেন্সের সাথে মিলবে।
const TOTAL_DEMO_FIXED = 9999999;

const getDemoStats = () => dbContext.runAs('public', async () => {
  const heldByUsers = await pool.query(`SELECT COALESCE(SUM(coins),0) AS total FROM users`);
  // casino_bet এন্ট্রি নেগেটিভ (debit) সাইনে লেখা হয়। এখানে wagered টোটাল
  // ধনাত্মক দেখাতে -amount নেওয়া হচ্ছে (আচরণ অপরিবর্তিত রাখা)।
  const casinoWagered = await pool.query(
    `SELECT COALESCE(SUM(-amount),0) AS total FROM coin_transactions WHERE type='casino_bet'`
  );
  const sportsWagered = await pool.query(
    `SELECT COALESCE(SUM(stake),0) AS total FROM bets WHERE is_demo = false`
  );

  return {
    totalDemo: TOTAL_DEMO_FIXED,
    userHeldDemo: Number(heldByUsers.rows[0].total),
    casinoDemoWagered: Number(casinoWagered.rows[0].total),
    sportsDemoWagered: Number(sportsWagered.rows[0].total)
  };
});

// ===== পেমেন্ট মেথড পরিবর্তনের রিয়েল-টাইম সংকেত =====
// পে-লোডে ইচ্ছাকৃতভাবে কোনো অ্যাকাউন্ট নম্বর/অ্যাডমিন তথ্য নেই — এটা শুধু
// "কিছু বদলেছে" সংকেত। ক্লায়েন্ট এরপর সার্ভারের API থেকে অনুমোদিত, sanitized
// তালিকা নিজে fetch করে। অর্থাৎ socket পে-লোড কখনো সত্যের উৎস নয়, ডেটাবেসই।
// updatedAt ক্লায়েন্টকে স্টেল ইভেন্ট (পুরনো ইভেন্ট দেরিতে পৌঁছানো) উপেক্ষা করতে দেয়।
const emitPaymentMethodsUpdated = () => {
  const bus = emitBus(); if (!bus) return;
  try {
    bus.emit('payment-methods:updated', { updatedAt: Date.now() });
  } catch (err) {
    console.error('emitPaymentMethodsUpdated error:', err.message);
  }
};

const broadcastDemoStats = async () => {
  const bus = emitBus(); if (!bus) return;
  try {
    const stats = await getDemoStats();
    bus.to("admins").emit("demo_stats_update", stats);
  } catch (err) {
    console.error("Demo stats broadcast error:", err.message);
  }
};

// ===== টিকার/অ্যানাউন্সমেন্ট রিয়েল-টাইম সংকেত =====
// অ্যাডমিন কোনো announcement তৈরি/টগল/মুছলে সব কানেক্টেড ক্লায়েন্টকে জানানো হয়;
// পে-লোডে বার্তার কন্টেন্ট নেই ইচ্ছাকৃতভাবে — ক্লায়েন্ট GET /api/ticker/active
// থেকেই sanitized তালিকা আনে, socket শুধু "রিফ্রেশ করো" সংকেত দেয়।
const emitTickerUpdate = (payload = {}) => {
  const bus = emitBus(); if (!bus) return;
  try {
    bus.emit('new_notice', { updatedAt: Date.now(), id: payload.id, type: payload.type });
  } catch (err) {
    console.error('emitTickerUpdate error:', err.message);
  }
};

module.exports = { emitSupportReply, emitUserSupportMessage, initSocket, getIo, getEmitter, emitFeedUpdate, emitOddsAndStatus, emitMarketStatusChange, emitRunnerStatusChange, invalidateSocketAuth, disconnectSession, emitPaymentMethodsUpdated, updateLiveScore, getDemoStats, broadcastDemoStats, emitAdminAlert, notifyUserSeen, notifyAdminsSeen, notifySupportStatus, allowChatMessage, emitTickerUpdate, CHAT_RATE_LIMIT, CHAT_RATE_WINDOW_SEC };
