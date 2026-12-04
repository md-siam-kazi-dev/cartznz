# Cartznz — Build Plan

## Context
Single-vendor e-commerce platform specified across four docs: Next.js storefront + admin, Rust/Axum API, MongoDB, custom JWT auth. The repo is greenfield — only `PRD.md` is committed, the other three docs are untracked, no code exists. This plan takes the repo to the MVP in PRD §19 and folds in your decisions: **USD for a global audience (docs updated), DATABASE.md wins on schema, email required, Stripe-only payments, no COD, simple tax rate.**

Environment: Node 24.12, npm 11.6 and Docker 29.9 (daemon reachable) are present. **Rust and MongoDB are not installed.** Disk is 93% used (17 GB free) — sufficient, but tight. Physical goods and npm are assumed.

No code exists to reuse; the specs' concrete assets are adopted as-is: DATABASE.md §22 indexes + §23 validators, ARCHITECTURE.md §7.3 response envelope and §19.3 critical tests, DESIGN.md §3/§5 tokens and §6 component list.

## 1. Decisions locked in
| Topic | Decision |
|---|---|
| Currency | **USD.** Money is integer **cents** (`i64`; `1999` = $19.99); `currency: "USD"` stored on product prices, order pricing and payments. Single currency. |
| Payments | **Stripe only** — cards, Apple Pay, Google Pay via one Payment Element. **No COD**: every order is paid before it is confirmed. |
| Tax | Settings toggle (on/off + one flat rate) on the merchandise subtotal after discount. |
| Sign-up | **Email required** (normalized, unique) + password. Phone optional in the profile, required on shipping addresses. Password reset by email. |
| Schema conflicts → DATABASE.md | camelCase fields; its collection names; product `draft/active/archived`; payment `pending/paid/failed/refunded/partially_refunded`; `price` = what the customer pays, `compareAtPrice` = struck-out original. |
| Kept from PRD / ARCHITECTURE | Review `status: pending/approved/rejected/hidden`; `refunded` as an 8th order status; ARCHITECTURE's modular backend and feature-based frontend layouts. |
| Extra collections | `counters` (order numbers), `webhook_events` (Stripe dedupe), `newsletter_subscribers` (only PRD/ARCHITECTURE list it). DATABASE's optional `inventory_movements` and `coupon_redemptions` are built. |

## 2. Spec rewrite: BDT/Bangladesh → USD/global
You asked for the docs to be updated. One pattern across all four:
- **Money:** BDT/৳ → USD/$; "poisha"/"taka" → cents; examples and settings rewritten as cents (shipping `599` = $5.99, free-shipping threshold `7500`). DATABASE §3.2, §7, §11, §14, §18 · ARCHITECTURE §5.4 · PRD §6.8, §8.3–8.5 · DESIGN §8.3, §9.3, §15.1.
- **Payments:** bKash/Nagad/SSLCommerz/COD → Stripe; online payments move from "future" to MVP; COD removed from flows, acceptance scenarios, roadmap and Definition of Done. PRD §5.5, §10.1, §15–16, §18–19 · ARCHITECTURE §8.5, §9, §20 · DATABASE §11–12, §25 · DESIGN §11.3.
- **Addresses:** Division/District/Area → Country (ISO code), State/Province, City, Postal code, address lines; `+880`/Dhaka examples → international. PRD §5.5, §8.2, §8.4 · DATABASE §5, §10, §11 · DESIGN §11.2.
- **Config/env:** `country: "Bangladesh"` → configurable store country; Stripe keys added. PRD §14 · ARCHITECTURE §17 · DATABASE §31.
- **Contradictions** that lost to DATABASE.md (snake_case examples, `published`, `unpaid`) are corrected in PRD and ARCHITECTURE so future agents don't re-litigate them.
- Everything is recorded in `docs/DECISIONS.md`.

## 3. Defaults for gaps the docs leave open
- **Guest cart** allowed (local storage, merged into the server cart at login); checkout requires an account.
- **Reviews:** one per customer per product; "verified purchase" = product is in one of the customer's delivered orders.
- **Variants:** variant-level inventory is authoritative (PRD §8.3); product-level stock only for simple products.
- **Shipping (MVP):** flat rate + free-shipping threshold from settings, limited to a configurable ship-to country list.
- **Search (MVP):** MongoDB text index over name, tags, SKU. Typo tolerance (Atlas Search) later.
- **One revenue rule for every KPI:** `pricing.total` of **paid** orders; merchandise sales exclude shipping; refunds net out; cancelled orders never count. Best sellers and all sales metrics are aggregated from order snapshots.
- **Image uploads** pass through the backend (validate → `StorageProvider`: local disk in dev, Cloudinary in production).
- **Production cookies:** API on `api.<domain>` so `SameSite=Lax` HttpOnly cookies work; CSRF = double-submit token + `Origin` check on mutations.
- Offset pagination (`page`/`limit`); background jobs are in-process `tokio` tasks.
- **Versions** (current stable, re-checked at scaffold): axum 0.8 · tokio 1.54 · mongodb 3.10 (bson via the driver's re-export) · jsonwebtoken 12 · argon2 0.6 · validator 0.21 · utoipa 6 · tower-http 0.7 · next 16.5 · react 19.3 · tailwind 4.3 · TanStack Query 5 · zustand 5 · zod 4 · react-hook-form 7.92 · recharts 3 · Stripe.js.

## 4. Rules that hold in every phase
- The backend is the only source of truth for prices, totals, discounts, stock and roles. The frontend never sends an amount.
- Handler → service → repository. No Mongo in handlers, no HTTP in services.
- **Stock is two numbers** — `quantity` (on hand) and `reserved`; available = quantity − reserved — changed only by conditional atomic updates, each writing an `inventory_movements` record.
- **Auth:** Argon2id; 15-min access + 7-day rotating refresh tokens in HttpOnly cookies, hashed at rest, family-level reuse detection; inactive accounts rejected on every request; `AuthUser`/`AdminUser` extractors so a route cannot forget its guard.
- **Payment state** changes only from signature-verified, deduplicated Stripe webhooks — never from the browser.
- Every page ships loading, empty and error states (DESIGN §28). Within a phase the PRD/DESIGN feature lists are the backlog; anything deferred is called out in that phase's report.

## 5. Order + payment flow (replaces COD)
1. `POST /orders` with an idempotency key → one MongoDB transaction: re-price from the database, validate stock/coupon/address, **reserve** stock, create the order (`pending`, payment `pending`, item + address snapshots, `statusHistory`, `reservationExpiresAt`), create the payment record, record the coupon redemption, clear the cart.
2. After commit: create the Stripe PaymentIntent for `pricing.total` (idempotency key = payment id); return `clientSecret`.
3. The browser completes Stripe's Payment Element; the confirmation page polls order status.
4. Webhook `payment_intent.succeeded` (raw-body signature check, event-ID dedupe) → transaction: payment `paid`, order payment `paid`, order → **`confirmed`**, stock **committed** (`quantity −= n`, `reserved −= n`). `payment_failed` → payment `failed`; the order stays pending for retry.
5. **Expiry job** (every minute): unpaid orders past `reservationExpiresAt` are cancelled, reservations released, coupon reversed. A payment landing after expiry is auto-refunded and flagged to the admin.
6. After payment: `confirmed → processing → shipped (tracking number) → delivered`; `returned`/`refunded` per ARCHITECTURE's state machine. Cancelling before commit releases stock; after commit it restocks (audited). Customers cancel unpaid orders directly and *request* cancellation for paid, unshipped orders — admin approval triggers a Stripe refund + restock.
7. Admin refunds (full/partial) call Stripe's Refunds API → payment `refunded`/`partially_refunded`.
8. A **sandbox provider** (refused in production) drives the same confirmation workflow without Stripe keys.

## 6. Layout
```text
cartznz/
├── compose.yaml · .gitignore · README.md
├── docs/        PRD · ARCHITECTURE · DATABASE · DESIGN (updated) · DECISIONS.md
├── backend/src/ main.rs · app.rs · state.rs · config/ · database/{connection,indexes,validators,seed}.rs
│                common/{errors,responses,pagination,security}/ · middleware/
│                modules/<name>/{routes,handler,service,repository,model,dto}.rs
│                  (auth, users, categories, products, cart, addresses, wishlist, coupons, orders,
│                   payments, inventory, reviews, notifications, analytics, settings)
│                infrastructure/{email,storage,payment/{provider,stripe,sandbox}}.rs · tests/
└── frontend/src/ app/{(store),(auth),account,admin}/ · services/api-client.ts · proxy.ts
                 features/{auth,products,cart,checkout,orders,reviews,wishlist,analytics}/
                 components/{ui,shared,storefront,account,admin}/ · hooks/ · stores/ · lib/ · types/ · schemas/
```

## 7. Phases
Each phase ends runnable with tests green; I report at each boundary and continue.

**Phase 0 — Prerequisites, skeleton, docs**
- Install Rust (rustup). `compose.yaml` runs MongoDB as a single-node replica set — transactions need one.
- Root `.gitignore` + `README.md`; move the four specs into `docs/` (ARCHITECTURE §2 — say if you'd rather keep them at the root); apply the spec rewrite (§2); write `DECISIONS.md`.
- Backend: Axum app, env config validated at startup, tracing + request IDs, `/health` and `/ready`, `AppError` → `{success, message, data | error}` envelope, CORS, body-size limits, Mongo connection + index/validator creation, Swagger UI.
- Frontend: Next.js + Tailwind + shadcn/ui, design tokens from DESIGN §3/§5/§26, Geist, `api-client.ts` (browser: `credentials: include`; server components forward cookies), TanStack Query provider, `shared/` primitives incl. one cents → `$x.xx` formatter.
- Admin seed CLI (`seed_admin`; credentials from env/stdin, never hardcoded).

**Phase 1 — Authentication**
- Backend: register (customer role forced), login, refresh (rotation + reuse detection), logout, `/auth/me`, change password (revokes other sessions), forgot/reset (single-use hashed token; email behind a provider trait — console in dev, Resend in production), login rate limiting.
- Frontend: `(auth)` pages, current-user query, route gate that asks the Rust API who you are (UX only; Rust stays the boundary).
- Tests: register/login, rotation, reuse → family revoked, 401 vs 403, blocked account rejected.

**Phase 2 — Catalog**
- Backend: categories (tree, cycle prevention, delete only when unused), products (CRUD, variants, SKU/slug uniqueness, price rules), public listing with filters/sort/pagination, by-slug, featured/new/best-selling, text search, image upload, inventory adjustment + movement log.
- Storefront: layout (announcement bar, navbar, search, footer), homepage, product listing with URL-state filters, product details (gallery, variants, quantity, add to cart / buy now), category pages, search results, SEO (metadata, JSON-LD, sitemap, robots).
- Admin: product list + sectioned form with image manager; category management.
- Tests: customer can't create products, drafts invisible publicly, duplicate SKU/slug rejected, sale price ≤ regular.

**Phase 3 — Cart, checkout, Stripe, orders (critical)**
- Backend: server cart + validation, backend quote (subtotal, coupon, shipping, tax, total), addresses (ownership, single default, ship-to check), wishlist, coupons (validation + atomic redemption), the flow in §5, customer order list/detail/tracking, admin order list/detail/status transitions (state machine, audit log, notifications), refund endpoint.
- Frontend: cart (guest + signed-in), wishlist, account layout, addresses, checkout with Stripe Payment Element, confirmation page, account orders with timeline + cancel/request-cancel; admin orders table, detail, refund/status dialogs.
- Tests: concurrent checkouts can't oversell; idempotent checkout; repeated webhook doesn't double-process; failed payment holds stock until expiry; expiry releases stock; late payment after expiry triggers a refund; order ownership isolation; snapshots survive product edits; coupon limit under concurrency.

**Phase 4 — Reviews, notifications, customers**
- Backend: reviews (verified-purchase check, edit/delete own), moderation, admin replies, rating aggregate updated transactionally; notifications (customer + admin audience); admin customers (search, order count, total spend, block/unblock → sessions revoked); audit log.
- Frontend: product-page reviews (summary, distribution, verified badge, store replies, write-a-review), account reviews, admin review/customer management, notification bell.
- Tests: non-purchaser can't review, one review per product/customer, only approved reviews public, aggregates correct.

**Phase 5 — Admin dashboard, analytics, settings**
- Backend: analytics endpoints (overview, revenue, orders, products, customers, top-products) with period filters, all on the one revenue rule; settings CRUD (store info, shipping, tax).
- Frontend: admin shell, overview (KPI cards, revenue chart, recent orders, best sellers, low stock, payment-method mix, sales by category), analytics page, inventory, coupons, settings, printable invoice.
- Tests: metrics against seeded fixtures with known totals.

**Phase 6 — Hardening & delivery**
- Dev seed data; end-to-end Playwright smoke (register → browse → cart → Stripe test payment → admin fulfil); security pass (rate limits, CSRF, security headers, typed query DTOs only); responsive + accessibility pass (DESIGN §28); `.env.example` files; backend Dockerfile; `docs/` for API, DEVELOPMENT, DEPLOYMENT.
- I stop before provisioning cloud accounts.

## 8. Verification
- `cargo test` at every phase: unit tests for rules (state machine, pricing, coupon/tax math, webhook signature) and integration tests on a fresh test database against the Docker Mongo.
- Payments: the whole flow on the sandbox provider first; then a real Stripe **test-mode** pass once you share test keys.
- Frontend: `tsc --noEmit`, `next build`, Vitest/RTL for forms and cart logic, and a browser pass at each phase end.

## 9. What I need from you
1. OK to install Rust via rustup (`~/.cargo`, `~/.rustup`, one PATH line in your shell profile) and to run MongoDB in Docker.
2. Stripe **test-mode** keys when available (free Dashboard account; no business verification) — not needed to start. Going live needs a business in a Stripe-supported country.
3. No Cloudinary or Resend keys needed to start.
4. I won't commit unless you ask — say if you want a commit per phase.

**Out of scope:** COD and BD gateways, PayPal, multi-currency, automatic tax (Stripe Tax), shipping zones, abandoned-cart recovery, banners, live chat, loyalty, gift cards, Q&A, comparison, Atlas Search typo tolerance, server-generated PDFs.