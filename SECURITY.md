# Cartznz — Security Model

This document summarizes how Cartznz is secured, what Phase 7
hardening added, and the checklist to complete before going live.
Deployment steps live in `docs/DEPLOYMENT.md`.

## Authentication & sessions

- **Passwords:** Argon2id hashing (configurable cost via
  `ARGON2_MEMORY_COST` / `ARGON2_ITERATIONS` / `ARGON2_PARALLELISM`).
  Plaintext passwords are never stored or logged.
- **Tokens:** short-lived JWT access token (default 15 min) +
  rotating refresh token (default 7 days), delivered ONLY as
  **HttpOnly cookies** — JavaScript cannot read them. Refresh tokens
  are stored server-side as **SHA-256 hashes**; every refresh rotates
  the token, and reusing an old refresh token revokes the whole
  token family (theft detection).
- **Cookies:** `HttpOnly` always; `SameSite=Lax` by default
  (`COOKIE_SAME_SITE`); `Secure` is **forced on in production**
  (`APP_ENV=production`), regardless of `COOKIE_SECURE`.
- **Login rate limiting:** per IP+email limiter (10 failures / 15 min
  → 429). Registration always creates a *customer* — client-sent
  roles are ignored; admins exist only via `seed_admin`.
- **Password reset:** single-use, hashed tokens, 1-hour expiry;
  a successful reset revokes all sessions.
- **Admin:** every `/api/v1/admin/*` route requires the admin role
  server-side (the Next.js route protection is UX only). Blocking a
  customer revokes their refresh tokens immediately.

## API hardening (Phase 7)

- **Security headers** on every response: `X-Content-Type-Options:
  nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy:
  strict-origin-when-cross-origin`, a minimal `Permissions-Policy`,
  and `Content-Security-Policy: default-src 'none';
  frame-ancestors 'none'` (this is a JSON API — it should never
  render HTML). `Strict-Transport-Security: max-age=31536000;
  includeSubDomains` is sent when HSTS is enabled — default **on**
  in production (`ENABLE_HSTS`), off in development.
- **CORS:** a strict allowlist of exactly one origin (`FRONTEND_URL`)
  with credentials. Wildcard origins are never combined with
  credentials. Allowed request headers are explicit (`Content-Type`,
  `Idempotency-Key`).
- **Body size limit:** 2 MB global cap (`MAX_BODY_BYTES` in
  `backend/src/app.rs`); larger requests get 413 before parsing.
- **Fail-fast production config:** with `APP_ENV=production` the API
  refuses to boot if JWT secrets are placeholders, < 32 chars, or
  identical; if `MONGODB_URI` is not set explicitly; if Stripe keys
  are missing or the secret key is a **test** key; if `FRONTEND_URL`
  is not HTTPS; or if cookies would be insecure. Validation is a
  pure, unit-tested function (`validate_config` in
  `backend/src/config/mod.rs`).
- **Errors:** one central error envelope; database/internal details
  are logged, never returned to clients.
- **Injection:** all MongoDB access goes through the driver's typed
  BSON builders — no string-concatenated queries. Request bodies are
  deserialized into typed DTOs and validated (`validator` crate).
- **Global rate limiting:** intentionally NOT added in Phase 7. The
  crates that provide it (`tower-governor` etc.) were out of scope
  ("no new runtime dependencies"); login — the credential-stuffing
  surface — has its own limiter. Put a coarse rate limit at the
  reverse proxy (Caddy/Nginx/Cloudflare) before launch, and revisit
  an in-app limiter if the threat model grows.

## Payments

- Stripe is the only payment provider; amounts are integer USD
  cents computed server-side from database prices — client-sent
  totals are never trusted.
- The webhook endpoint `POST /api/v1/payments/webhook/stripe`
  verifies the `Stripe-Signature` HMAC over the **raw** body with a
  300-second tolerance, and deduplicates processed event IDs.
  Order state changes happen only from verified webhook events.
- Refunds go through the admin refund flow (Stripe API), with
  full/partial amounts validated server-side.

## Audit & data

- Admin actions (order status changes, refunds, notes, customer
  block/unblock, coupon changes, review moderation/replies,
  inventory adjustments, analytics exports) are written to the
  append-only `audit_logs` collection. Secrets are never written to
  audit logs.
- Secrets live only in environment variables / `.env.prod`
  (git-ignored). `.env.example` files contain placeholders only.

## Pre-launch checklist

- [ ] `APP_ENV=production` with real, unique 32+ char JWT secrets
      (the API will refuse to boot otherwise).
- [ ] Stripe **live** keys + live webhook endpoint registered and
      its `whsec_` secret set (see `docs/DEPLOYMENT.md` §5).
- [ ] TLS on both the storefront and API domains (HSTS is on by
      default in production).
- [ ] Reverse-proxy rate limiting enabled (login + global coarse).
- [ ] MongoDB reachable only from the backend (compose network /
      Atlas IP allowlist); root credentials strong and stored in
      `.env.prod` only.
- [ ] First admin created via `seed_admin`; `ADMIN_PASSWORD` then
      removed/rotated in `.env.prod`.
- [ ] Cloudinary credentials set (or accept 501 on image uploads).
- [ ] Database backups scheduled and a restore tested
      (see `docs/DEPLOYMENT.md` §9).
- [ ] `npm audit` / `cargo audit` reviewed; GitHub CI green.
- [ ] Smoke test passed end-to-end with a Stripe **test-mode**
      dry run on a staging deploy before switching keys to live.
