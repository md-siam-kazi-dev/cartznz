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
│               (+ DEPLOYMENT.md — the go-live runbook)
├── compose.yaml       Local MongoDB (single-node replica set)
├── compose.prod.yaml  Production stack (frontend + backend + MongoDB)
└── SECURITY.md        Security model + pre-launch checklist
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

**Phase 7 — Testing, hardening & deployment-readiness: complete.
The 7-phase build roadmap is finished.**

- **BFF refactor (post-Phase 7, per user request):** the browser no
  longer calls the Rust backend directly and never sees its URL.
  Every API call goes through Next.js **Server Actions**
  (`frontend/src/actions/*`), backed by a server-only backend client
  (`frontend/src/server/backend.ts`, marked `server-only`) that reads
  the backend URL from the non-public runtime env var
  `BACKEND_API_URL`, forwards the HttpOnly auth cookies, performs
  refresh-on-401 server-side, and propagates backend `Set-Cookie`
  headers back to the browser. Reads from client components use the
  same actions as TanStack Query functions; Server Components and
  `sitemap.ts` use the server client directly. Exceptions, by design:
  CSV exports stream through a Route Handler (`/api/exports/[type]` —
  actions cannot stream downloads); the Cloudinary file upload goes
  browser→Cloudinary directly (only its signature comes from the
  backend, via an action); `NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY` stays
  public (publishable keys are public by design; the PaymentIntent
  client secret is obtained via an action); `NEXT_PUBLIC_APP_URL`
  stays (the storefront's own public URL). `NEXT_PUBLIC_API_URL` was
  removed everywhere.

- **Security hardening:** security response headers on every API
  response (nosniff, DENY framing, referrer/permissions policies,
  `default-src 'none'` CSP for the JSON API, HSTS on in production);
  CORS tightened to the single `FRONTEND_URL` origin with an explicit
  allowed-headers set; 2 MB global request-body limit; fail-fast
  production config validation (`APP_ENV=production` refuses to boot
  with placeholder/weak JWT secrets, a non-explicit MongoDB URI,
  missing or **test-mode** Stripe keys, a non-HTTPS frontend URL, or
  insecure cookies); Secure cookie flag forced on in production.
  Model + pre-launch checklist: [`SECURITY.md`](SECURITY.md).
- **Testing:** HTTP-level router tests that need no database
  (health, readiness-503, 404 envelope, 401s on protected/admin
  routes, malformed-body 400/422, oversized-body 413, CORS origin
  behaviour, HSTS on/off), production-config validation tests, and
  cookie-flag tests. Frontend gates are lint + `typecheck`
  (`tsc --noEmit`, new) + build. `cargo build --release` verified.
- **CI:** `.github/workflows/ci.yml` — backend `cargo test` +
  release build, frontend `npm ci` + lint + typecheck + build, on
  every push/PR. (Runs on GitHub; not executed from the dev VM.)
- **Deployment config (files only — NOT run; the dev VM has no
  Docker):** multi-stage `backend/Dockerfile` and
  `frontend/Dockerfile` (Next standalone output, now enabled),
  root `compose.prod.yaml` (frontend + backend + MongoDB 8 replica
  set with auth/keyfile, localhost-bound ports behind a TLS proxy),
  `.env.prod.example`, production notes in both `.env.example`
  files. Step-by-step go-live guide: [`docs/DEPLOYMENT.md`](docs/DEPLOYMENT.md).
- **SEO:** dynamic `sitemap.ts` (static routes + live product and
  category URLs from the API, degrading to static-only if the API is
  unreachable), `robots.ts` (storefront allowed; admin/account/
  checkout/cart/auth disallowed), site-wide OpenGraph/Twitter
  defaults with `metadataBase` from `NEXT_PUBLIC_APP_URL`, canonical
  URLs on the product detail and listing pages, and `noindex` for
  private areas (meta robots on account/auth pages +
  `X-Robots-Tag` headers from `next.config.ts`).

**Phase 6 — Analytics: complete.**

- Backend (all under `/api/v1/admin/analytics`, admin-only): `sales`
  (time series by day / ISO week / month over an inclusive UTC date
  range, max 366 days: gross sales, refunds, net revenue, paid-order
  count, units sold and AOV per zero-filled bucket), `products`
  (per-product units, revenue, order count, current stock and
  sell-through from paid orders), `customers` (new vs returning
  buyers, repeat-purchase rate, average orders per customer, top
  customers by spend), `inventory` (SKU/unit counts, stock value,
  low/out-of-stock counts, dead stock), `coupons` (redemptions,
  discount given and coupon-order revenue per coupon) and `carts`
  (active vs abandoned server carts). Money definitions are shared
  with the Phase 5 overview — net revenue is Σ over payments with
  status paid / partially_refunded / refunded of
  (amount − refundedAmount), computed by the same pure functions in
  `backend/src/modules/analytics/reports.rs`. Product revenue is
  gross item revenue: order-level refunds are not allocated to
  individual products, because a partial refund cannot be attributed
  to a specific line. Products carry no cost field, so inventory
  value is labelled **retail value at selling price**, never a cost
  valuation. Dead stock = active products with available stock and
  no paid sale in the last 90 days; an abandoned cart = a cart with
  items not updated for over 24 hours (checkout clears the cart, so
  remaining items were not purchased). `export?type=sales|products|
  customers|orders` streams a CSV download and is audit-logged.
- Frontend: `/admin/analytics` (the sidebar item is now enabled) —
  tabbed Sales / Products / Customers / Inventory / Coupons reports
  with 7/30/90-day and 12-month presets, a granularity toggle,
  recharts line chart with a text summary and data-table alternative,
  and per-section CSV export buttons.

**Phase 5 — Admin dashboard: complete.**

- Backend: dashboard overview (`GET /api/v1/admin/dashboard/overview
  ?days=30`) — KPIs computed in Rust over orders/payments by pure,
  unit-tested functions. **Net revenue** = Σ over payments with status
  paid / partially_refunded / refunded of (amount − refundedAmount);
  total orders excludes cancelled; units sold and best sellers come
  from paid or partially-refunded orders; average order value = net
  revenue / paid order count; the revenue series groups payments by
  creation day (UTC), netting each payment's refunds against its own
  day, zero-filled over the window. Order management
  (`/api/v1/admin/orders`): search (order number, customer
  name/email/phone), status/payment/date filters, detail with payment
  records (Stripe PaymentIntent ids, refund state) and
  `allowedTransitions` computed from the ARCHITECTURE.md §8.1 state
  machine so the UI never hardcodes it; status updates enforce the
  machine (invalid → 422 with the allowed transitions listed);
  cancelling an unpaid order releases reservations and restores the
  coupon, while cancelling a PAID order is rejected with 409 pointing
  at the refund endpoint (money first); shipped accepts tracking info,
  delivered stamps `shipping.deliveredAt`; internal notes via
  `PATCH /admin/orders/:id/notes`. **Refunds**
  (`POST /api/v1/admin/orders/:id/refund`): issued through Stripe
  against the order's paid payment (501 `PAYMENT_NOT_CONFIGURED` with
  no state change when Stripe is unset); `amountCents` defaults to the
  full remaining amount, over-refunds and refunds of fully-refunded
  payments return 422; the payment records `refundedAmount` + refund
  ids and its status becomes refunded / partially_refunded.
  **Refund/order-status semantics:** `refunded` is reachable only via
  this flow — a full refund moves a delivered/returned order to
  `refunded`, and a not-yet-delivered order to `cancelled` with a
  "refunded" timeline note; partial refunds never change the order
  status. `restock: true` returns sold items to stock (movement type
  `return`) and is accepted only on a full refund. Customers
  (`/api/v1/admin/customers`): search/filter, per-customer order
  counts + total spent, detail with paginated order history and
  address count; block/unblock (`PATCH /admin/customers/:id/status`)
  sets `isActive` and revokes all refresh tokens; admins cannot block
  themselves or another admin (422). Reviews (full module):
  verified-purchase only — a DELIVERED order containing the product is
  required (403 `NOT_PURCHASED`), one review per user per product
  (409), new/edited reviews re-enter moderation as `pending`, public
  listing shows approved reviews only with a rating summary, and the
  product's stored `rating` is recomputed on every moderation change;
  `GET /products/:id/reviews/eligibility` powers the product-page UX;
  admins moderate (`/api/v1/admin/reviews`) and post clearly-marked
  store replies. Coupons: full admin CRUD (`/api/v1/admin/coupons`)
  reusing the Phase 4 application rules — codes stored uppercase and
  unique (409), percentage 1–100 / fixed cents > 0, max-discount cap
  for percentage coupons only, `expiresAt` after `startsAt`; delete is
  blocked with 409 once `usedCount > 0` (deactivate instead).
  Inventory: `GET /api/v1/admin/inventory` (all stock rows, search +
  low-stock filter) and `GET /api/v1/admin/inventory/movements`
  (history). Every admin mutation above writes an append-only
  `audit_logs` entry (DATABASE.md §17). New indexes: reviews
  {productId, status, createdAt} + unique {productId, userId},
  coupons.code unique, audit_logs {actorId, createdAt} +
  {entityType, entityId}.
- Frontend: admin shell (DESIGN.md §14) — sectioned sidebar
  (Overview; Products/Categories/Inventory; Orders/Customers/Reviews/
  Coupons; Analytics and Store Settings shown disabled as Phase 6/7),
  header with admin name + back-to-store, mobile drawer. Overview page
  with 4 primary + 4 secondary KPI cards, a recharts revenue chart
  with an accessible text summary, recent orders, best sellers and
  low-stock alerts. New pages: `/admin/inventory` (full stock table,
  adjust dialog, movement history), `/admin/orders` +
  `/admin/orders/[id]` (state-machine-driven status control, tracking
  form, refund dialog, internal notes, timeline), `/admin/customers`
  + detail (totals, order history, block/unblock with confirmation),
  `/admin/reviews` (moderation queue with status tabs, store-reply
  editor), `/admin/coupons` (RHF + Zod form mirroring backend rules,
  active toggle, guarded delete). The product detail page now has a
  real reviews section: summary + distribution bars, verified badges,
  store replies, and an eligibility-driven write/edit form. Styling
  follows the DESIGN.md tokens — neutral palette, borders over
  shadows, tabular numerals, text-labelled status badges — with no
  gradients or decorative chartjunk.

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

Verification: backend `cargo build` passes, `cargo build --release`
passes (24 MB binary), and `cargo test` passes — **122 tests** (the
101 through Phase 6 plus 21 Phase 7 additions: 8 production-config
validation, 11 HTTP-level router tests, 2 cookie-flag tests; all
DB-free by design). A full-router construction test guards the route
table (it caught a real bug in Phase 5: axum 0.7-style `:id`
parameters panicking under axum 0.8 — all paths now use `{param}`
syntax).
Frontend `npm run lint`, `npm run typecheck`, and `npm run build`
pass (35 route entries, including the new `/sitemap.xml` and
`/robots.txt`).

> **Still pending — a live end-to-end run.** MongoDB and Stripe were
> not live on the build VM (no Docker/mongod there, and no Stripe
> keys), so every flow is verified by unit/HTTP-level tests over
> fixtures and by builds — **not** by a live run against a real
> database with real Stripe events. The Docker/CI/deployment files
> are likewise written and syntax-checked but unexecuted. The first
> live verification is the staging smoke test in
> [`docs/DEPLOYMENT.md`](docs/DEPLOYMENT.md) §10, run where Docker,
> MongoDB, and Stripe test keys exist.

**Roadmap: all 7 phases complete.** Remaining launch work is
operational, not code: buy the domain, provision hosting, and follow
`docs/DEPLOYMENT.md`. One known product gap to schedule before
public launch: transactional email (password-reset mail is dev-log
only — no email provider is wired yet).
