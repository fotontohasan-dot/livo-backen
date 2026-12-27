# syntax=docker/dockerfile:1
FROM node:22-alpine AS base
WORKDIR /app
RUN apk add --no-cache curl tar gzip

FROM base AS deps
COPY package*.json ./
# `|| npm install` ফলব্যাক সরানো হয়েছে: npm ci ব্যর্থ হলে (লকফাইল অসামঞ্জস্য)
# আগে নীরবে non-deterministic install চলত, ফলে প্রোডাকশন ইমেজে এমন ভার্সন
# ঢুকতে পারত যা কেউ রিভিউ করেনি এবং বিল্ড লগে ব্যর্থতা দেখাই যেত না।
# লকফাইল অবৈধ হলে বিল্ড এখন জোরে ব্যর্থ হবে।
RUN npm ci --omit=dev

FROM base AS development
ENV NODE_ENV=development
COPY package*.json ./
RUN npm install
COPY . .
EXPOSE 3000
CMD ["npx", "nodemon", "server.js"]

# Render/Docker লক্ষ্য (target) ছাড়া বিল্ড করলে শেষ স্টেজ ব্যবহার করে — তাই production শেষে রাখা হয়েছে।
FROM base AS production
ENV NODE_ENV=production
RUN addgroup -S nodejs && adduser -S nodejs -G nodejs
COPY --from=deps /app/node_modules ./node_modules
COPY . .
# ব্রাউজারে যাওয়া JS-এর মিনিফাই + অবফাসকেট করা কপি (build/public) — app.js প্রোডাকশনে এগুলোই সার্ভ করে
RUN node scripts/buildClientJs.js
# /app/backups ইমেজেই তৈরি করে nodejs-এর মালিকানায় দেওয়া হচ্ছে। docker-compose.yml এখানে
# backups_data নামের ভলিউম মাউন্ট করে — মাউন্ট-পাথ ইমেজে না থাকলে Docker সেটা root:root
# হিসেবে বানায়, আর কন্টেইনার USER nodejs হিসেবে চলে বলে services/backupManager.js-এর
# সব রাইট EACCES-এ ব্যর্থ হতো (ব্যাকআপ ফিচার কন্টেইনারে সম্পূর্ণ অকেজো থাকত)।
RUN mkdir -p /app/public/uploads /app/backups && chown -R nodejs:nodejs /app
USER nodejs
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
  CMD curl -fs http://localhost:${PORT:-3000}/health || exit 1
CMD ["node", "server.js"]

# ==================== ঐচ্ছিক: সামনে Rust সার্ভার (server-rs/README.md) ====================
# docker build --target production-rust .
FROM rust:1-alpine AS rust-build
RUN apk add --no-cache musl-dev
WORKDIR /src/server-rs
COPY native/ /src/native/
COPY config/responseSchemas.json /src/config/responseSchemas.json
COPY scripts/sql/app_role.sql /src/scripts/sql/app_role.sql
COPY server-rs/ ./
RUN cargo build --release --locked && cp target/release/livo_server /livo_server

FROM production AS production-rust
COPY --from=rust-build /livo_server /usr/local/bin/livo_server
CMD ["livo_server"]

# target ছাড়া বিল্ড করলে আগের মতো Node চলে। Rust সার্ভারও ভেতরে থাকে, তাই Render-এ শুধু
# dockerCommand: livo_server দিলেই সেটা সামনে আসে (Render target বাছতে দেয় না)।
FROM production-rust
CMD ["node", "server.js"]
