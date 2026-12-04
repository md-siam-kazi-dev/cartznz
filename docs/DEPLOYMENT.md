# Cartznz — Deployment Runbook

Step-by-step go-live guide for Cartznz (global store, USD only,
Stripe only), written for the actual launch situation: **no domain
and no hosting account yet** — you buy the domain after the build,
then deploy.

> **Status honesty:** the Dockerfiles, `compose.prod.yaml`, and CI in
> this repo are deployment *configuration*. They were written and
> syntax-checked in Phase 7 but have **not been executed** — the dev
> VM has no Docker. The first real run happens on your server in
> §4–§6 below. The application itself is verified by tests/builds
> (122 backend tests, frontend lint/typecheck/build), but a live
> end-to-end run against real MongoDB + Stripe is still pending —
> the smoke test in §10 is where that happens.

---

## 1. Buy the domain

Any registrar (Cloudflare Registrar is a good default: at-cost
pricing, free DNS, optional CDN/WAF in front later).

You need two hostnames:

| Hostname | Points to | Serves |
|---|---|---|
| `your-domain.example` (apex or `www`) | your server | Next.js storefront |
| `api.your-domain.example` | your server | Rust API |

Separate API hostname matters: auth cookies and CORS are configured
for exactly this split (`FRONTEND_URL` = storefront origin).

## 2. Choose hosting

**Primary path — one VPS + Docker Compose (what this repo ships).**
The stack is Next.js + a Rust binary + MongoDB. A single VPS runs
all three via `compose.prod.yaml`, with Caddy on the host for TLS.
This is the cheapest and simplest correct option at launch volume.

- Size: 2 vCPU / 4 GB RAM minimum (Rust + Mongo + Next build headroom);
  4 vCPU / 8 GB is comfortable. Hetzner, DigitalOcean, Linode, Vultr
  all work. Ubuntu 24.04 LTS.
- Install: Docker Engine + Compose plugin, Caddy, `openssl`, `git`.

**Managed alternatives (more money, less ops):**

| Piece | Managed option | Note |
|---|---|---|
| Frontend | Vercel | Set the two public `NEXT_PUBLIC_*` vars (app URL, Stripe publishable key) as build vars, and `BACKEND_API_URL` as a server-side (non-public) env var pointing at your backend host — browsers never call the backend directly (BFF pattern) |
| Backend | Fly.io / Railway / a VPS | Needs a persistent HTTPS endpoint and the backend env vars |
| Database | MongoDB Atlas | See §7 — removes the self-hosted MongoDB service |
| Images | Cloudinary | Same either way (§8) |

If you mix and match, the *values* in §3 stay the same; only where
they are entered changes.

## 3. Environment variable checklist

Backend reads `backend/.env` locally; in production the compose file
feeds it `.env.prod` (repo root — copy `.env.prod.example`).
**Every name below is the exact name the code reads.**

### Backend (`.env.prod` / host env)

| Variable | Required in prod? | Notes |
|---|---|---|
| `APP_ENV` | yes — set by compose | `production` turns on fail-fast validation, Secure cookies, HSTS |
| `SERVER_HOST` / `SERVER_PORT` | set by compose | `0.0.0.0` / `8080` inside the container |
| `MONGODB_URI` | yes | Compose **constructs** it from `MONGO_ROOT_USERNAME` / `MONGO_ROOT_PASSWORD` / `MONGODB_DATABASE`. For Atlas, set it directly and remove the compose override |
| `MONGODB_DATABASE` | yes | e.g. `cartznz` |
| `JWT_ACCESS_SECRET` | yes | ≥ 32 chars, unique. `openssl rand -hex 32` |
| `JWT_REFRESH_SECRET` | yes | ≥ 32 chars, **different** from the access secret |
| `ACCESS_TOKEN_EXPIRY` | no | seconds, default `900` |
| `REFRESH_TOKEN_EXPIRY` | no | seconds, default `604800` |
| `PASSWORD_RESET_EXPIRY` | no | seconds, default `3600` |
| `FRONTEND_URL` | yes | `https://your-domain.example` — the single CORS-allowlisted origin |
| `COOKIE_SECURE` | forced true in prod | leave unset or `true` |
| `COOKIE_SAME_SITE` | no | default `lax`; keep `lax` for the subdomain split |
| `ENABLE_HSTS` | no | default true in production; set `false` only if your proxy already sends HSTS |
| `STRIPE_SECRET_KEY` | yes | **live** key `sk_live_...` (boot fails on `sk_test_...` in production) |
| `STRIPE_WEBHOOK_SECRET` | yes | `whsec_...` from the live webhook endpoint (§5) |
| `SHIPPING_FLAT_RATE_CENTS` | no | default `999` ($9.99) |
| `FREE_SHIPPING_THRESHOLD_CENTS` | no | default `7500` ($75.00) |
| `CLOUDINARY_CLOUD_NAME` / `CLOUDINARY_API_KEY` / `CLOUDINARY_API_SECRET` | for image uploads | all three, or uploads return 501 |
| `ARGON2_MEMORY_COST` / `ARGON2_ITERATIONS` / `ARGON2_PARALLELISM` | no | defaults `19456` / `2` / `1` |
| `EMAIL_PROVIDER_API_KEY` | no | reserved; password reset currently logs the link in dev only — a real email provider is still an open item before public launch |
| `ADMIN_EMAIL` / `ADMIN_PASSWORD` / `ADMIN_NAME` | once, for §6 | used only by `seed_admin` |
| `RUST_LOG` | no | e.g. `cartznz_backend=info,tower_http=info` |

### Frontend

The frontend uses a **BFF pattern**: the browser never calls the Rust
backend directly. All API traffic goes through Next.js Server Actions
(plus one export Route Handler), which call the backend from the
Next.js server. The backend URL is therefore a **server-only runtime**
variable — it is never inlined into the JS bundle and never visible to
visitors. (There used to be a `NEXT_PUBLIC_API_URL`; it was removed for
exactly this reason. Do not reintroduce a public API URL.)

| Variable | Kind | Production value |
|---|---|---|
| `BACKEND_API_URL` | server-only, **runtime** | `http://backend:8080/api/v1` (set by compose.prod.yaml — the internal compose-network address; for split hosting, the backend's URL as seen from the frontend host) |
| `NEXT_PUBLIC_APP_URL` | public, build-time | `https://your-domain.example` |
| `NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY` | public, build-time | `pk_live_...` (publishable keys are public by design) |

`NEXT_PUBLIC_*` values are **inlined into the JS bundle at build
time** — changing them requires a rebuild/redeploy, they are not
runtime settings. `BACKEND_API_URL` is the opposite: change it in the
frontend container's environment and restart, no rebuild.

### Compose-only (`.env.prod`)

| Variable | Notes |
|---|---|
| `MONGO_ROOT_USERNAME` / `MONGO_ROOT_PASSWORD` | root credentials for the self-hosted MongoDB; strong password, stored nowhere else |

## 4. Server setup & first deploy (VPS path)

```bash
# On the VPS, as a sudo user:
git clone https://github.com/md-siam-kazi-dev/cartznz.git
cd cartznz

# 1. Production env
cp .env.prod.example .env.prod
nano .env.prod            # fill in REAL values from §3

# 2. MongoDB replica-set keyfile (required by compose.prod.yaml)
mkdir -p secrets
openssl rand -base64 756 > secrets/mongo-keyfile
chmod 400 secrets/mongo-keyfile
sudo chown 999 secrets/mongo-keyfile     # 999 = mongod user in the mongo image

# 3. Build and start
docker compose -f compose.prod.yaml --env-file .env.prod up -d --build

# 4. Watch it come up
docker compose -f compose.prod.yaml ps
docker compose -f compose.prod.yaml logs -f backend
curl http://127.0.0.1:8080/health        # {"status":"ok",...}
curl http://127.0.0.1:8080/ready         # {"status":"ready","database":"ok"}
```

The backend **validates its config at startup**: if a secret is a
placeholder or Stripe is still on test keys, it exits with a clear
error — check `docker compose logs backend` first when it won't start.

## 5. TLS + reverse proxy (Caddy)

App ports bind to localhost only; Caddy terminates TLS (automatic
Let's Encrypt certificates):

```caddyfile
your-domain.example {
    reverse_proxy 127.0.0.1:3000
}

api.your-domain.example {
    reverse_proxy 127.0.0.1:8080
}
```

DNS: create `A` records for both hostnames → the VPS IP, **before**
starting Caddy (certificate issuance needs them resolving).

Add a coarse rate limit at this layer (Caddy `rate_limit` module or
an Nginx `limit_req_zone`) — the API deliberately ships without a
global in-app limiter; login has its own (see `SECURITY.md`).

## 6. Create the first admin

Registration can never create an admin. With `ADMIN_EMAIL`,
`ADMIN_PASSWORD` (≥ 8 chars — use a long one), and `ADMIN_NAME` set
in `.env.prod`:

```bash
docker compose -f compose.prod.yaml --env-file .env.prod run --rm backend seed_admin
```

It refuses to promote an existing customer account — if the email
was already registered as a customer, use a different admin email.
After seeding, you can clear `ADMIN_PASSWORD` from `.env.prod`.
(Optional demo catalog: `run --rm backend seed_catalog` — dev seed
data; skip it if you will enter real products.)

## 7. MongoDB: self-hosted vs Atlas

- **Self-hosted (default in compose.prod.yaml):** zero extra cost,
  data on your VPS, **you** own backups (§9) and updates. The
  replica set runs with auth + keyfile; Mongo is not exposed on any
  public port.
- **MongoDB Atlas (managed):** create a cluster → a database user →
  Network Access allowlist = your VPS IP only → copy the
  `mongodb+srv://...` URI. Then in `compose.prod.yaml`: delete the
  `mongodb` service and the backend's `MONGODB_URI` override, and
  put the full Atlas URI as `MONGODB_URI` in `.env.prod` (append
  `?replicaSet=...` only if Atlas shows one — the SRV URI usually
  needs no extra params). Atlas free/shared tiers include basic
  snapshots; paid tiers add point-in-time restore.

Choose Atlas if you don't want database ops on your plate; choose
self-hosted to start cheapest. Switching later = dump/restore (§9).

## 8. Cloudinary (product images)

1. Create a Cloudinary account → Dashboard shows cloud name + API
   key/secret.
2. Put all three in `.env.prod` (`CLOUDINARY_*`), restart the
   backend. Without them the admin image-upload endpoint honestly
   returns `501 IMAGE_STORAGE_NOT_CONFIGURED`.

## 9. Stripe — go live

1. **Activate** the Stripe account (Dashboard → Activate; business
   details + bank account for payouts).
2. **Keys (live mode):** Dashboard → Developers → API keys →
   copy `pk_live_...` (frontend build arg) and `sk_live_...`
   (backend `STRIPE_SECRET_KEY`).
3. **Webhook endpoint:** Dashboard → Developers → Webhooks →
   *Add endpoint*:
   - URL: `https://api.your-domain.example/api/v1/payments/webhook/stripe`
   - Events to send: `payment_intent.succeeded`,
     `payment_intent.payment_failed`, `payment_intent.canceled`
     (exactly the events the code handles)
   - After creating it, copy its **Signing secret** (`whsec_...`)
     into `STRIPE_WEBHOOK_SECRET` and restart the backend.
4. Rebuild the frontend after setting `pk_live_...` (build-time
   variable!): `docker compose -f compose.prod.yaml --env-file .env.prod up -d --build frontend`.

> Recommended: do a **staging pass first** — a second subdomain (or
> the same server before DNS cutover) running with
> `APP_ENV=development` and Stripe **test** keys, and run §10 with
> test card `4242 4242 4242 4242`. Note the production compose sets
> `APP_ENV=production`, and in production the API *refuses to boot*
> with test keys (by design) — so staging must override `APP_ENV`,
> e.g. a separate `compose.staging.yaml` or a staging-only env edit.
> Only after the staging smoke test passes, swap in live keys.

## 10. Post-deploy smoke test

Do all of this on the real deployment before announcing:

- [ ] `GET https://api.your-domain.example/health` → 200 `ok`;
      `/ready` → 200 with database ok.
- [ ] Storefront loads over HTTPS; browser console shows no CORS
      errors; `https://your-domain.example/sitemap.xml` and
      `/robots.txt` respond.
- [ ] Register a customer → lands logged in; refresh the page →
      still logged in (cookie session works over HTTPS).
- [ ] Admin login at `/admin` → overview loads.
- [ ] Create a category + product (with a Cloudinary image) →
      appears on the storefront.
- [ ] Add to cart → checkout with Stripe **test** card (staging) →
      confirmation page reaches *paid*.
- [ ] Stripe Dashboard → Webhooks → your endpoint shows the
      `payment_intent.succeeded` delivery as successful (this proves
      signature verification + the full order pipeline).
- [ ] Admin → Orders: the order is *paid*; advance it
      confirmed → processing → shipped (add tracking) → delivered.
- [ ] Customer account shows the order + tracking timeline.
- [ ] Leave a review as the customer (only possible after delivery).
- [ ] Admin → Orders → **Refund** the order → Stripe Dashboard shows
      the refund; order/payment state updates in admin.
- [ ] Analytics page loads; export a CSV.
- [ ] Wrong-password logins × 10 → 429 rate limit kicks in.

## 11. Backups (MongoDB)

Backups you have never restored are a hope, not a backup.

- **Self-hosted:** nightly cron on the VPS:
  ```bash
  docker compose -f compose.prod.yaml exec -T mongodb \
    mongodump -u "$MONGO_ROOT_USERNAME" -p "$MONGO_ROOT_PASSWORD" \
    --authenticationDatabase admin --archive --gzip > /backups/cartznz-$(date +%F).archive.gz
  ```
  Copy archives off the VPS (object storage / another machine),
  keep ≥ 7 daily + 4 weekly. Test a restore quarterly:
  `mongorestore --archive --gzip --drop` into a scratch instance.
- **Atlas:** enable Cloud Backup snapshots on a paid tier, or run
  the same `mongodump` against the Atlas URI from any machine.
- The frontend/backend are stateless — redeploying the containers
  from git + `.env.prod` rebuilds them; only MongoDB and
  `.env.prod` need protecting. Keep an encrypted copy of
  `.env.prod` in your password manager.

## 12. Updates & rollback

```bash
git pull
docker compose -f compose.prod.yaml --env-file .env.prod up -d --build
```
CI (`.github/workflows/ci.yml`) runs tests + builds on every push —
only deploy green commits. Rollback = check out the previous commit
and re-run the same command; database migrations are additive
(indexes), so older binaries run against the newer database.

## 13. Go-live order of operations

1. Buy domain (§1) → create DNS A records.
2. Provision VPS (§2), install Docker + Caddy.
3. Clone repo, write `.env.prod` (§3), generate Mongo keyfile (§4).
4. Cloudinary account + keys (§8).
5. First deploy with Stripe **test** keys; Caddy TLS up (§4–§5).
6. Seed admin (§6); add real categories/products.
7. Full smoke test with test card (§10).
8. Stripe activation; swap to **live** keys + register the **live**
   webhook (§9); rebuild frontend; restart backend.
9. Re-run the §10 checklist quickly (one small real order you
   refund yourself is the classic final proof).
10. Turn on backups (§11) and confirm the first archive exists.
11. Announce.
