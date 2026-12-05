# Cartznz Backend — Phase 1 Security Audit

- **Scope:** `backend/` (Rust + Axum + MongoDB, custom JWT) at commit `09d6e4e` (branch `main`), plus backend-relevant CORS/security-header configuration. Frontend code was out of scope except where it forms the backend's trust boundary (BFF pattern).
- **Method:** manual code review of config, auth, middleware/app assembly, every business module, repositories, and infrastructure (payments, storage); `Cargo.lock` version review. `cargo audit` could not be run (see §4).
- **Date:** 2026-12-06
- **Result:** 0 Critical · 2 High · 6 Medium · 7 Low

---

## 1. Executive summary

The Cartznz backend is substantially better hardened than a typical MVP. Phase 7 hardening is real and verifiable in code: fail-fast production config validation, Argon2id password hashing, refresh-token rotation with reuse detection and family revocation, hashed single-use password-reset tokens, server-side price recalculation, optimistic-concurrency stock reservations, atomic coupon redemption, a correctly implemented Stripe webhook signature check with event-level idempotency, strict single-origin CORS, security headers on every response, and admin authorization enforced by a backend extractor on every admin route. No Critical findings were identified: there is no authentication bypass, no privilege-escalation path, no NoSQL-injection surface of consequence, and no place where the client can dictate price, role, or payment status.

The weaknesses that remain are concentrated in **abuse resistance and defense-in-depth**, not in core correctness:

1. The one brute-force control that exists (login throttling) is keyed on a client-spoofable `X-Forwarded-For` header and lives in per-process memory — on the actual production topology (Vercel-hosted, potentially many short-lived instances) it provides far less protection than its "10 failures / 15 min" label suggests (H-1, H-2).
2. Cookie-authenticated mutations rely solely on the `SameSite` cookie attribute for CSRF protection — there is no token and no Origin check, and `SameSite=None` is an accepted configuration (M-1).
3. The Stripe webhook marks orders paid without cross-checking the event's amount/currency against the order total (M-2).
4. Operational hardening is thin: no request timeouts or concurrency limits, no structured/security-event logging for failed logins, and no dependency-vulnerability scanning anywhere in the workflow (M-4, M-6, L-7).

Nothing found requires an API-contract change to fix. §5 orders the remediation into shippable batches.

---

## 2. Existing controls inventory (verified in code)

### Configuration & secrets — `backend/src/config/mod.rs`
- All secrets load from environment variables; nothing secret is hardcoded for production.
- `validate_config` **fails fast in production**: rejects placeholder/dev JWT secrets, secrets shorter than 32 chars, identical access/refresh secrets, non-explicit `MONGODB_URI`, missing or `sk_test_` Stripe keys, missing webhook secret, non-HTTPS `FRONTEND_URL`, and insecure cookies. `COOKIE_SAME_SITE=none` without `Secure` is rejected in every environment.
- `COOKIE_SECURE` is forced on in production regardless of the env var.
- Unit-tested (valid production config + one test per broken rule).

### Authentication — `backend/src/modules/auth/`
- **Passwords:** Argon2id (`password.rs`), params from env, defaults m=19456 KiB, t=2, p=1 (OWASP-recommended profile), per-password random salt. Passwords are never logged; `UserResponse` never contains the hash (`users/dto.rs`).
- **JWT** (`jwt.rs`): HS256 with **separate secrets** for access and refresh tokens; claims carry `iss` (`cartznz-api`), `aud` (`cartznz-frontend`), `iat`, `exp`, `jti`, and a `token_type` claim that is checked on decode — an access token cannot be replayed as a refresh token and vice versa. Validation sets issuer + audience and `leeway = 0`. Access TTL defaults to 15 min.
- **Refresh tokens:** stored only as SHA-256 hashes (`tokens.rs`); every refresh **rotates**; presenting an already-rotated or revoked token is treated as theft and **revokes the entire token family** (`service.rs::refresh`, with a `tracing::warn`). Unique index on `tokenHash`, TTL index on expiry (`database/mod.rs`).
- **Password reset:** opaque 256-bit random token, stored SHA-256-hashed, 1-hour default expiry, previous tokens invalidated on a new request, single-use, and a successful reset **revokes all sessions** for the account. `forgot-password` always returns the same generic message (no enumeration). The dev mailer **never logs reset links in production** (`mailer.rs`).
- **Change password:** verifies the current password, revokes all *other* sessions, keeps only the caller's.
- **Login errors** are generic `401 Unauthorized` for both unknown email and wrong password; blocked accounts get a distinct `403` only *after* the password verifies, so blocking status is not enumerable by unauthenticated callers.
- **Registration cannot set a role:** `RegisterRequest` has no `role` field at all (serde ignores one if sent); `User::new_customer` forces `role = "customer"` (`auth/dto.rs`, `users/model.rs`).
- **Google sign-in** (`google.rs`) is implemented properly: authorization-code exchange server-side, ID token verified as RS256 against Google's live JWKS selected by `kid`, with issuer allowlist, audience = own client ID, expiry, and `email_verified == true` all enforced. Failures return generic errors; Google's details are only logged.
- **Login throttling** exists (mechanics in H-1/H-2): failures recorded per (IP, email), 429 after 10 failures in 15 min, success clears the counter; the Google endpoint is throttled on a shared (IP, "google") key.

### Authorization & ownership
- Every protected handler takes the `AuthUser` extractor; every admin handler takes `AdminUser`, which re-checks `role == "admin"` server-side (`auth/extractor.rs`). Verified across products, categories, orders, users, reviews, coupons, inventory, analytics, settings, and audit-adjacent routes — no admin route was found without the guard.
- Admin self-protection: an admin cannot block themselves, and admin accounts cannot be blocked at all (`users/admin.rs`); blocking a customer revokes all their refresh tokens.
- Ownership (IDOR) checks are systematic: addresses are loaded via `get_owned(user_id, id)` (`addresses/service.rs`), orders list/detail/cancel are scoped by `user_id`, reviews can only be edited/deleted by their author (`reviews/service.rs::load_own`), cart/wishlist are keyed by the authenticated user.
- Reviews require a **delivered purchase** of the product (`find_delivered_with_product`), one review per (product, user) enforced by a unique index.

### Injection & input handling
- All MongoDB filters are built with `doc!{}` from typed, validated DTO fields. No handler deserializes user input into a query or update document; updates use explicit `$set`/`$inc` on named fields.
- The only `$regex` uses (product search, admin customer/order search) pass user input through a `regex_escape` helper first (`products/validate.rs`, `orders/admin.rs`, `users/admin.rs`), so operator/ReDoS injection via search is mitigated.
- Product sort is an allowlist enum (`products/query.rs`); pagination is clamped to `limit ≤ 100` globally (`common/pagination.rs`); ObjectIds from clients are parsed with error mapping, not unwraps.
- Global request-body cap of 2 MiB (`app.rs::MAX_BODY_BYTES`, returns 413 — covered by a test).
- Product validation rejects negative prices/stock, `compareAtPrice ≤ price`, and non-HTTPS or wrong-extension image URLs (`products/validate.rs`). Settings updates are range-validated (shipping/tax bounds, USD-only currency) (`settings/dto.rs`).

### Orders, payments, money integrity
- **Prices are always recomputed server-side** from the database at preview and at order creation (`orders/service.rs::price_cart` → `cart/service.rs::validate_for_checkout` → `orders/pricing.rs`); no client-submitted totals are read anywhere.
- **Checkout idempotency:** `Idempotency-Key` header is required, and a unique compound index on `(userId, idempotencyKey)` backs it (`database/mod.rs`).
- **Stock** uses optimistic-concurrency conditional updates (guard on expected `quantity`/`reserved`, reload-and-retry, max 5 attempts) in `orders/reservation.rs` — stock is never read-then-unconditionally-written, and conversion/release paths cannot drive stock negative. Coupon usage is claimed with an atomic conditional `$inc` guarded by the usage limit (`coupons/repository.rs::try_increment_used`).
- Order creation compensates on failure (releases reservations, restores coupon, deletes/cancels half-written orders) and refuses to start at all when Stripe is unconfigured.
- **Stripe webhook** (`infrastructure/payment.rs`, `payments/service.rs`): HMAC-SHA256 signature verified over the **raw body** with a hand-rolled constant-time comparison, 300-second timestamp tolerance (replay bound), multiple `v1` values accepted for secret rotation. Event IDs are claimed via a unique-index insert before handling — duplicate deliveries return 200 with no re-applied effects. Handlers are additionally state-idempotent.
- **Refunds** are admin-only, computed against the paid payment with pure, unit-tested math, and `refunded` is only reachable as an outcome of the refund flow — never as a directly settable status (`orders/admin.rs`, `orders/status_machine.rs`).
- No card data ever touches the server (Stripe Payment Element + API over HTTPS); no PAN/CVV fields exist in any model.

### Browser-facing protections — `backend/src/app.rs`
- Security headers on **every** response, including errors: `Content-Security-Policy: default-src 'none'; frame-ancestors 'none'`, `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: strict-origin-when-cross-origin`, a restrictive `Permissions-Policy`, and HSTS (`max-age=31536000; includeSubDomains`) when enabled (default on in production).
- CORS is a **single explicit origin** (`FRONTEND_URL`) with credentials; the wildcard-with-credentials combination is structurally impossible in this setup; allowed headers are an explicit two-item set. Covered by a test asserting a foreign origin is never reflected.
- Error responses use a stable envelope; `Database`/`Internal` errors are sanitized to "Something went wrong" for clients while details go to logs (`common/errors.rs`).

### File uploads
- **The backend accepts no file uploads.** It only issues short-lived Cloudinary upload signatures (admin-only endpoint); bytes go browser → Cloudinary directly, and products store URLs only (`infrastructure/storage.rs`). There is no multipart parsing, no local file storage, and no user-controlled filename/path handling anywhere in the backend.

### Audit logging
- Admin operations are recorded in an `audit_logs` collection (order status changes and refunds, customer block/unblock, settings updates, coupon and inventory actions) via the audit service. Refresh-token reuse and webhook signature failures emit `tracing::warn`.

### Code hygiene
- **Zero `unsafe` blocks** in `backend/src`. Panic-capable calls in request paths are limited to provably-safe inputs (cookie header construction, HMAC key init) and a mutex-poison `expect` in the rate limiter.
- Dockerfile runs the runtime as a non-root user (`USER cartznz`, uid 10001) on a slim base.

---

## 3. Findings

### Critical

None.

### High

#### H-1 — Login throttling is keyed on a spoofable `X-Forwarded-For` header
- **Where:** `backend/src/modules/auth/routes.rs::client_ip` (used by `login` and `google_login`); limiter in `backend/src/modules/auth/rate_limit.rs`.
- **Evidence:** `client_ip` takes the *first* value of the `x-forwarded-for` (or `x-real-ip`) header from the incoming request, with no trusted-proxy configuration and no use of the actual TCP peer address (`axum::serve` is called without `ConnectInfo` in `main.rs`). Any client that can reach the backend directly can set this header freely.
- **Impact:** An attacker rotating `X-Forwarded-For` values gets a fresh 10-attempt budget per forged IP — the (IP, email) throttle provides effectively **unlimited online password guessing** against any account whenever the backend is directly reachable (it is: `cartznz-backend.vercel.app` is a public origin; the BFF is a frontend convenience, not a network boundary). The same forged value is also stored as `ip_address` on refresh-token records, corrupting the only IP evidence the system keeps.
- **Fix:** Derive the client IP from the connection peer by default; only honor forwarding headers when the peer is a configured trusted proxy (the Vercel/BFF hop), and then take the appropriate hop from the chain. Make the trusted-proxy list an env setting.

#### H-2 — Rate limiting is login-only, in-memory, and absent everywhere else
- **Where:** `backend/src/modules/auth/rate_limit.rs`, `backend/src/state.rs`; no limiter middleware exists in `backend/src/app.rs`.
- **Evidence:** The limiter is a `HashMap` in process memory (its own doc comment says so). It resets on every restart and is not shared between instances — production runs on Vercel's Rust runtime, where concurrent/cold instances each start with an empty budget, multiplying the effective limit. Separately, **no throttling exists at all** on `POST /auth/register`, `POST /auth/forgot-password`, `POST /auth/reset-password`, review creation, coupon application, or order creation, and the `429` response carries **no `Retry-After` header** (`common/errors.rs::IntoResponse`).
- **Impact:** Account-creation spam and database write amplification via register; password-reset token generation floods (a real cost and a harassment vector the moment a real mailer replaces the dev-log mailer); review/coupon/checkout abuse; public product search is unthrottled scraping/DoS surface. The Phase-1 spec targets (login 5/min, register 3/min, reset 3/15 min, general 100/min/IP) are unmet.
- **Fix:** Add a shared limiter (Redis if available; otherwise a Mongo-backed fixed/sliding window — the codebase already accepts Mongo as the coordination store for counters) behind a middleware with per-route policies, an explicit fail-open/fail-closed choice per route sensitivity, and `Retry-After` on 429s. Keep the existing (IP, email) login logic as the account-dimension of the login policy.

### Medium

#### M-1 — CSRF protection rests entirely on the `SameSite` cookie attribute
- **Where:** `backend/src/modules/auth/cookies.rs`, `backend/src/config/mod.rs`; no CSRF token or Origin/Referer check exists anywhere in the backend.
- **Evidence:** All state-changing endpoints authenticate by cookie only. The default `SameSite=Lax` blocks cross-site POST cookie sending in modern browsers, which is the *only* barrier. `COOKIE_SAME_SITE=none` is an accepted, documented configuration (config only requires `Secure` alongside it), which removes that barrier completely; nothing else (no token, no `Origin` validation against `FRONTEND_URL`) would stop a cross-site form/fetch from riding a victim's session.
- **Impact:** With the current Lax default, practical CSRF risk is low; with `SameSite=None` (a plausible future change for cross-site embedding) it becomes a straightforward account-action forgery (password change is partially protected by requiring the current password; cart, orders, addresses, reviews, and logout are not).
- **Fix:** Add an `Origin`/`Referer` allowlist check for cookie-authenticated mutations (cheap, contract-preserving, and effective because the only legitimate browser origin is `FRONTEND_URL`), and/or a double-submit CSRF token issued by the BFF. At minimum, document `SameSite=None` as requiring the Origin check.

#### M-2 — Webhook marks orders paid without verifying amount or currency
- **Where:** `backend/src/modules/payments/service.rs::on_payment_succeeded`.
- **Evidence:** The handler locates the payment by the event's PaymentIntent ID and marks it (and the order) paid, converting reservations to sales. It never compares the event object's `amount_received`/`currency` to `payment.amount`/`"USD"`. Likewise, `create_payment_intent` (`infrastructure/payment.rs`) is called without a Stripe idempotency key.
- **Impact:** The intent amount is set server-side at creation, so exploitation requires an intent whose paid amount diverges from the order total (partial capture, amount edited via a leaked key, future code paths that reuse intents) — but the webhook is precisely the control meant to independently confirm "the right amount was paid," and today it confirms only "an intent we know succeeded." Defense-in-depth for money movement should not skip the cheapest check.
- **Fix:** In `on_payment_succeeded`, require `event.data.object.amount_received == payment.amount && currency == "usd"` before applying effects; log and ack (200, unhandled) on mismatch. Send an `Idempotency-Key` (order ID) on PaymentIntent creation.

#### M-3 — Access tokens keep a stale role/active snapshot for their full 15-minute life
- **Where:** `backend/src/modules/auth/extractor.rs`.
- **Evidence:** `AuthUser`/`AdminUser` authorize purely from JWT claims; the database is not consulted. `is_active` is re-checked on the *refresh* path (`service.rs::refresh`) and blocking revokes refresh tokens — but an already-issued access token for a just-blocked customer, or for a just-demoted admin, remains fully valid until it expires (≤15 min by default, longer if `ACCESS_TOKEN_EXPIRY` is raised).
- **Impact:** A bounded but real window in which a blocked account (e.g., blocked *because* it is compromised or abusive) can keep placing orders, and a demoted admin keeps admin rights. The bound is the access TTL, so severity scales with configuration.
- **Fix:** Acceptable options, cheapest first: keep TTL at 15 min and document the window; or have `AdminUser` (admin surface only — small request volume) re-check `role`/`is_active` from the users collection; or maintain a per-user `tokens_valid_after` timestamp bumped on block/role change and compare against `iat`.

#### M-4 — No request timeouts, concurrency limits, or panic isolation at the app layer
- **Where:** `backend/src/main.rs`, `backend/src/app.rs`.
- **Evidence:** `axum::serve` runs the router with no `TimeoutLayer`, no `ConcurrencyLimitLayer`, no `CatchPanicLayer`, and no graceful-shutdown signal handling. The 2 MiB body cap is the only resource bound; a client can hold arbitrarily slow requests open, and expensive public queries (regex product search) have no per-route cost limit beyond pagination.
- **Impact:** Slow-request/resource-exhaustion attacks are only mitigated by whatever the hosting platform (Vercel) enforces; on any self-hosted deployment (the Dockerfile path) the backend is exposed. A panic in a handler task drops the connection with no response envelope.
- **Fix:** Add `TimeoutLayer` (e.g., 30 s), a global concurrency limit sized to the Mongo pool, `CatchPanicLayer` returning the standard 500 envelope, and graceful shutdown on SIGTERM. State plainly in deployment docs that volumetric DDoS protection belongs to the platform/CDN, not the app.

#### M-5 — Password-reset single-use is check-then-act, not atomic
- **Where:** `backend/src/modules/auth/service.rs::reset_password`.
- **Evidence:** The flow reads the token record, checks `used_at.is_none()`, updates the password, and *then* marks the token used. Two concurrent requests bearing the same token can both pass the check before either marks it used; the second writer's password wins.
- **Impact:** Narrow (the attacker must already possess a valid reset token, and both requests must race within milliseconds), but single-use is a stated security property of the token and should hold under concurrency — the same class of bug the codebase carefully avoided for stock and coupons.
- **Fix:** Claim the token atomically first (`find_one_and_update` on `{tokenHash, usedAt: null, expiresAt: {$gt: now}}` setting `usedAt`), and only then update the password; on password-update failure, the token stays consumed (fail-safe direction).

#### M-6 — Security-event logging is incomplete and unstructured
- **Where:** `backend/src/main.rs` (tracing setup), `backend/src/modules/auth/service.rs` (login path).
- **Evidence:** Logs are plain-text `fmt` output — not JSON, with no request/correlation IDs. Failed login attempts produce **no log line at all** (only the in-memory counter changes); successful logins are likewise unlogged. What *is* logged: refresh-reuse warnings, webhook signature rejections, Google exchange failures, DB/internal errors, and admin actions in `audit_logs`. There are no alerting integration points.
- **Impact:** An ongoing credential-stuffing run (see H-1) would be invisible in production logs; incident response has no per-request trail to reconstruct events. The spec's required events (failed logins, rate-limit violations, authorization failures) are mostly unrecorded.
- **Fix:** Emit structured (JSON) tracing with a per-request ID propagated into handler spans; log auth successes/failures, 429s, and 403s at `info`/`warn` with user ID/IP (never credentials or tokens — current code already respects this).

### Low

#### L-1 — Account enumeration via registration and login timing
- **Where:** `auth/service.rs::register` returns `409 "an account with this email already exists"`; `auth/service.rs::login` returns immediately for an unknown email but runs an Argon2id verification (~tens of ms) for a known one.
- **Impact:** Anyone can confirm whether an email has an account, via the explicit 409 or a reliable timing difference. Common and low-impact for a public store (registration must handle duplicates somehow), but it feeds credential stuffing target lists.
- **Fix (optional):** Run a dummy Argon2 verification against a fixed hash when the user is not found, equalizing timing. Keep the 409 (usability) or move registration to a "check your email" flow if enumeration ever matters.

#### L-2 — Password policy is length-only
- **Where:** `auth/dto.rs` — 8–128 chars on register/reset/change; the frontend adds a live checklist but the backend is the boundary.
- **Impact:** `password123` is acceptable to the backend. No breached-password screening (e.g., k-anonymity lookup) or composition rules exist. Argon2id parameters themselves are fine (OWASP profile).
- **Fix:** Add a small embedded common-password blocklist (top ~10k) at the DTO/service layer; keep the 8-char minimum (or raise to 10–12 with the blocklist).

#### L-3 — JWT has no key-rotation story and does not issue/validate `nbf`
- **Where:** `auth/jwt.rs`.
- **Evidence:** `Header::default()` sets no `kid`; exactly one secret per token type is configured, so rotating a secret instantly invalidates every session and cannot be staged. Claims carry no `nbf` and validation does not require `iat`. Algorithm confusion is *not* presently possible — `jsonwebtoken` 9.3.1 pins the algorithm in `Validation` (HS256) and the two token types use different secrets — so this is a hardening/operability gap, not a vulnerability.
- **Fix:** When rotation is first needed, add `kid` support with a two-secret (current + next) validation window. No action needed now beyond documenting the limitation.

#### L-4 — No upper bound on cart line quantity
- **Where:** `modules/cart/dto.rs`, `modules/cart/service.rs` (quantity checked `>= 1`, and against available stock only when inventory is tracked).
- **Evidence:** For untracked-inventory products, an authenticated user can set an arbitrary `i64` quantity; pricing then computes `unit_price * quantity` sums in `i64` (`orders/service.rs::price_cart`). In a release build an overflow wraps rather than panics, which would corrupt totals presented at preview/checkout (Stripe would still be charged the wrapped total the server computed — the server remains the price authority, so this is integrity/robustness, not theft).
- **Fix:** Cap line quantity (e.g., ≤ 1,000) in cart add/update validation, and use `checked_mul`/`checked_add` in pricing sums.

#### L-5 — Concurrent duplicate order submission surfaces a 500 instead of the original order
- **Where:** `orders/service.rs::create_order`, `database/mod.rs` (unique `(userId, idempotencyKey)` index).
- **Evidence:** The check-then-insert sequence means two simultaneous requests with the same key can both miss the lookup; the loser's insert hits the unique index and surfaces as `DATABASE_ERROR` (500, sanitized). No duplicate order is created — the index does its job — but the client sees a failure for what was a successful, retry-safe operation.
- **Fix:** On a duplicate-key error from the order insert, re-run `find_by_idempotency` and return the existing order (the same response shape as the sequential-retry path).

#### L-6 — Cloudinary upload signatures are unconstrained
- **Where:** `infrastructure/storage.rs::upload_signature`.
- **Evidence:** The signature covers only `folder` + `timestamp`. It does not pin `resource_type`, allowed formats, or a max file size, so a holder of a signature (admin-only issuance — this is not a public endpoint) can upload arbitrary file types and sizes into the products folder within Cloudinary account limits. Product image URLs are validated only as HTTPS + image extension; content is never inspected (by design — bytes never touch the backend).
- **Impact:** Low: requires an admin session. Main risks are storage-cost abuse by a rogue/compromised admin and non-image content landing on the store's CDN folder.
- **Fix:** Sign `allowed_formats`/`resource_type=image` and a size-relevant parameter set with the upload preset; keep the admin-only gate.

#### L-7 — No dependency-vulnerability scanning; CI workflow not active
- **Where:** repo workflow (`.github/` is untracked in git status; per project history the CI workflow file could not be pushed because the `gh` token lacks the `workflow` scope).
- **Evidence:** `cargo audit` is not installed on the dev VM and there is no evidence it runs anywhere; `cargo deny` is not configured. If CI is not running on push, the (extensive) test suite and any future audit step provide no regression protection.
- **Fix:** Land the CI workflow (user must run `gh auth refresh -s workflow` or upload via web), add `cargo audit` (and optionally `cargo deny`) as a CI job, and re-check on a schedule.

---

## 4. Dependency audit results

**`cargo audit` could not be executed**: cargo itself is present (`~/.cargo/bin/cargo`), but the `cargo-audit` subcommand is **not installed** (`error: no such command: audit`). Per audit constraints, nothing was installed. `cargo deny` is likewise absent and unconfigured. **Recommendation:** install `cargo-audit` in CI (not on this VM) and run it against `Cargo.lock`; treat this section as *unverified by tooling* until then.

Manual `Cargo.lock` review of the security-relevant crates — all are current, actively maintained releases; nothing flagged as outdated or abandoned:

| Crate | Locked version | Note |
|---|---|---|
| axum | 0.8.9 | current 0.8 line |
| tower-http | 0.6.11 | current |
| tokio | 1.54.1 | current |
| jsonwebtoken | 9.3.1 | current; alg pinned via `Validation` |
| argon2 | 0.5.3 | current |
| mongodb | 3.10.2 | current 3.x |
| reqwest | 0.12.28 | rustls-tls, no OpenSSL |
| rustls / ring | 0.23.48 / 0.17.14 | current |
| validator | 0.20.0 | current |
| sha1 | 0.10 | used **only** for Cloudinary's documented signature scheme — not a security control; not a finding |

The dependency set is small and conservative (no JWT alternatives, no extra auth frameworks, no unmaintained crates observed). The gap is process (L-7), not selection.

---

## 5. Prioritized Phase 3 implementation order

All batches preserve existing API contracts (paths, envelopes, status codes) unless noted.

**Batch 1 — Restore the brute-force boundary (H-1, H-2 login part)**
1. Trusted-proxy-aware client IP: peer address by default; forwarding headers honored only from configured proxies.
2. Move the login limiter to a shared store (Mongo counters or Redis) with the same (IP, email) semantics; add `Retry-After` to 429 responses.
3. Extend the limiter middleware to register (per IP), forgot/reset-password (per IP + per email), with fail-closed behavior on auth routes.

**Batch 2 — Money & session integrity (M-2, M-5, M-1)**
4. Webhook amount/currency verification + Stripe idempotency key on intent creation.
5. Atomic password-reset token claim.
6. Origin/Referer allowlist check on cookie-authenticated mutations (and document the `SameSite=None` precondition).

**Batch 3 — Abuse resistance & operability (H-2 remainder, M-4, M-6)**
7. General per-IP rate limit (e.g., 100/min) and per-user limits on review creation, coupon apply, and order creation.
8. `TimeoutLayer`, global concurrency limit, `CatchPanicLayer`, graceful shutdown.
9. Structured JSON logging with request IDs; log auth failures/successes, 429s, 403s; define alert hooks for refresh-reuse and webhook-rejection spikes.

**Batch 4 — Hardening polish (M-3, L-1…L-7)**
10. Decide the access-token staleness policy (document the 15-min window, or DB re-check for `AdminUser`).
11. Dummy-verify on unknown-email login; common-password blocklist.
12. Cart quantity cap + checked arithmetic in pricing.
13. Idempotency-conflict → return existing order (L-5); constrained Cloudinary signatures (L-6).
14. Land CI with tests + `cargo audit`; document JWT rotation limits (L-3) in `SECURITY.md`.

**Explicitly not recommended now:** replacing HS256 with EdDSA (no present vulnerability; separate per-type secrets + ≥32-char minimums are adequate), adding a CAPTCHA before the Batch 1/3 rate limits exist (CAPTCHA is a step-up for when limits trip, not a substitute), and any change to the refresh-rotation design, which is already correct.
