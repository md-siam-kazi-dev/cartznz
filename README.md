# Cartznz

Global single-vendor e-commerce platform.

- **Scope:** global store, **USD only**, payments through **Stripe only**
- **Frontend:** Next.js + TypeScript + Tailwind CSS + shadcn/ui (`frontend/`)
- **Backend:** Rust + Axum REST API (`backend/`), MongoDB, custom JWT auth
  (Argon2id, HttpOnly access/refresh cookies with rotation)

Full specifications live in `docs/`: `PRD.md`, `ARCHITECTURE.md`,
`DATABASE.md`, `DESIGN.md`.

## Repository layout

```text
cartznz/
├── frontend/   Next.js storefront + admin dashboard
├── backend/    Rust + Axum API (modular monolith)
├── docs/       Product, architecture, database and design specs
└── compose.yaml  Local MongoDB (single-node replica set)
```

## Run locally

Database (MongoDB 8, replica set — required for transactions):

```bash
docker compose up -d
```

Frontend:

```bash
cd frontend
cp .env.example .env.local
npm install
npm run dev        # http://localhost:3000
```

Backend (requires a Rust toolchain, e.g. via rustup):

```bash
cd backend
cp .env.example .env
cargo run          # http://localhost:8080 — GET /health, GET /ready
```

## Status

**Phase 4 — Shopping system: complete.**

- Backend: address book (`/api/v1/addresses`, strictly own addresses,
  default-address rules); server cart (`/api/v1/cart`) enriched with
  current product data — prices and stock are always recomputed from
  the database, never trusted from the client — with guest-cart merge
  and coupon apply/remove validated per DATABASE.md §14; wishlist
  (`/api/v1/wishlist`) with move-to-cart; a shared pricing service
  (integer USD cents, percentage discounts with max caps, fixed
  discounts clamped to the subtotal, minimum-order rules, flat shipping
  `SHIPPING_FLAT_RATE_CENTS` default 999, free at/above
  `FREE_SHIPPING_THRESHOLD_CENTS` default 7500 measured after discount,
  tax field present and 0); orders (`/api/v1/orders`) with preview,
  idempotency-key-required creation (replays return the original
  order), atomic inventory reservations with rollback, immutable
  item/pricing/address snapshots, `CZ-YYYYMMDD-000001` order numbers
  from an atomic counters collection, order history/tracking, and
  customer cancel for unpaid pending orders (paid orders return 409 —
  refunds are the Phase 5 admin flow); payments via Stripe
  (`infrastructure/payment.rs`, mirroring the storage trait pattern):
  PaymentIntent creation over the Stripe REST API, and a webhook
  (`POST /api/v1/payments/webhook/stripe`) that verifies the
  `Stripe-Signature` header manually (HMAC-SHA256, 300s tolerance,
  constant-time compare), deduplicates events via a `stripe_events`
  collection, converts reservations to sales on
  `payment_intent.succeeded`, and releases reservations + restores
  coupon usage on failure/cancellation. Without `STRIPE_SECRET_KEY`,
  checkout fails with 501 `PAYMENT_NOT_CONFIGURED` before any order is
  written; without the webhook secret the webhook returns 501.
- Frontend: unified cart state (guests use the persisted local cart;
  logged-in users get the authoritative server cart, with the guest
  cart merged once at login), `/cart` with coupon UI and honest
  server error messages, `/wishlist` with heart toggles on product
  cards/detail, a customer account area (`/account` overview, orders
  list + detail with tracking timeline and cancel, address book,
  security/change-password), and `/checkout` — saved/inline address,
  server pricing preview, order placement with an idempotency key,
  Stripe Payment Element, and a `/checkout/confirmation` page that
  polls the order and honestly shows paid / pending (awaiting webhook)
  / failed. When `NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY` is unset,
  checkout shows a clear "payments are not configured" state.

**Phase 3 — Product system (catalog): complete.**

- Backend: full category module (public list/detail; admin CRUD with
  parent/child hierarchy, circular-parent prevention, unique
  auto-generated slugs, delete blocked with 409 while in use) and full
  product module per DATABASE.md §7 — variants with per-variant stock,
  integer USD-cent prices, compare-at rules, SKU uniqueness across
  products *and* variants, activation requirements, archive-instead-of-
  delete. Public catalog APIs: `GET /products` (search, category,
  price/rating/availability/sale/featured filters, six sort orders,
  pagination), `/products/:slug`, `/products/featured`,
  `/products/best-selling`, `/products/:slug/related`; admin product
  CRUD + status endpoint under `/admin/products`. Inventory adjustments
  (`POST /admin/products/:id/inventory/adjust`) are recorded in
  `inventory_movements`, and `GET /admin/inventory/low-stock` reports
  products/variants at or below threshold. Product images are metadata
  (URLs); signed uploads go through Cloudinary when configured —
  `POST /admin/products/images/upload-signature` returns
  501 `IMAGE_STORAGE_NOT_CONFIGURED` until `CLOUDINARY_*` env vars are
  set. A dev-only `seed_catalog` binary inserts sample categories and
  products when the catalog is empty.
- Frontend: real storefront — homepage (hero, category showcase,
  featured, new arrivals, best sellers, trust section, honestly
  disabled newsletter form), server-rendered `/products` listing with
  URL-driven filters/sorting/pagination, header search, product detail
  pages (gallery, variant + quantity selection, specifications, rating
  summary, related products, SEO metadata + Product JSON-LD), and an
  admin catalog UI (`/admin/products`, product form with variants and
  image-URL editors, `/admin/categories`). All data comes from the API;
  there is no mock product data.

**Phase 2 — Authentication: complete** (JWT cookie auth with refresh
rotation, Argon2id, RBAC, `seed_admin`). **Phase 1 — Foundation:
complete.**

Verification: backend `cargo build` passes and `cargo test` passes
(64 unit tests — the 35 through Phase 3 plus pricing math (discount
caps, fixed-vs-percentage coupons, free-shipping edge at exactly
7500), coupon rule validation, cart stock validation, order
cancel-eligibility and order-number formatting, reservation
availability math, idempotency-key requirement, and Stripe webhook
signature verification with correctly-signed, tampered and expired
payloads; all DB-free by design); frontend `npm run lint` passes and
`npm run build` passes (24 routes, including `/cart`, `/wishlist`,
`/account/*`, `/checkout` and `/checkout/confirmation`). MongoDB AND
Stripe were not live on the build VM (no Docker/mongod there, and no
Stripe keys), so checkout and webhook flows are verified by unit
tests (including signature verification) and builds — not live
end-to-end runs. Live catalog flows against a real database also
remain untested for the same reason.

Next: Phase 5 — Admin dashboard (overview, order management, customer
management, review moderation, coupon management).
