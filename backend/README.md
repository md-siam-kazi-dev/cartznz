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

Phase 1 (foundation) and Phase 2 (authentication) are complete; the
catalog arrives in Phase 3.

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
