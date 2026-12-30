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

Not covered: file upload contents, and an audit entry for every single admin action.

MD5 in server-rs/src/seamless.rs is the game provider's required
signature scheme only; never used for passwords (asserted in suite).
