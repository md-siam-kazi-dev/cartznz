# CJ Dropshipping Integration (v1)

Cartznz is a custom store (Next.js + Rust/Axum + MongoDB), so CJ's
one-click push — which only targets Shopify/WooCommerce-type stores —
does not apply. This integration talks to **CJ's official API 2.0**
(`https://developers.cjdropshipping.com/api2.0/v1/`) from the Rust
backend. The browser never talks to CJ: the admin UI calls Next.js
Server Actions, which call the backend's `/admin/cj/*` endpoints
(the store's usual BFF pattern).

## Connecting CJ (no env vars)

There is deliberately **no CJ environment variable**. An admin
connects CJ from the admin UI:

1. In CJ: My CJ → Authorization → API → Add API (type "API Key") and
   copy the key.
2. In Cartznz admin: **Catalog → CJ Import**, paste the key into the
   "CJ connection" card, Save.

Key handling:

- The key is stored **server-side in MongoDB** (settings collection,
  document `key = "cj"`), **encrypted at rest** with AES-256-GCM.
  The encryption key is derived as SHA-256 of the existing
  `JWT_ACCESS_SECRET`, so no new secret env var exists and the
  database never holds the raw key.
- No endpoint ever returns the full key. `GET /admin/cj/settings`
  returns only `{ configured, masked }` where `masked` is `••••` +
  the last 4 characters.
- Saving a new key or removing it writes an audit-log entry
  (`cj.key_updated` / `cj.key_removed`, containing only the
  configured true/false transition — never key material) and
  **invalidates the cached CJ access/refresh tokens**, so the next
  CJ call re-authenticates with the current key.
- Rotating `JWT_ACCESS_SECRET` makes a stored key undecryptable;
  the fix is simply to re-enter the CJ key on the CJ Import page
  (PUT overwrites unconditionally).
- When no key is stored, the catalog endpoints answer
  **501 `CJ_NOT_CONFIGURED`** — the same pattern as Google sign-in
  (`GOOGLE_AUTH_NOT_CONFIGURED`). The rest of the store is unaffected.

## Token cache and throttling

- The backend exchanges the API key for tokens via
  `POST /authentication/getAccessToken` and sends the access token as
  the `CJ-Access-Token` header. The token pair is cached on the same
  credentials document, refreshed via
  `POST /authentication/refreshAccessToken` when the access token is
  near expiry, and re-exchanged once if CJ answers 401.
- CJ's basic-account limits are ~1 request/second plus a daily
  points budget (search costs the most). The client serializes all
  CJ calls through a mutex with a 1-second minimum interval, and
  sync is always batched — nothing calls CJ per page view.

## Endpoints (all admin-only)

| Endpoint | Purpose |
| --- | --- |
| `GET /api/v1/admin/cj/settings` | `{ configured, masked }` |
| `PUT /api/v1/admin/cj/settings` | Save/replace the API key (clears cached tokens, audited) |
| `DELETE /api/v1/admin/cj/settings` | Remove key + cached tokens (audited) |
| `GET /api/v1/admin/cj/search?q=&page=&size=` | Normalized CJ search results (cost, your price, stock, imported state) |
| `GET /api/v1/admin/cj/products/:cj_pid` | Normalized preview incl. variants with per-variant prices |
| `POST /api/v1/admin/cj/import` `{ cj_product_id, category_id }` | Import as a **draft** (201); 409 if already imported |
| `POST /api/v1/admin/cj/products/:id/sync` | Re-sync one imported product |
| `POST /api/v1/admin/cj/sync-all` | Batched sync of all imported products, per-product results |

Raw CJ payloads are never forwarded to the frontend; responses are
normalized DTOs only.

## Pricing rule

**Selling price = CJ cost + 50%** — `round(cost_cents × 1.5)`,
half-up, computed in integer cents. CJ prices arrive as USD decimal
strings and are parsed to cents with exact string arithmetic (no
floats). The rule applies to the product price and to every variant
price, at import and at every sync while the product's
`cj_auto_price` is on (default). Turning `cj_auto_price` off freezes
the price; stock and cost still sync.

## Import mapping

- Product: name, description, images (in CJ order), SKU, category
  chosen by the admin, status **draft** (the admin reviews and
  publishes like any product). Slug is made unique; SKUs that
  collide with existing products get a `CJ-` prefix (then a numeric
  suffix).
- Variants: CJ variant id (`vid`), SKU, name/attributes parsed from
  the variant key, per-variant price at +50%, inventory from CJ
  stock (the stock endpoint wins over the variant payload).
- Linkage fields stored on the product: `cjProductId`,
  `cjCostCents`, `cjLastSyncedAt`, `cjAutoPrice`; on each variant:
  `cjVariantId`, `cjCostCents`. A unique sparse index on
  `cjProductId` makes duplicate imports impossible at the database
  level too; the service also checks first and answers 409 with the
  existing product id. Existing (non-CJ) products are untouched —
  all CJ fields are optional with serde defaults.

## Sync behavior

- Manual per product (`.../sync`) or batched (`.../sync-all`, the
  endpoint a future scheduler/cron can call — no cron is wired in
  v1).
- Sync refreshes variant inventory from CJ stock (never below the
  reserved quantity), refreshes CJ costs, rewrites prices at +50%
  when `cj_auto_price` is on, and stamps `cjLastSyncedAt`.
- If CJ no longer has the product, sync returns a clear 404 error
  and changes nothing: **v1 never auto-deletes or auto-archives.**

## Freight warning

CJ's product price **excludes shipping**. Freight is charged per
destination by CJ at order time, so the +50% markup is expected to
absorb average freight — and the store's own shipping settings
(flat rate / free-shipping threshold in Store Settings) still apply
to the customer at checkout. Review both before pricing real
products; per-destination freight calculation is not in v1.

## Order fulfillment (Batch B, built)

Admin-triggered from the order detail page's CJ fulfillment panel:
freight quotes (`POST /logistic/freightCalculate`), create the CJ
order (`POST /shopping/order/createOrderV3`, sandbox flag optional),
confirm + pay from the CJ balance (two-step admin confirm — paying
spends real CJ funds), status sync that writes CJ tracking back
onto the order, and cancel for unpaid CJ orders. Records live in
the `cj_fulfillments` collection. Still not built: automatic
fulfillment when a Stripe payment succeeds, CJ webhooks
(Batch C), freight quotes at checkout, auto-archive of
discontinued products.
