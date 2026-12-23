# DB Live Casino (api.obothapi.com)

## Files

| File | Role |
|---|---|
| `services/dbLiveService.js` | Public facade: `createMember`, `launchGame`, `getMemberBalance`, `transferBalance`, `checkTransferOrder`, `sweep`, `health` |
| `services/liveCasinoService.js` | Wire protocol: AES-ECB/CBC + MD5 envelope, 16 basic + 6 data interfaces, rate-limit backoff, read-only retries, masked JSON logs, BDT ↔ provider currency |
| `services/liveCasinoWallet.js` | Transfer-wallet money flows (debit-first deposit, confirm-then-credit withdraw, 98888 verification) |
| `services/dbLiveSeamless.js` + `routes/dbLiveCallback.js` | Single-wallet callbacks at `/wallet-callback/db-live` |
| `services/wallet/index.js` | Shared seamless wallet core (row lock, ledger, `provider_transactions` idempotency); added `tip()` and `effects:false` |
| `services/casinoProviders/dbLive.js` | Lobby provider `db-live` (cards in `/games` and the home "Live Casino" link) |
| `public/js/db-live-launcher.js` | Card/button launch, loading overlay, error toast, reports the return + balance refresh |
| `routes/liveCasinoRoutes.js` | `/api/live-casino/*` player + admin routes |
| `routes/dbLiveAdmin.js` | Admin health check |
| `workers/dbLiveBetSync.js` | Bet sync from `api-data.obothapi.com`, turnover effects, unresolved-transfer resolver |
| `migrations/live_casino.sql` | `live_casino_accounts`, `live_wallet_transfers`, `live_bet_records`, `live_sync_state` |

## Wallet modes (`DB_LIVE_WALLET_MODE`)

**transfer** (default): on launch the whole main wallet moves in (`DB_LIVE_AUTO_TRANSFER=all`). When the player opens any page of ours after a launch, `services/gameBalanceReturn.js` is told they are back and returns the balance once no transfer is unresolved, no open bet is known and the balance has not changed for `AUTO_RETURN_QUIET_SECONDS` (default 120). The scheduler job `game_balance_return` finishes this in the background; pages never wait. `POST /api/live-casino/sweep` is the player's own "return now" button. All money moves of one player share one lock (`services/walletMoveLock.js`). The main wallet is debited before a deposit goes out and credited only after a withdrawal is confirmed. A timeout or `98888` is checked with `/transfer/v1` and never refunded blindly.

**single**: no money leaves our database. DB Live calls one URL per interface under `/wallet-callback/db-live/`; register each of them in the merchant back office (the health check lists them as `callbackUrls`).

## Single-wallet callback contract (真人单一钱包API文档, checked against the 39 screenshots)

Request (通用API请求方式): `POST { merchantCode, transferNo?, params: "<JSON text>", signature: UPPER(MD5(params + DB_LIVE_MD5_KEY)), timestamp }`. `params` is plain JSON text, not encrypted (encrypted params are still accepted). The body is read as raw text, because `transferNo` and `betId` are 19-digit integers that JavaScript numbers would round; they are echoed back exactly.

Response is always HTTP 200: `{ code: 200, message, data: "<JSON text>", signature: UPPER(MD5(data + md5Key)) }`. When `code` is not 200 only `{ code, message }` is sent. DB Live waits 3 s.

| § | URL | What we do | Idempotency |
|---|---|---|---|
| 4.1 | `/getBalance` | `{ loginName, balance }` (4 dp); unknown player → `1000 会员不存在` | read |
| 4.2 | `/getBatchBalance` | up to 7 names; unknown or banned → balance 0 | read |
| 4.3 | `/betConfirm` | debit `betInfo`, row-locked. All fit → all. One bet short → `1002 余额不足`. Several bets short → the ones that fit, in order. Answer `{ balance, loginName, realBetAmount, realBetInfo }` with the original bet objects. Stake is not turnover. | `confirm:<transferNo>`, `bet:<betId>` |
| 4.4 | `/betCancel` | no `betPayoutMap` → refund every bet of the transferNo; with it → only those bets and amounts. Unknown transferNo → success with `rollbackAmount: 0` and a tombstone, so a late `betConfirm` is refused. A retry reports the amount already refunded. | `cancel:<transferNo>`, `cancel-bet:<betId>` |
| 4.5 | `/gamePayout` | positive → credit. Negative (CANCEL / REPAYOUT) → take what the balance allows; the rest goes to `live_bad_debts` and is returned as `badAmount`. Answer `{ realAmount, balance, loginName, badAmount }`. | `payout:<transferNo>` |
| 4.6 | `/activityPayout` | `DEDUCTION` (dealer/anchor tips, contest fees): all or nothing, `1002` if short, never turnover. `PAYOUT` (red envelope, rewards): credit. `ROLLBACK` shares the deduction's transferNo: refunds it once, or answers 0 and blocks a late deduction. | `act:<transferNo>`, `act-rb:<transferNo>` |
| 4.7 | `/playerbetting` | bet records → `live_bet_records`, then `validBetAmount` → wagering / VIP / rebate / referral once. No money moves. | `bet_id` |
| 4.8 | `/activityRebate` | records → `live_activity_rebates`. No money moves. | `detail_id` |

The bare `/wallet-callback/db-live` also works: the interface is recognised from its fields.

Codes: `200` ok, `1000` member not found, `1002` insufficient balance (both from the docs). The docs name no others, and any non-200 means "failed" to DB Live, so we use: `90000` bad parameters, `90001` signature, `90002` merchant code, `90003` account suspended, `90004` already cancelled/rolled back, `90005` currency mismatch, `90006` not configured, `90007` IP not allowed (`DB_LIVE_CALLBACK_IPS`), `99999` system error.

Admin JSON routes cover bad debts (list, resolve; logged in `admin_logs`) and activity rebates; see `routes/liveCasinoRoutes.js`.

## Admin

The admin health check checks config (including the `9JENAA` parent-code mistake), runs a signature self-test, pings the API and data API, checks sub-merchant status and maintenance, and returns the server egress IP to whitelist, the callback URL to register, unresolved transfers and sync cursors. Each failure code comes with a hint.

## Go-live checklist

1. Set `DB_LIVE_*` (see `.env.example`) on every Render service.
2. Send the `egressIp` from the health check to DB Live for whitelisting.
3. Health check returns `ok: true`.
4. Single wallet: register every URL from `callbackUrls` (health check) in the back office and set `DB_LIVE_CALLBACK_IPS` to DB Live's IPs.
5. Run the "Casino Game Sync" cron once (admin panel) so the lobby card appears. Add tables with `DB_LIVE_GAMES`.
6. Place one small real bet and compare it with the admin player report.

## Referral commission (0.8% deposit-loss rule only)

DB Live pays referrers only through the 0.8% deposit-loss rule (`services/referralRewards.js`). If B deposits and loses the whole deposit, A gets 0.8% of it (500 lost → 4). If B wins, or still has the money, A gets nothing. The rule applies for the referral's lifetime.

- **Transfer mode:** a main balance of 0 is not treated as a loss while money sits in the DB Live wallet or a transfer is still unresolved. `settleLossCycles` asks DB Live for the live balance first. If DB Live can't be reached, the commission waits for the next run.
- **No per-bet commission:** DB Live bets are excluded from the old per-bet referral commission (`provider !== 'live'` in `services/queueHandlers.js`).

## Checked against the official docs (docs.1roho.com, "真人API文档", 129 screenshots)

| Docs section | What the code does |
|---|---|
| §3.2 envelope | `{merchantCode, params, signature}`, AES/ECB/PKCS5Padding + Base64, MD5 of the raw JSON + key, uppercase |
| §3.3 / §3.5 | `code` "200" = success, plus `message`, `data` and `request`; 30 s timeout |
| §4.1, §4.2, §4.9 | `/v2` by default (`DB_LIVE_API_VERSION`): no `oddType`; `lang` is always 1; language goes in `playerLanguageV2`; the player IP is passed as `ip` |
| §4.2 fastGame | the money moved only if `data.deposit === "success"`; 91111 (wrong password) → reset the password and retry once |
| §4.4 / §4.5 | any non-200 is checked with §4.6 before money changes; `showBalance=1`; minimum deposit per currency (BDT 16); 97788 (bonus turnover not done) is shown to the player |
| §4.6 | first order query ≥ 30 s after the transfer; `transferStatus` 0 = success, 1 = failed, 2 = processing; 30007 = order does not exist |
| §4.7 | `enabled`: 0 = betting allowed, 1 = betting banned |
| §4.12 | `GET /api/merchant/ok`, no encryption; its message shows the egress IP (used by the health check) |
| §4.14 / §4.15 | kick from a table (optional `tableId`); table count |
| §1.1 struck through | `tryPlay`, `betLimit`, `betRecord`: kept but not used by our flows |
| §5.2 | `betHistoryRecord` with headers `merchantCode` + `pageIndex`; window ≤ 30 min, ending ≥ 40 s ago, 40 s overlap, ≥ 2.6 s between pages, dedupe by `id` |
| §5.3–5.13 | reports (`startDate`/`endDate`), activity bonuses, tips, competition account changes, anchors, abnormal bets, good-road tables, player online, anchor schedule: admin routes |
| §6.1 | `betStatus` 1 = settled, 2 = cancelled; `betFlag` 1/2 = void; `judgeResult` = cards; `addstr1`/`addstr2` stored with the result |
| §6.4 | gameTypeId → parser and lobby cards (all online types) |
| §6.9 | card protocol for every game, including insurance baccarat, Teen Patti bonus hand, Texas best hands, the new blackjack result map and the Pai Gow pattern enum |
| §8 maintenance table | deposits answered with 97779 are refunded at once; withdraw / balance / data keep working during maintenance |
| §11 multi-currency | DB Live converts to the merchant currency itself; keep `DB_LIVE_RATE` empty for a BDT sub-merchant |

**Single wallet:** checked against the "真人单一钱包API文档" tab (§4.1–§4.8, see the table above). The "哈希API文档" (hash games) tabs are a different product and are not integrated.
