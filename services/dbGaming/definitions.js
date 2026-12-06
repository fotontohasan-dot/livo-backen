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
const OPS = ['register', 'login', 'balance', 'deposit', 'withdraw', 'transferQuery', 'games', 'betRecords'];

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
    paths: {                         // UNVERIFIED
      register: '/api/user/create',
      login: '/api/user/login',
      balance: '/api/fund/balance',
      deposit: '/api/fund/deposit',
      withdraw: '/api/fund/withdraw',
      transferQuery: '/api/fund/query',
      games: '',
      betRecords: '/api/order/list'
    },
    fields: { ...COMMON_FIELDS, account: 'userName', orderNo: 'transferId', device: 'terminal' },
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
      REQUEST_FORMAT: 'form',
      SEND_PASSWORD: 'false',
      // API doc → Appendix → Supported currency: 44 = BDT (the Java sample's 1 is another currency)
      CURRENCY_CODE: '44',
      // API doc → return e.g. { status: true, msg: "success", code: "0000", data: {...} }
      SUCCESS_CODES: '0000',
      // provider confirmed (Dec 2026): this merchant runs Single Wallet → callbacks at
      // /wallet-callback/panda-sports/{transfer,status,balance} (services/dbGaming/pandaSeamless.js)
      WALLET_MODE: 'single'
    }
  },

  'db-esports': {
    id: 'db-esports',
    envPrefix: 'DB_ESPORTS',
    label: 'DB eSports',
    category: 'esports',
    lobbyName: 'DB eSports',
    hasCatalogue: false,
    // Bet records are read from the "pull" host (DB_ESPORTS_DATA_URL)
    paths: {                         // UNVERIFIED
      register: '/api/member/register',
      login: '/api/member/login',
      balance: '/api/fund/getBalance',       // doc (transfer mode)
      deposit: '/api/fund/deposit',
      withdraw: '/api/fund/withdraw',
      transferQuery: '/api/fund/transferQuery',
      games: '',
      betRecords: '/api/order/pull'
    },
    fields: {
      ...COMMON_FIELDS, merchantCode: 'merchant', account: 'username', orderNo: 'merOrderId',
      timestamp: 'time', currency: 'currency_code', password: 'password'
    },
    // From the provider's API doc (doc.p4x6n.com, Dec 2026): sign = md5 of every parameter
    // plus key=<secret>, sorted by name, joined k=v&…, lowercase; time in Unix seconds;
    // currency_code 44 = BDT (Appendix 6.3). Single Wallet confirmed by the provider:
    // callbacks at /wallet-callback/db-esports/{transfer,balance} (services/dbGaming/esportsSeamless.js).
    defaults: {
      SIGN_MODE: 'md5-sorted-inline',
      SIGN_CASE: 'lower',
      SIGN_FIELD: 'sign',
      TIMESTAMP_UNIT: 's',
      CURRENCY_CODE: '44',
      WALLET_MODE: 'single'
    }
  },

  'db-slots': {
    id: 'db-slots',
    envPrefix: 'DB_SLOTS',
    label: 'DB Slots (Duobao)',
    category: 'slots',
    lobbyName: 'DB Slots',
    hasCatalogue: true,              // one card per game (game list API, or DB_SLOTS_GAMES JSON)
    // OpenAPI = login/register, order status, balance, password; Bet Info = bet records (DB_SLOTS_DATA_URL)
    paths: {                         // UNVERIFIED
      register: '/api/player/register',
      login: '/api/player/login',
      balance: '/api/player/balance',
      deposit: '/api/transfer/in',
      withdraw: '/api/transfer/out',
      transferQuery: '/api/transfer/query',
      games: '/api/game/list',
      betRecords: '/api/bet/record'
    },
    fields: { ...COMMON_FIELDS, merchantCode: 'platformCode', account: 'playerName' }
  }
};

const IDS = Object.keys(DEFINITIONS);

function get(id) { return DEFINITIONS[id] || null; }

module.exports = { DEFINITIONS, IDS, OPS, COMMON_FIELDS, PARENT_CODES, get };
