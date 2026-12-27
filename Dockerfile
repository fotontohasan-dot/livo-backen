# syntax=docker/dockerfile:1
# সাইটের পুরো সার্ভার Rust-এ। Node লাগে শুধু বিল্ডের সময়, ব্রাউজারের CSS ও JS ছোট করতে; চলার ইমেজে Node নেই।

FROM node:22-alpine AS browser
WORKDIR /app
COPY package*.json ./
RUN npm ci --omit=dev
COPY scripts/ scripts/
COPY assets/ assets/
COPY views/ views/
COPY public/ public/
# ব্রাউজারে JS-এর মূল সোর্স কখনো যায় না, তাই ইমেজেও রাখা হয় না
RUN npm run build && mkdir -p build/geoip && cp node_modules/geoip-lite/data/geoip-city*.dat build/geoip/ && find public -name '*.js' -delete

FROM rust:1-alpine AS server
RUN apk add --no-cache musl-dev
WORKDIR /src/server-rs
COPY package.json /src/package.json
COPY native/ /src/native/
COPY config/responseSchemas.json /src/config/responseSchemas.json
COPY scripts/sql/app_role.sql /src/scripts/sql/app_role.sql
COPY server-rs/ ./
RUN cargo build --release --locked && cp target/release/livo_server /livo_server

FROM alpine:3.22
RUN addgroup -S livo && adduser -S livo -G livo
WORKDIR /app
ENV NODE_ENV=production
COPY --from=server /livo_server /usr/local/bin/livo_server
COPY views/ views/
COPY locales/ locales/
COPY .env.example ./
COPY --from=browser /app/public public/
COPY --from=browser /app/build build/
# ব্যাকআপ, দলের লোগো আর অ্যাডমিনের বদলানো ভাষা এখানে লেখা হয়; বাকি সব শুধু পড়ার
RUN mkdir -p backups public/uploads public/images/teams && chown -R livo:livo backups locales public/uploads public/images/teams
USER livo
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
  CMD wget -q -O /dev/null http://127.0.0.1:${PORT:-3000}/health || exit 1
CMD ["livo_server"]
