#!/usr/bin/env bash
# সার্ভারের কোড শুধু Rust-এ (AGENTS.md)। অন্য ভাষার ফাইল ঢুকলে CI এখানেই থামে।
set -euo pipefail
cd "$(dirname "$0")/.."
bad=0
stray=$(git ls-files -co --exclude-standard | grep -E '\.(js|mjs|cjs|jsx|ts|tsx|ejs|py|php|rb|go|java|cs)$' | grep -vE '^(public|assets|scripts|tests|android-app|site-app)/|^playwright\.config\.js$|^server-rs/assets/socket\.io\.min\.js$' || true)
if [ -n "$stray" ]; then echo "❌ সার্ভারের কোড Rust-এ লিখুন (server-rs/, native/)। এই ফাইলগুলো এখানে চলবে না:"; echo "$stray"; bad=1; fi
if grep -nE '"(express|fastify|koa|@nestjs/core|@hapi/hapi|next|ejs|socket\.io)" *:' package.json; then echo "❌ package.json-এ Node সার্ভারের লাইব্রেরি; সাইটের সার্ভার Rust-এ"; bad=1; fi
if grep -nE '^(rquickjs|quick-js|deno_core|boa_engine|v8|mlua|pyo3)\b' server-rs/Cargo.toml native/Cargo.toml; then echo "❌ Rust-এর ভেতরে অন্য ভাষার ইঞ্জিন চলবে না"; bad=1; fi
[ $bad = 0 ] && echo "✅ সার্ভারের কোড শুধু Rust-এ"
exit $bad
