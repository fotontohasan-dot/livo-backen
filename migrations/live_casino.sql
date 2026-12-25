-- migrations/live_casino.sql
-- ---------------------------------------------------------------------------
-- Live Client Dock API (Transfer Wallet model) — schema.
--
-- Idempotent: every statement is IF NOT EXISTS, so it is safe to run on each
-- boot (migrations.js calls migrations/liveCasino.js which executes this file
-- inside the global migration advisory lock).
--
-- Money invariant kept by services/liveCasinoWallet.js:
--   users.coins changes ONLY together with a coin_transactions row of equal
--   amount, in the same DB transaction (same rule as services/wallet/index.js).
--   ledger types used:
--     live_casino_transfer_in   (-amount)  main wallet -> live wallet (debited before the API call)
--     live_casino_refund        (+amount)  deposit confirmed NOT executed by provider
--     live_casino_transfer_out  (+amount)  live wallet -> main wallet (credited only after provider confirms)
-- ---------------------------------------------------------------------------

-- 1. One provider sub-account per user --------------------------------------
CREATE TABLE IF NOT EXISTS live_casino_accounts (
  id                  SERIAL PRIMARY KEY,
  user_id             INTEGER NOT NULL UNIQUE REFERENCES users(id) ON DELETE RESTRICT,
  login_name          VARCHAR(50) NOT NULL UNIQUE,          -- prefix + id, 8..50 chars
  login_password_enc  TEXT NOT NULL,                        -- utils/secretBox (AES-256-GCM)
  odd_type            VARCHAR(20) NOT NULL,
  status              VARCHAR(20) NOT NULL DEFAULT 'active' -- active | suspended
                      CHECK (status IN ('active', 'suspended')),
  bet_enabled         BOOLEAN NOT NULL DEFAULT true,
  -- Row is written BEFORE /create/v1 so concurrent first launches agree on one
  -- password; flipped to true once the provider confirms (200 or 20000).
  provider_created    BOOLEAN NOT NULL DEFAULT false,
  last_known_balance  NUMERIC(14,2),
  balance_synced_at   TIMESTAMPTZ,
  created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 2. Every money movement between main wallet and live wallet ---------------
-- status machine:
--   pending   request is (or was) in flight. At most ONE per user (partial unique
--             index below) — serialises transfers per user at DB level.
--   unknown   provider answer was ambiguous (timeout / 98888 / 95555 / 96666 /
--             30006 ...). Must be verified with /transfer/v1 before any refund
--             or credit. Picked up by workers/liveBetSyncWorker.js.
--   success   provider confirmed. (deposit: already debited; withdraw: credited)
--   failed    provider confirmed NOT executed. (withdraw: nothing to do)
--   refunded  deposit confirmed NOT executed and the local debit was reversed.
--   manual_review  could not be resolved automatically — admin must decide.
CREATE TABLE IF NOT EXISTS live_wallet_transfers (
  id                BIGSERIAL PRIMARY KEY,
  transfer_no       VARCHAR(50) NOT NULL UNIQUE,            -- provider "serial number" (<= 50 chars)
  idempotency_key   VARCHAR(100),                           -- client supplied (Idempotency-Key header)
  user_id           INTEGER NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
  login_name        VARCHAR(50) NOT NULL,
  direction         VARCHAR(3) NOT NULL CHECK (direction IN ('in', 'out')),
  amount            NUMERIC(14,2) NOT NULL CHECK (amount > 0),   -- BDT (our wallet)
  provider_amount   NUMERIC(14,2),                                -- amount sent to the provider (DB_LIVE_RATE applied)
  status            VARCHAR(20) NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending', 'unknown', 'success', 'failed', 'refunded', 'manual_review')),
  source            VARCHAR(20) NOT NULL DEFAULT 'manual',  -- manual | game_entry | fast_game | exit | admin
  local_debited     BOOLEAN NOT NULL DEFAULT false,         -- deposit: main wallet debited
  local_credited    BOOLEAN NOT NULL DEFAULT false,         -- withdraw: main wallet credited / deposit: refunded
  provider_code     VARCHAR(20),
  provider_message  TEXT,
  check_attempts    INTEGER NOT NULL DEFAULT 0,
  next_check_at     TIMESTAMPTZ,
  last_checked_at   TIMESTAMPTZ,
  resolved_at       TIMESTAMPTZ,
  resolved_by       VARCHAR(30),                            -- api | transfer_query | worker | admin:<id>
  response_payload  JSONB,
  created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
ALTER TABLE live_wallet_transfers ADD COLUMN IF NOT EXISTS provider_amount NUMERIC(14,2);
CREATE UNIQUE INDEX IF NOT EXISTS uq_live_transfers_idem
  ON live_wallet_transfers (user_id, idempotency_key) WHERE idempotency_key IS NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS uq_live_transfers_one_inflight
  ON live_wallet_transfers (user_id) WHERE status = 'pending';
CREATE INDEX IF NOT EXISTS idx_live_transfers_unresolved
  ON live_wallet_transfers (next_check_at) WHERE status IN ('pending', 'unknown');
CREATE INDEX IF NOT EXISTS idx_live_transfers_user
  ON live_wallet_transfers (user_id, created_at DESC);

-- 3. Synced bet history -------------------------------------------------------
CREATE TABLE IF NOT EXISTS live_bet_records (
  id                  BIGSERIAL PRIMARY KEY,
  bet_id              VARCHAR(64) NOT NULL UNIQUE,          -- provider bet/order id
  user_id             INTEGER REFERENCES users(id) ON DELETE SET NULL,
  login_name          VARCHAR(50) NOT NULL,
  game_type_id        VARCHAR(20),
  game_type_name      VARCHAR(100),
  game_kind           VARCHAR(30),                          -- parser key (dragon_tiger, roulette …)
  table_code          VARCHAR(50),
  round_no            VARCHAR(64),
  bet_point           VARCHAR(100),
  bet_amount          NUMERIC(14,2) NOT NULL DEFAULT 0,
  valid_bet_amount    NUMERIC(14,2) NOT NULL DEFAULT 0,
  net_amount          NUMERIC(14,2) NOT NULL DEFAULT 0,     -- player win/loss (+ win, - loss)
  payout_amount       NUMERIC(14,2) NOT NULL DEFAULT 0,
  currency            VARCHAR(10),
  bet_status          VARCHAR(20),                          -- raw provider status
  is_settled          BOOLEAN NOT NULL DEFAULT false,
  is_void             BOOLEAN NOT NULL DEFAULT false,
  card_info           TEXT,                                 -- raw cardInfo / result string
  parsed_result       JSONB,                                -- utils/liveCardParser output
  bet_time            TIMESTAMPTZ,
  settle_time         TIMESTAMPTZ,
  raw                 JSONB NOT NULL,
  effects_applied_at  TIMESTAMPTZ,                          -- turnover / VIP / rebate counted (once)
  created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_live_bets_user_time ON live_bet_records (user_id, bet_time DESC);
CREATE INDEX IF NOT EXISTS idx_live_bets_effects_pending
  ON live_bet_records (id) WHERE is_settled = true AND effects_applied_at IS NULL;

-- 4. Sync cursors for the data interfaces ------------------------------------
CREATE TABLE IF NOT EXISTS live_sync_state (
  key          VARCHAR(50) PRIMARY KEY,                     -- bet_record | bet_history
  cursor_time  TIMESTAMPTZ,
  cursor_extra JSONB,
  last_run_at  TIMESTAMPTZ,
  last_status  VARCHAR(20),
  last_message TEXT,
  updated_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 5. Single wallet: bad debts (真人单一钱包 §4.5 gamePayout) -------------------
-- A negative payout (CANCEL / REPAYOUT round) larger than the player's balance:
-- we deduct what is there and record the rest here, as the provider requires.
CREATE TABLE IF NOT EXISTS live_bad_debts (
  id             BIGSERIAL PRIMARY KEY,
  user_id        INTEGER REFERENCES users(id),
  login_name     VARCHAR(64) NOT NULL,
  transfer_no    VARCHAR(32) NOT NULL UNIQUE,
  transfer_type  VARCHAR(30),
  round_no       VARCHAR(64),
  payout_amount  NUMERIC(18,4) NOT NULL,                   -- provider amount (negative)
  deducted       NUMERIC(18,4) NOT NULL,                   -- provider amount actually taken
  bad_amount     NUMERIC(18,4) NOT NULL,                   -- provider amount still owed (positive)
  bad_amount_bdt NUMERIC(18,2) NOT NULL,
  status         VARCHAR(20) NOT NULL DEFAULT 'open',      -- open | recovered | written_off
  note           TEXT,
  created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  resolved_at    TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_live_bad_debts_open ON live_bad_debts (user_id) WHERE status = 'open';

-- 6. Single wallet: activity rebate records (§4.8 activityRebate, record only) --
CREATE TABLE IF NOT EXISTS live_activity_rebates (
  detail_id      VARCHAR(32) PRIMARY KEY,
  user_id        INTEGER REFERENCES users(id),
  login_name     VARCHAR(64),
  activity_type  INTEGER,
  activity_id    VARCHAR(32),
  activity_name  VARCHAR(100),
  reward_amount  NUMERIC(18,4),
  created_time   VARCHAR(30),
  raw            JSONB NOT NULL,
  received_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- টার্নওভার/VIP/ক্যাশব্যাকে কত গোনা হয়েছিল, আর বাজি পরে বাতিল হলে তা ফেরত হয়েছে কি না
ALTER TABLE live_bet_records ADD COLUMN IF NOT EXISTS effects_amount NUMERIC(14,2);
ALTER TABLE live_bet_records ADD COLUMN IF NOT EXISTS effects_returned NUMERIC(14,2);
ALTER TABLE live_bet_records ADD COLUMN IF NOT EXISTS effects_reversed_at TIMESTAMPTZ;
CREATE INDEX IF NOT EXISTS idx_live_bets_reversal ON live_bet_records (id) WHERE is_void AND effects_amount IS NOT NULL AND effects_reversed_at IS NULL;
