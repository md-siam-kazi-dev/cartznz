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

Phase 1 (foundation), Phase 2 (authentication), Phase 3 (catalog) and
Phase 4 (shopping: cart, wishlist, addresses, orders, Stripe payments)
are complete.

## Shopping (Phase 4)

Addresses: `GET/POST /api/v1/addresses`, `PATCH/DELETE
/api/v1/addresses/:id` (own only — another user's id is a 404; first
address becomes default, setting a default unsets the others, deleting
the default promotes the oldest remaining).

Cart: `GET /api/v1/cart` (enriched with current product data; prices
and stock always recomputed), `POST /api/v1/cart/items`,
`PATCH/DELETE /api/v1/cart/items/:itemId`, `DELETE /api/v1/cart`,
`POST /api/v1/cart/merge` (guest-cart merge, quantities capped at
available stock), `POST/DELETE /api/v1/cart/coupon` (validated per
DATABASE.md §14).

Wishlist: `GET /api/v1/wishlist`, `POST /api/v1/wishlist` (idempotent
add), `DELETE /api/v1/wishlist/:productId`,
`POST /api/v1/wishlist/:productId/move-to-cart`.

Orders: `POST /api/v1/orders/preview` (pricing + stock validation, no
writes), `POST /api/v1/orders` (requires an `Idempotency-Key` header —
400 without it, replays return the original order; reserves inventory
atomically per line with rollback, snapshots items/pricing/address,
creates the Stripe PaymentIntent, and only then clears the cart — a
Stripe failure cancels the just-created order and releases
reservations, so there are no orphan pending orders), `GET
/api/v1/orders`, `GET /api/v1/orders/:id` (another user's order is a
403), `GET /api/v1/orders/:id/tracking`, `POST
/api/v1/orders/:id/cancel` (pending + unpaid/failed only; paid orders
return 409 — refunds are the Phase 5 admin flow).

Payments: `POST /api/v1/payments/webhook/stripe` (no auth — the
`Stripe-Signature` HMAC-SHA256 verification is the auth; 300s
tolerance, constant-time compare, raw body). `payment_intent.succeeded`
marks the payment/order paid and converts reservations into sales
(inventory movement `sale`); `payment_intent.payment_failed` /
`canceled` fail the payment, cancel the order, release reservations
and restore coupon usage. Processed event ids are recorded in
`stripe_events`, so duplicate deliveries return 200 without
re-applying effects; unknown event types return 200 ignored. Without
`STRIPE_SECRET_KEY`, order creation fails with 501
`PAYMENT_NOT_CONFIGURED` before any writes; without
`STRIPE_WEBHOOK_SECRET` the webhook returns 501. Refund creation exists
in `infrastructure/payment.rs` for the Phase 5 admin flow.

Pricing lives in `src/modules/orders/pricing.rs` (pure, unit-tested):
integer USD cents, percentage discount with max cap or fixed discount
clamped to the subtotal, minimum-order checks, flat shipping from
`SHIPPING_FLAT_RATE_CENTS` (default 999), free at/above
`FREE_SHIPPING_THRESHOLD_CENTS` (default 7500) measured on the
post-discount subtotal, tax 0 (disabled in store settings).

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

- `best_selling` ranks by recorded sales once orders exist (Phase 4
  added the order system); until sales data accumulates it falls back
  to featured-first, then newest (documented in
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
