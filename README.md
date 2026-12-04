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

**Phase 1 — Foundation: complete.**

- Frontend: Phase 1 dependencies installed (TanStack Query, Zustand,
  React Hook Form + Zod, lucide-react, sonner), shadcn/ui set up manually
  for Tailwind v4 (design tokens from `docs/DESIGN.md`, `Button`
  component), central typed API client with refresh-on-401, providers,
  cart UI store, service/type/schema layers.
- Backend: Cargo project with config from environment, MongoDB
  connection, central error/response envelopes, `/health` and `/ready`
  endpoints, and skeletons for all business modules. The backend
  compiles (`cargo build` passes). MongoDB was not run during Phase 1
  verification on the build VM (no Docker/mongod there), so `/ready`
  against a live database is not yet tested.

Next: Phase 2 — authentication.
