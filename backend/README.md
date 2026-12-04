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

Phase 1 status: foundation only — config, MongoDB connection, error and
response conventions, health/readiness endpoints, and module skeletons.
Auth arrives in Phase 2, catalog in Phase 3.
