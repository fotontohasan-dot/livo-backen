// services/dbGaming/definitions.js
// ---------------------------------------------------------------------------
// DB Gaming family — Panda Sports, DB eSports, DB Slots (DB Duobao Electronics / "DZ").
// (DB Live Casino has its own, older and fully documented stack: services/liveCasinoService.js.)
//
// One object per provider. Everything that only the provider's API document can tell us
// (endpoint paths, parameter names, signature rule, success codes) lives HERE, and every
// value can be overridden from the environment without a code change:
//
//   <P>_PATH_<OP>        e.g. PANDA_SPORTS_PATH_DEPOSIT=/api/fund/transfer
//   <P>_FIELD_<NAME>     e.g. DB_ESPORTS_FIELD_ACCOUNT=username
//   <P>_SIGN_MODE        see services/dbGaming/signer.js
//   <P>_SUCCESS_CODES    e.g. 0,200
//
// ⚠️ UNVERIFIED: the API documents (api-doc-2.dbsporxxxw1box.com, doc.p4x6n.com, the
//    Duobao Google Drive folder) could not be opened while this was written. The defaults
//    below follow the conventions of the DB Live API (same vendor) and must be checked
//    against the real documents before going live. Search for "UNVERIFIED".
//    The /api/admin/db-gaming/<provider>/health endpoint shows exactly what is sent.
// ---------------------------------------------------------------------------

// Parent / channel codes that the vendor says must NOT be used for API integration.
// A config that uses one of these is reported as a problem (integration stays off).
const PARENT_CODES = {
  'panda-sports': ['V266'],                       // Channel Partner: only tags bet data
  'db-slots': ['l1e44n01u80wzs2u5y'],              // parent merchant: back-office viewing only
  'db-esports': []
};

// Generic operation names used by the wallet / launch / sync code.
//   register      create the player on the provider (idempotent: "exists" is fine)
//   login         get a game URL for the player
//   balance       player balance on the provider
//   deposit       main wallet → provider   (money)
//   withdraw      provider → main wallet   (money)
//   transferQuery look up one transfer order by our order number
//   games         game catalogue (slots only)
//   betRecords    settled bet records for a time window
//   probe         cheap signed read used only by the admin health check (optional; else balance)
const OPS = ['register', 'login', 'balance', 'deposit', 'withdraw', 'transferQuery', 'games', 'betRecords', 'probe'];

// Generic parameter names → provider parameter names (UNVERIFIED defaults).
const COMMON_FIELDS = {
  merchantCode: 'merchantCode',
  account: 'loginName',
  password: 'loginPassword',
  currency: 'currency',
  amount: 'amount',
  orderNo: 'transferNo',
  gameId: 'gameId',
  lang: 'lang',
  device: 'deviceType',
  ip: 'ip',
  returnUrl: 'backurl',
  timestamp: 'timestamp',
  startTime: 'startTime',
  endTime: 'endTime',
  page: 'pageIndex',
  pageSize: 'pageSize'
};

const DEFINITIONS = {
  'panda-sports': {
    id: 'panda-sports',
    envPrefix: 'PANDA_SPORTS',
    label: 'Panda Sports',
    category: 'sports',
    lobbyName: 'Panda Sports',
    hasCatalogue: false,             // one lobby card — the sportsbook is a single page
    // Data host = API host unless PANDA_SPORTS_DATA_URL is set
    // Provider "Merchant dock API" doc (Dec 2026). balance/deposit/withdraw are transfer-mode
    // placeholders (not in the eWallet doc, never called in Single Wallet — the provider answers
    // 404 / 6005 "panda has no eWallet find bal."), kept only because configProblems() wants them.
    paths: {
      register: '/api/user/create',
      login: '/api/user/login',
      balance: '/api/fund/balance',
      deposit: '/api/fund/deposit',
      withdraw: '/api/fund/withdraw',
      transferQuery: '/api/fund/getTransferRecord',   // doc: Get A Transaction
      games: '',
      betRecords: '/api/bet/queryBetListV2',          // doc: Find Bet List (V2), ≤ 30 min per call
      probe: '/api/user/checkUserOnline'              // doc: View user if online (health check)
    },
    fields: { ...COMMON_FIELDS, account: 'userName', orderNo: 'transferId', device: 'terminal', lang: 'language', returnUrl: 'callbackUrl', page: 'pageNum' },
    // API doc → User Login (/api/user/login): login also creates the player on first use, so it
    // must carry the currency; terminal is "pc" or "mobile" (device risk control); language zh/en/…
    opFields: {
      register: ['userName', 'merchantCode', 'currency', 'timestamp'],
      login: ['userName', 'merchantCode', 'terminal', 'currency', 'timestamp', 'language', 'ip', 'callbackUrl'],
      transferQuery: ['merchantCode', 'transferId', 'timestamp'],
      betRecords: ['merchantCode', 'startTime', 'endTime', 'pageNum', 'pageSize', 'timestamp'],
      probe: ['userName', 'merchantCode', 'timestamp']
    },
    // Provider's own sample (tyDemo.java, POST /api/user/create): form-urlencoded body
    // { userName, merchantCode, timestamp(ms), currency: 1, signature } where
    // signature = md5(md5(userName&merchantCode&timestamp)&md5Key), 32-char lowercase,
    // no password. Login/currency/success code from the provider's API doc (screenshots).
    // These are the defaults; every one can still be overridden from env.
    defaults: {
      SIGN_MODE: 'md5-double',
      SIGN_CASE: 'lower',
      SIGN_FIELD: 'signature',
      SIGN_FIELDS: 'userName,merchantCode,timestamp',
      // API doc → User Login: MD5(MD5(merchantCode&userName&terminal&timestamp)&key)
      SIGN_FIELDS_LOGIN: 'merchantCode,userName,terminal,timestamp',
      // API doc → Get A Transaction / Find Bet List / View user if online
      SIGN_FIELDS_TRANSFER_QUERY: 'merchantCode,transferId,timestamp',
      SIGN_FIELDS_BET_RECORDS: 'merchantCode,startTime,endTime,timestamp',
      SIGN_FIELDS_PROBE: 'merchantCode,userName,timestamp',
      // bet-list start/end are 13-digit timestamps
      SYNC_TIME_FORMAT: 'ms',
      // Status Code table: 2003 = player repeat (register of an existing player)
      EXISTS_CODES: '2003',
      REQUEST_FORMAT: 'form',
      SEND_PASSWORD: 'false',
      // API doc → Appendix → Supported currency: 44 = BDT (the Java sample's 1 is another currency)
      CURRENCY_CODE: '44',
      // API doc → return e.g. { status: true, msg: "success", code: "0000", data: {...} }
      SUCCESS_CODES: '0000',
      // provider confirmed (Dec 2026): this merchant runs Single Wallet → callbacks at
      // /wallet-callback/panda-sports/{transfer,status,balance} (services/dbGaming/pandaSeamless.js)
      WALLET_MODE: 'single',
      // API doc → User Login: terminal "pc" or "mobile" — nothing else is accepted
      DEVICE_PC: 'pc',
      DEVICE_MOBILE: 'mobile'
    }
  },

  'db-esports': {
    id: 'db-esports',
    envPrefix: 'DB_ESPORTS',
    label: 'DB eSports',
    category: 'esports',
    lobbyName: 'DB eSports',
    hasCatalogue: false,
    // Provider API doc (doc.p4x6n.com, v2.2.7, Dec 2026). All calls are GET with the parameters
    // in the query string. Bet records come from the "pull" host (DB_ESPORTS_DATA_URL) and are
    // read by workers/dbGamingSync.js → syncEsports() (sign with interference characters).
    paths: {
      register: '/api/member/register',
      login: '/api/v2/member/login',
      balance: '/api/fund/getBalance',
      deposit: '/api/fund/transfer',        // transfer mode only (type 1); unused in Single Wallet
      withdraw: '/api/fund/transfer',       // transfer mode only (type 2)
      transferQuery: '/api/fund/transferQuery',
      games: '',
      betRecords: '/v2/pull/order/queryScroll'
    },
    fields: {
      ...COMMON_FIELDS, merchantCode: 'merchant', account: 'username', orderNo: 'merOrderId',
      timestamp: 'time', currency: 'currency_code', password: 'password', ip: 'client_ip'
    },
    // exactly the documented parameters per call (the provider signs its own list)
    opFields: {
      register: ['username', 'password', 'merchant', 'time', 'currency_code'],
      login: ['username', 'password', 'merchant', 'time', 'client_ip', 'lang'],
      balance: ['username', 'merchant', 'time'],
      deposit: ['username', 'merchant', 'merOrderId', 'amount', 'time', 'currency_code'],
      withdraw: ['username', 'merchant', 'merOrderId', 'amount', 'time', 'currency_code'],
      transferQuery: ['merOrderId', 'merchant', 'time']
    },
    opExtras: {
      register: { tester: 0 },                // 0 = real player
      deposit: { type: 1 },                   // 1-资金转入
      withdraw: { type: 2 }                   // 2-资金转出
    },
    /** client_ip must be the IPv4 address as a long integer; anything else is left out. */
    transform(op, p) {
      if (op !== 'login' || p.client_ip === undefined) return p;
      const m = /^(?:::ffff:)?(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(String(p.client_ip));
      const out = { ...p };
      if (m && m.slice(1).every((x) => Number(x) <= 255)) {
        out.client_ip = m.slice(1).reduce((acc, x) => acc * 256 + Number(x), 0);
      } else delete out.client_ip;
      return out;
    },
    // sign = md5 of every parameter plus key=<secret>, sorted by name, joined k=v&…, lowercase;
    // time in Unix seconds; currency_code 44 = BDT (Appendix 6.3); responses {status:"true", data}
    // with the error text in data. Single Wallet (provider confirmed): callbacks at
    // /wallet-callback/db-esports/{transfer,balance} (services/dbGaming/esportsSeamless.js).
    defaults: {
      SIGN_MODE: 'md5-sorted-inline',
      SIGN_CASE: 'lower',
      SIGN_FIELD: 'sign',
      TIMESTAMP_UNIT: 's',
      REQUEST_FORMAT: 'query',
      CODE_FIELD: 'status',
      SUCCESS_CODES: 'true',
      EXISTS_CODES: 'the username is already registered',
      NOT_FOUND_CODES: 'merOrderId not found',
      // production login answers "username or password is wrong" for a player it has never seen
      MEMBER_MISSING_CODES: 'username not exist,username or password is wrong',
      TRANSFER_SUCCESS_STATUSES: '3',
      TRANSFER_FAILED_STATUSES: '2',
      CURRENCY_CODE: '44',
      LANG: 'en',
      PREFIX: 'livo',
      WALLET_MODE: 'single'
    }
  },

  'db-slots': {
    id: 'db-slots',
    envPrefix: 'DB_SLOTS',
    label: 'DB Slots (Duobao)',
    category: 'slots',
    lobbyName: 'DB Slots',
    hasCatalogue: true,              // one card per game (gameConfig, or DB_SLOTS_GAMES JSON)
    // Doc "DB多寳电子API接入文档-单一钱包" V1.1.9: its own envelope (AES-CBC body, agent/timestamp/
    // randno/sign in the URL) — services/dbGaming/slotsApi.js. OpenAPI host (DB_SLOTS_API_URL) for
    // launch/gameConfig, Bet Info host (DB_SLOTS_DATA_URL) for queryGameOrders.
    // Callbacks: /wallet-callback/db-slots/{balanceChange,queryBalance,queryOrderStatus}.
    paths: {
      register: '/launchGame',         // launching creates the player — no separate register call
      login: '/launchGame',            // lobby; one game → /launchGameById
      balance: '/queryBalance',
      deposit: '/transferIn',          // transfer mode only (unused in Single Wallet)
      withdraw: '/transferOut',
      transferQuery: '/queryOrderStatus',
      games: '/gameConfig',
      betRecords: '/queryGameOrders'
    },
    fields: { ...COMMON_FIELDS, merchantCode: 'agent', account: 'memberId' },
    defaults: {
      SIGN_MODE: 'slots-aes',
      WALLET_MODE: 'single',
      PREFIX: 'livo'
    }
  }
};

const IDS = Object.keys(DEFINITIONS);

function get(id) { return DEFINITIONS[id] || null; }

module.exports = { DEFINITIONS, IDS, OPS, COMMON_FIELDS, PARENT_CODES, get };
