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

**Phase 2 — Authentication: complete.**

- Backend: registration (always customer role), login/logout, JWT
  access (15 min) + refresh (7 day) tokens in HttpOnly cookies, refresh
  rotation with reuse detection and family revocation, Argon2id password
  hashing, forgot/reset password (hashed single-use tokens, all sessions
  revoked on reset), change password, role-based authorization with an
  admin guard, in-memory login rate limiting, and an env-driven
  `seed_admin` binary for the first admin account. Unique email / partial
  unique phone indexes and refresh/reset-token TTL indexes are created
  at startup.
- Frontend: login, register, forgot-password, and reset-password pages
  (React Hook Form + Zod, Sonner toasts), a completed auth service and
  current-user hook, auth-aware header, and UX-only route protection
  for `/account/*` and `/admin/*` via `src/proxy.ts` (Next 16's renamed
  middleware; the backend remains the real security boundary).

**Phase 1 — Foundation: complete** (frontend deps/shadcn/API client,
Rust/Axum backend scaffold, MongoDB connection, health endpoints).

Verification: backend `cargo build` passes and `cargo test` passes
(14 unit tests: JWT, Argon2, token hashing, rate limiter, config —
no live database needed); frontend `npm run lint` and `npm run build`
pass. MongoDB was not run on the build VM (no Docker/mongod there), so
live register/login flows against a real database are not yet tested.

Next: Phase 3 — product system (categories, products, inventory).
