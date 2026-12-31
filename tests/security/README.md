# Mandatory security tests

Run: `npm run test:security` (manifest + static assertions).
Behavioural proof: parity suite (`tests/parity/run.sh`), e2e, Rust unit tests in CI.

Categories: Auth, Authz, XSS, CSRF, Injection, RateLimit, Payment,
Wallet, Betting, DuplicateCallback, AuditLog — mapped in security-suite.js.

Attack tests against the running server (`npm run test:e2e`):
- `tests/e2e/zyAttacks.spec.js`: IDOR (user, agent), admin access per role, CSRF on every POST
  route, SQL injection on every route, session fixation and revocation, password and 2FA guessing,
  concurrent money requests, audit entry for approve/reject.
- `tests/e2e/zzStoredXss.spec.js`: stored and reflected XSS on user, admin and agent pages.
- `tests/e2e/adminHost.spec.js`: separate admin domain, and no secrets in the server log.

- `tests/e2e/zxIntruder.spec.js`: raising your own balance or role through any form, forged
  provider/payment/SMS calls, server files and path tricks, open redirects, staff privilege
  escalation, sockets, hostile files, and a log entry for each successful admin action.

Every admin POST is logged in `server-rs/src/desk.rs` or listed in its test
`every_admin_action_is_written_down`; a new unlisted route fails that test.

Not covered: attacks on Render, Cloudflare or the provider accounts themselves.

MD5 in server-rs/src/seamless.rs is the game provider's required
signature scheme only; never used for passwords (asserted in suite).
