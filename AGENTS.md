# READ THIS FIRST: this site is written in Rust

These rules are for every AI agent and developer, for every task, even when the task does not mention a language.

**The whole server is Rust. Write all server work in Rust. Do not use Node.js, Express, TypeScript, Python, PHP or any other language for it.**
The old Node.js server was deleted on purpose. Do not bring it back, do not embed a JavaScript engine, and do not add a second server next to this one. If you know this project as a Node.js site, that is out of date.

## Where to work

| Task | Where | Language |
|---|---|---|
| Pages (HTML), API, login, money, bets, games, admin panel, agents, sockets, Telegram, scheduled jobs, backup | `server-rs/src/` | Rust |
| Money rules, password rules, SMS parsing, text filters | `native/src/`, numbers in `native/data/money.json` | Rust |
| Database tables | end of `server-rs/sql/schema.sql` (must be safe to run repeatedly) | SQL |
| A new address (route) | Rust code, plus its guard in `server-rs/assets/routes.json` | Rust, JSON |
| Texts | `locales/bn.json` and `locales/en.json`, the same key in both | JSON |
| What runs inside the visitor's browser | `public/js/`, `public/css/`, `assets/` | JavaScript, CSS |
| Android apps | `android-app/`, `site-app/` | Kotlin |

JavaScript is allowed in only three places: browser code (`public/`, `assets/`), build tools (`scripts/`) and tests (`tests/`). None of it runs on the live server. `package.json` exists only for those. CI runs `scripts/onlyRust.sh` and fails if server code appears in another language.

More detail: `server-rs/README.md` (which file does what), `docs/TESTING.md`, `README.md`.

## Commands

```bash
npm ci && npm run build                        # browser CSS and JS
(cd native && cargo test --locked)
(cd server-rs && cargo test --locked && cargo build --release --locked)
bash scripts/onlyRust.sh && npm run scan:secrets
DATABASE_URL=<empty test database> tests/parity/run.sh plain   # compares with the old server; other groups are in docs/TESTING.md
```

The old Node.js code is fetched from git history by `tests/parity/run.sh` for comparison only. Never copy it into this repository.

## Rules from the owner

- Never push to `main`. Work on a new branch and open a pull request. Only the owner merges and deploys.
- Do not change money amounts, money rules or the forgotten-password rules unless the owner asks for exactly that.
- KYC and VPN blocking were removed on purpose. Do not add them back.
- Never put passwords, tokens, keys or database addresses in code, commits, logs or chat. Never ask the owner to send them in chat.
- Put user-supplied text into a page only through `esc()`. Do not switch off a security check to make something work.
- Find the root cause of a failing test. Do not delete, skip or loosen tests.
- Say what you tested and what you did not. Do not call something done without testing it.
- Answer the owner in Bangla, briefly, one step at a time.
