# Cartznz Backend — Security Architecture

- **Scope:** `backend/` (Rust + Axum + MongoDB, custom JWT) and the trust boundary it shares with the Next.js BFF frontend.
- **Companion documents:** `SECURITY_AUDIT.md` (Phase 1 findings H-1…L-7 and the batch plan this architecture implements).
- **Status:** Batch 1 (audit §5) is implemented and covered by automated tests. Batches 2–4 are designed here where relevant and marked as such; nothing in this document claims a control exists before its batch lands.

---

## 1. Defense-in-depth layers

No single control is load-bearing. Each layer assumes the one outside it can fail.

| # | Layer | Controls (code location) |
|---|-------|--------------------------|
| 1 | **Platform / perimeter** | Deployed on Vercel's Rust runtime behind the platform ingress; volumetric DDoS protection is the platform's job — the application does not claim to provide it (audit M-4). Self-hosted Docker path runs as a non-root user on a slim base. |
| 2 | **Transport & browser boundary** | HTTPS-only in production (config validation refuses a non-HTTPS `FRONTEND_URL`); HSTS when enabled; strict single-origin CORS with credentials (`app.rs`); security headers on every response incl. errors — CSP `default-src 'none'; frame-ancestors 'none'`, `nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy`, `Permissions-Policy` (`app.rs::security_headers`); 2 MiB global body cap. |
| 3 | **Client identity (abuse dimension)** | Trusted-proxy-aware client-IP resolution (`common/client_ip.rs`, §3 below). The resolved IP keys all auth throttling and is recorded on refresh-token rows. |
| 4 | **Abuse resistance** | MongoDB-backed rate limiting (`modules/auth/rate_limit.rs`, §4 below): per-route policies, shared across instances, persistent across restarts, `Retry-After` on every 429. |
| 5 | **Authentication** | Argon2id password hashing (OWASP profile, env-tuned); HS256 JWTs with separate access/refresh secrets, `iss`/`aud`/`iat`/`exp`/`jti` + `token_type` claims, zero leeway; refresh tokens stored SHA-256-hashed, rotated on every use, reuse revokes the whole token family; password-reset tokens hashed, single-use, 1-hour, revoking all sessions on use; Google ID tokens verified against Google's JWKS (RS256, `kid`, issuer allowlist, `email_verified`). |
| 6 | **Authorization** | Backend extractors on every route: `AuthUser` for customer routes, `AdminUser` (server-side role re-check) for admin routes; registration cannot set a role; systematic ownership checks (orders, addresses, reviews, cart, wishlist) prevent IDOR. |
| 7 | **Data & money integrity** | Prices always recomputed server-side; checkout requires an `Idempotency-Key` backed by a unique index; stock via optimistic-concurrency conditional updates; coupon redemption via atomic conditional `$inc`; Stripe webhook HMAC verified over the raw body with event-ID idempotency. (Batch 2 adds webhook amount/currency cross-check and the atomic reset-token claim.) |
| 8 | **Configuration & secrets** | All secrets from env; production boot fails fast on placeholder/weak JWT secrets, implicit Mongo URI, test Stripe keys, insecure cookies (`config::validate_config`). No secret is ever logged. |
| 9 | **Observability** | `tracing` throughout; admin actions recorded in `audit_logs`; refresh-reuse and webhook-signature failures emit warnings. (Batch 3 adds structured JSON logs, request IDs, and auth-event logging — audit M-6.) |

**Known deliberate gaps** (accepted, documented, scheduled): CSRF protection currently rests on `SameSite` cookies — the Origin/Referer check is Batch 2 (audit M-1). Access tokens carry a role/active snapshot for their ≤15-minute life — policy decision in Batch 4 (audit M-3).

---

## 2. Endpoint security policy table

Rate limits are enforced by the Mongo-backed limiter (§4). "Fail-closed" means a limiter-store error rejects the request with the standard error envelope instead of letting it through uncounted.

| Route | Policy | Dimensions | Status |
|-------|--------|-----------|--------|
| `POST /auth/login` | 10 **failed** attempts / 15 min, then 429 + `Retry-After`; a successful login clears the counter | (client IP, email) | **Batch 1 — implemented** (moved from in-memory to Mongo, semantics unchanged) |
| `POST /auth/login` | 5 requests / min request throttle | client IP | Batch 3 — with the general limiter middleware |
| `POST /auth/google` | Same failure limiter as login, keyed (client IP, `"google"`); skipped entirely when Google sign-in is not configured (endpoint answers 501) | (client IP, fixed) | **Batch 1 — implemented** |
| `POST /auth/register` | 3 requests / min | client IP | **Batch 1 — implemented** |
| `POST /auth/forgot-password` | 3 requests / 15 min | client IP **and** email (independent counters; either tripping rejects) | **Batch 1 — implemented** |
| `POST /auth/reset-password` | 3 requests / 15 min | client IP | **Batch 1 — implemented** |
| General API (all other routes) | 100 requests / min | client IP | Batch 3 — documented target, not yet enforced |
| `POST /products/:id/reviews` | 5 requests / min | authenticated user | Batch 3 |
| Coupon apply / order creation | per-user limits (values TBD with Batch 3) | authenticated user | Batch 3 |

Notes:

- The login policy is a **failure** limiter, not a request limiter: legitimate users who type their password correctly are never throttled by it, and credential stuffing burns budget only on failures. This is the audit's "(IP, email) lockout semantics" — preserved exactly from the previous in-memory implementation (429 after the 10th failure inside the window).
- All Batch 1 auth-route limits are **fail-closed**. Rationale: these endpoints are the credential/reset attack surface; an uncounted attempt is worth more to an attacker than a rejected legitimate attempt costs during a database incident — and a database incident already breaks login itself, since credentials live in the same store.
- The Batch 3 general limiter is planned **fail-open with alerting** for public read routes (availability-first: a limiter outage must not take the catalog down) and fail-closed for write/checkout routes. That split is a Batch 3 decision to confirm when implemented, recorded here so it is made deliberately, not by default.

---

## 3. Trusted-proxy model (audit H-1)

**Problem.** The previous `client_ip()` trusted the first `X-Forwarded-For` value from any caller. The backend origin is public, so the header was fully spoofable: rotating it reset the login-throttle budget and poisoned the IP recorded on refresh-token rows.

**Model** (`common/client_ip.rs`, wired via `ConnectInfo` in `main.rs`):

1. The client IP is the **connection peer address** by default. Forwarding headers are ignored.
2. Forwarding headers are honored **only when the peer itself** is in the trusted-proxy list (`TRUSTED_PROXIES`, comma-separated IPs/CIDRs; empty = trust nothing). A malformed entry fails startup — a typo must not silently widen or disable trust.
3. With a trusted peer, the client is the **first untrusted hop walking the `X-Forwarded-For` chain from the right**, skipping hops that are themselves trusted proxies. Entries left of that hop are client-controlled and never used. If the whole chain is trusted, the leftmost entry is the client. A malformed chain falls back to the peer address. `X-Real-IP` is used only when there is no XFF header.
4. With no connection information (in-process tests), the IP resolves to `"unknown"` and headers are never trusted.

**Production (Vercel).** The Next.js BFF and the platform ingress are the hop in front of the backend: the function's connection peer is that platform/BFF hop, not the end user. Operators must set `TRUSTED_PROXIES` to cover exactly that hop's addresses (per the platform's current egress documentation) — no broader. Until it is set, the backend runs in the safe default: every request resolves to the platform peer address, so per-IP throttles degrade to a shared (peer, email) budget — login protection keeps its per-account dimension, but per-IP register/reset throttles become effectively global. The backend logs a startup warning when `TRUSTED_PROXIES` is empty in production for exactly this reason. A too-broad range (e.g. `0.0.0.0/0`) would re-open the original spoofing hole and must never be used.

---

## 4. Limiter store design

**Store.** MongoDB collection `rate_limits` — the codebase already treats Mongo as its coordination store (coupon counters, idempotency indexes), and no Redis exists in the stack; adding one solely for counters was not justified. One document per key:

```jsonc
{
  "_id": "login:203.0.113.9:user@example.com",  // scope:subject (login: ip:email)
  "count": 4,                                    // hits in the current window
  "windowStart": ISODate("…"),
  "expiresAt": ISODate("…")                      // windowStart + window; TTL-indexed
}
```

**Window model.** Fixed window anchored at the first hit. Each hit is one atomic operation sequence on the single document: `$inc` the live window (`find_one_and_update` filtered on `expiresAt > now`), or atomically reset an expired window, or insert a new one — with the insert race resolved by the unique `_id` and a bounded duplicate-key retry. Concurrent requests cannot lose counts, and no transaction is required. A TTL index on `expiresAt` (created in `database::init_indexes`) reaps dead windows.

Anchored fixed windows differ slightly from the old in-memory sliding window (per-hit timestamps): a burst straddling a window boundary can admit up to ~2× the nominal limit across the boundary. For throttle (not billing) purposes this is acceptable and is the standard trade for O(1) atomic counters; the login *failure* semantics that matter — 10 failures then 429, success clears — are preserved.

**Restart/scale behavior.** State lives in Mongo, so restarts, cold starts, and sibling instances share one budget — the two failure modes of the in-memory limiter on Vercel's runtime (audit H-2).

**`Retry-After`.** Every 429 produced by throttling carries `Retry-After: <seconds until the current window expires>` (ceiling, minimum 1). The response body keeps the existing envelope (`success: false`, `error.code: "RATE_LIMITED"`); no contract changed.

**Fail policy summary.**

| Surface | Policy on store error | Why |
|---------|----------------------|-----|
| Login / Google login (check + record) | Fail-closed (reject with standard envelope; the store error is logged by the error conversion) | Credential-guessing surface; login needs the same database anyway |
| Register, forgot-password, reset-password | Fail-closed | Account-creation and reset-flood surface |
| General/public API (Batch 3, planned) | Fail-open + alert for reads; fail-closed for checkout/writes | Availability of the catalog outweighs throttle precision; money movement does not |

---

## 5. Environment variables introduced (Batch 1)

| Variable | Format | Default | Notes |
|----------|--------|---------|-------|
| `TRUSTED_PROXIES` | Comma-separated IPs or CIDRs, e.g. `10.0.0.0/8,172.16.0.0/12` | *(empty — trust no forwarding headers)* | Parsed and validated at startup; a malformed entry refuses boot in every environment. Production with an empty value logs a warning (see §3). Set in the **backend** Vercel project's env (server-only; it is not a secret, but it is security configuration and must never be client-exposed). Documented in `backend/.env.example`. |
| `TEST_MONGODB_URI` | MongoDB URI | `mongodb://127.0.0.1:27017/?serverSelectionTimeoutMS=500` | Test-only: used by the limiter store/HTTP tests, which skip when no MongoDB is reachable. Never read by application code. |

No new secrets were introduced, and no existing variable changed meaning.

---

## 6. Batch roadmap (from audit §5)

- **Batch 1 — done:** trusted-proxy client IP; Mongo-backed login limiter with `Retry-After`; register/forgot/reset throttling, fail-closed. Tests: IP-resolution unit tests (spoofed headers ignored, trusted chain walked correctly), store tests (threshold, cross-instance sharing, expired-window reset), HTTP tests (429 + `Retry-After` on login/register/forgot/reset; spoofed XFF cannot reset the budget; a second forwarded client behind one trusted proxy keeps its own budget).
- **Batch 2 — next:** Stripe webhook amount/currency verification + intent idempotency key (M-2); atomic reset-token claim (M-5); Origin/Referer check on cookie-authenticated mutations (M-1).
- **Batch 3:** general 100/min/IP limiter + per-user review/coupon/checkout limits (§2); timeouts/concurrency/panic layers and graceful shutdown (M-4); structured JSON logging with request IDs and auth-event logging (M-6).
- **Batch 4:** access-token staleness policy (M-3); login timing equalization and common-password blocklist (L-1/L-2); cart quantity cap + checked pricing arithmetic (L-4); idempotency-conflict returns the existing order (L-5); constrained Cloudinary signatures (L-6); CI with `cargo audit` (L-7).
