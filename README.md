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
(35 unit tests — the 14 from Phase 2 plus slug, product validation,
discount, query-parsing/sort, inventory-math and storage-signature
tests; all DB-free by design); frontend `npm run lint` passes with no
errors or warnings and `npm run build` passes (routes `/`, `/products`,
`/products/[slug]`, `/admin/products`, `/admin/products/new`,
`/admin/products/[id]/edit`, `/admin/categories` all build). MongoDB
was not run on the build VM (no Docker/mongod there), so live catalog
flows (CRUD, search, seeding) against a real database are not yet
tested.

Next: Phase 4 — shopping system (cart, wishlist, addresses, checkout,
orders, Stripe payments).
