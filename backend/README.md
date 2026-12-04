# Cartznz Backend

Rust + Axum REST API for Cartznz — a global single-vendor store.
Prices are **USD only** and payments are processed through **Stripe only**.

## Requirements

- Rust toolchain (stable, via [rustup](https://rustup.rs))
- MongoDB running as a replica set — from the repo root: `docker compose up -d`
  (see the root `compose.yaml`)

## Run

```bash
cp .env.example .env   # fill in real secrets for anything beyond local dev
cargo run
```

The API listens on `SERVER_HOST:SERVER_PORT` (default `127.0.0.1:8080`).

- `GET /health` — liveness
- `GET /ready` — readiness (pings MongoDB)
- Business APIs are versioned under `/api/v1` (also `/api/v1/health`, `/api/v1/ready`)

## Layout

Modular monolith: `src/modules/<name>/` (routes → handlers → services →
repositories, added per phase), shared code in `src/common/`
(errors, response envelopes, pagination), config in `src/config/`,
database setup in `src/database/`.

Phase 1 (foundation), Phase 2 (authentication) and Phase 3 (catalog)
are complete.

## Catalog (Phase 3)

Categories: `GET /api/v1/categories`, `GET /api/v1/categories/:slug`
(public); `GET/POST /api/v1/admin/categories`,
`PATCH/DELETE /api/v1/admin/categories/:id` (admin — delete is blocked
with 409 while products or subcategories reference the category).

Products: `GET /api/v1/products` (filters `q`, `category`, `minPrice`,
`maxPrice` in cents, `availability`, `minRating`, `onSale`, `featured`;
sorts `newest`, `price_asc`, `price_desc`, `best_selling`,
`highest_rated`, `recommended`; `page`/`limit` pagination),
`GET /api/v1/products/featured`, `GET /api/v1/products/best-selling`,
`GET /api/v1/products/:slug`, `GET /api/v1/products/:slug/related`
(public, active products only); `GET/POST /api/v1/admin/products`,
`GET/PATCH/DELETE /api/v1/admin/products/:id` (DELETE archives),
`PATCH /api/v1/admin/products/:id/status` (admin).

Notes:

- `best_selling` has no order data to rank by until Phase 4; it falls
  back to featured-first, then newest (documented in
  `src/modules/products/query.rs`).
- Variant SKU uniqueness is enforced in the product service — a
  MongoDB multikey index cannot guarantee it (see
  `src/modules/products/repository.rs`).
- Inventory: `POST /api/v1/admin/products/:id/inventory/adjust`
  accepts exactly one of `delta` / `newQuantity` plus a required
  `reason`, records an `inventory_movements` entry, and rejects
  results below zero or below the reserved quantity.
  `GET /api/v1/admin/inventory/low-stock` lists products/variants at
  or below their low-stock threshold.
- Images: products store image URLs only. Direct browser uploads use
  Cloudinary signed uploads — set `CLOUDINARY_CLOUD_NAME`,
  `CLOUDINARY_API_KEY` and `CLOUDINARY_API_SECRET`, then call
  `POST /api/v1/admin/products/images/upload-signature`. Until those
  are set the endpoint returns 501 `IMAGE_STORAGE_NOT_CONFIGURED`;
  it never fabricates a signature.

### Seeding a dev catalog

```bash
cargo run --bin seed_catalog
```

Dev only: inserts 3 categories (Electronics, Fashion, Home & Living)
with 2 subcategories (Smartphones, Laptops) and 6 sample products in
USD cents — **only when the products collection is empty**; on any
database that already has products it is a no-op.

## Authentication (Phase 2)

Endpoints under `/api/v1/auth`: `register`, `login`, `logout`,
`refresh`, `me`, `forgot-password`, `reset-password`,
`change-password` (PATCH). Access (15 min) and refresh (7 day) JWTs are
delivered as HttpOnly cookies; refresh tokens are stored only as SHA-256
hashes in MongoDB, rotated on every refresh, with family-wide revocation
on reuse. Passwords are hashed with Argon2id. `GET /api/v1/admin/ping`
is a placeholder admin route guarded by the admin role.

Login attempts are rate-limited in memory (10 failures per IP+email per
15 minutes → HTTP 429); that limiter is per-process and resets on
restart, which is acceptable for the single-instance MVP.

No email provider is configured yet: in development the password-reset
link is logged at debug level (`RUST_LOG=cartznz_backend=debug`); in
production a reset request only logs a warning until a mailer is plugged
into `src/modules/auth/mailer.rs`.

### Seeding the first admin

Public registration always creates a customer. Create the first admin
with the seed binary — the password comes from the environment only and
is never hardcoded:

```bash
ADMIN_EMAIL=you@example.com ADMIN_PASSWORD='a-strong-password' ADMIN_NAME='Your Name' \
  cargo run --bin seed_admin
```

If an admin with that email already exists the command is a no-op; if a
customer with that email exists it refuses to promote the account.
