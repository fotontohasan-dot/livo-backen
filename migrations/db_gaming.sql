-- migrations/db_gaming.sql
-- ---------------------------------------------------------------------------
-- DB Gaming providers (Panda Sports, DB eSports, DB Slots) — transfer wallet schema.
-- Idempotent (IF NOT EXISTS everywhere); run on each boot by migrations/dbGaming.js
-- inside the global migration advisory lock.
--
-- Money invariant kept by services/dbGaming/wallet.js (same as live casino):
--   users.coins changes ONLY together with a coin_transactions row of equal amount,
--   in the same DB transaction. Ledger types:
--     dbg_transfer_in   (-amount)  main wallet -> provider (debited BEFORE the API call)
--     dbg_refund        (+amount)  deposit confirmed NOT executed by the provider
--     dbg_transfer_out  (+amount)  provider -> main wallet (credited only after the provider confirms)
-- ---------------------------------------------------------------------------

CREATE TABLE IF NOT EXISTS dbg_accounts (
  id                  SERIAL PRIMARY KEY,
  provider            VARCHAR(30) NOT NULL,                 -- panda-sports | db-esports | db-slots
  user_id             INTEGER NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
  login_name          VARCHAR(50) NOT NULL,
  login_password_enc  TEXT,                                 -- utils/secretBox (AES-256-GCM)
  status              VARCHAR(20) NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'suspended')),
  provider_created    BOOLEAN NOT NULL DEFAULT false,       -- true once register succeeded / "already exists"
  last_known_balance  NUMERIC(14,2),
  balance_synced_at   TIMESTAMPTZ,
  created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE (provider, user_id),
  UNIQUE (provider, login_name)
);

-- status machine: pending → success | failed | refunded | unknown → (query) → … | manual_review
CREATE TABLE IF NOT EXISTS dbg_transfers (
  id                BIGSERIAL PRIMARY KEY,
  provider          VARCHAR(30) NOT NULL,
  transfer_no       VARCHAR(50) NOT NULL UNIQUE,
  idempotency_key   VARCHAR(100),
  user_id           INTEGER NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
  login_name        VARCHAR(50) NOT NULL,
  direction         VARCHAR(3) NOT NULL CHECK (direction IN ('in', 'out')),
  amount            NUMERIC(14,2) NOT NULL CHECK (amount > 0),   -- BDT
  provider_amount   NUMERIC(14,2),                                -- provider currency (rate applied)
  status            VARCHAR(20) NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending', 'unknown', 'success', 'failed', 'refunded', 'manual_review')),
  source            VARCHAR(20) NOT NULL DEFAULT 'manual',        -- manual | game_entry | exit | admin
  local_debited     BOOLEAN NOT NULL DEFAULT false,
  local_credited    BOOLEAN NOT NULL DEFAULT false,
  provider_code     VARCHAR(30),
  provider_message  TEXT,
  check_attempts    INTEGER NOT NULL DEFAULT 0,
  next_check_at     TIMESTAMPTZ,
  last_checked_at   TIMESTAMPTZ,
  resolved_at       TIMESTAMPTZ,
  resolved_by       VARCHAR(30),
  response_payload  JSONB,
  created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_dbg_transfers_idem
  ON dbg_transfers (provider, user_id, idempotency_key) WHERE idempotency_key IS NOT NULL;
-- one in-flight transfer per user per provider
CREATE UNIQUE INDEX IF NOT EXISTS uq_dbg_transfers_one_inflight
  ON dbg_transfers (provider, user_id) WHERE status = 'pending';
CREATE INDEX IF NOT EXISTS idx_dbg_transfers_unresolved
  ON dbg_transfers (next_check_at) WHERE status IN ('pending', 'unknown');
CREATE INDEX IF NOT EXISTS idx_dbg_transfers_user ON dbg_transfers (user_id, created_at DESC);

-- settled bet records pulled from the provider (raw kept for audit)
CREATE TABLE IF NOT EXISTS dbg_bet_records (
  id                  BIGSERIAL PRIMARY KEY,
  provider            VARCHAR(30) NOT NULL,
  bet_id              VARCHAR(100) NOT NULL,
  user_id             INTEGER REFERENCES users(id) ON DELETE SET NULL,
  login_name          VARCHAR(50),
  game_id             VARCHAR(100),
  bet_amount          NUMERIC(16,2),        -- BDT
  valid_bet_amount    NUMERIC(16,2),        -- BDT
  payout_amount       NUMERIC(16,2),        -- BDT
  net_amount          NUMERIC(16,2),        -- BDT (payout - bet)
  status              VARCHAR(30),
  is_settled          BOOLEAN NOT NULL DEFAULT false,
  is_void             BOOLEAN NOT NULL DEFAULT false,
  bet_time            TIMESTAMPTZ,
  settle_time         TIMESTAMPTZ,
  effects_applied_at  TIMESTAMPTZ,
  raw                 JSONB,
  created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE (provider, bet_id)
);
CREATE INDEX IF NOT EXISTS idx_dbg_bets_pending_effects
  ON dbg_bet_records (id) WHERE is_settled = true AND effects_applied_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_dbg_bets_user ON dbg_bet_records (user_id, bet_time DESC);

CREATE TABLE IF NOT EXISTS dbg_sync_state (
  provider      VARCHAR(30) PRIMARY KEY,
  cursor_time   TIMESTAMPTZ,
  last_run_at   TIMESTAMPTZ,
  last_status   VARCHAR(20),
  last_message  TEXT
);

-- Panda Sports Single Wallet (services/dbGaming/pandaSeamless.js): the provider's
-- Callback Trade reported status 0 for a transferId we never applied → a late
-- add/deduct with that id is refused.
CREATE TABLE IF NOT EXISTS panda_wallet_closed (
  transfer_id TEXT PRIMARY KEY,
  status      TEXT NOT NULL,
  created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- টার্নওভার/VIP/ক্যাশব্যাকে কত গোনা হয়েছিল, আর বাজি পরে বাতিল হলে তা ফেরত হয়েছে কি না
ALTER TABLE dbg_bet_records ADD COLUMN IF NOT EXISTS effects_amount NUMERIC(14,2);
ALTER TABLE dbg_bet_records ADD COLUMN IF NOT EXISTS effects_returned NUMERIC(14,2);
ALTER TABLE dbg_bet_records ADD COLUMN IF NOT EXISTS effects_reversed_at TIMESTAMPTZ;
CREATE INDEX IF NOT EXISTS idx_dbg_bets_reversal ON dbg_bet_records (id) WHERE is_void AND effects_amount IS NOT NULL AND effects_reversed_at IS NULL;
