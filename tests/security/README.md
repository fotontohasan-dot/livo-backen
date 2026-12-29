# Mandatory security tests

Run: `npm run test:security` (manifest + static assertions).
Behavioural proof: parity suite (`tests/parity/run.sh`), e2e, Rust unit tests in CI.

Categories: Auth, Authz, XSS, CSRF, Injection, RateLimit, Payment,
Wallet, Betting, DuplicateCallback, AuditLog — mapped in security-suite.js.

Known gaps (next steps, do not merge past these silently):
1. XSS: explicit escaped-output + stored-XSS field assertions missing.
2. Injection: endpoint-level SQLi payloads missing (shield unit tests only).
3. Authz: systematic per-resource IDOR matrix missing.
4. AuditLog: completeness matrix (every money/denied action) missing.
5. Auth: session-fixation assertion missing (cookie flags now asserted).

MD5 in server-rs/src/seamless.rs is the game provider's required
signature scheme only; never used for passwords (asserted in suite).
