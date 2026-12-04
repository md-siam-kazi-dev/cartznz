# DATABASE.md — Cartznz

**Project:** Cartznz E-commerce Platform  
**Database:** MongoDB  
**Backend:** Rust  
**Frontend:** Next.js  
**Authentication:** Custom JWT Authentication  
**Architecture:** Single-vendor e-commerce  
**Document Version:** 1.1

> **Scope (updated 2026-12-04):** Cartznz is a **global** store. All prices are in **USD only**, and all payments are processed through **Stripe only** — no cash on delivery and no local/regional payment methods.


---

# 1. Database Overview

## 1.1 Purpose

This document defines the database architecture, collections, document structures, relationships, validation rules, indexes, and data management policies for Cartznz.

The database must support:

- Customer registration and authentication.
- Admin authentication and authorization.
- Product and category management.
- Product variants and inventory.
- Shopping carts and wishlists.
- Order creation and management.
- Payment tracking.
- Customer reviews and admin responses.
- Discounts and coupon management.
- Shipping addresses.
- Sales analytics.
- Notifications.
- Audit logs.

## 1.2 Database Architecture

Use MongoDB as the primary database.

Recommended database name:

`cartznz`

Recommended connection architecture:

```text
Cartznz Application
       |
       v
Rust Backend API
       |
       v
MongoDB Driver
       |
       v
MongoDB Database
       |
       +-- users
       +-- categories
       +-- products
       +-- carts
       +-- wishlists
       +-- orders
       +-- payments
       +-- reviews
       +-- coupons
       +-- notifications
       +-- refresh_tokens
       +-- audit_logs
       +-- settings
```

## 1.3 Core Database Principles

Follow these principles throughout development:

1. Use MongoDB `ObjectId` for primary document identifiers.
2. Use UTC timestamps for all date fields.
3. Store monetary values as integers, never floating-point numbers.
4. Store product and order references as `ObjectId`.
5. Embed small, bounded data that is usually retrieved together.
6. Reference large or independently managed documents.
7. Validate all input in the Rust backend.
8. Never trust prices, discounts, totals, or roles received from the frontend.
9. Use database indexes for frequently queried fields.
10. Preserve historical order information even when products change or are deleted.

---

# 2. Naming Conventions

| Item | Convention | Example |
|---|---|---|
| Database | lowercase | `cartznz` |
| Collections | plural snake_case | `refresh_tokens` |
| Fields | camelCase | `createdAt` |
| Rust structs | PascalCase | `Product` |
| Rust variables | snake_case | `product_id` |
| Environment variables | uppercase | `MONGODB_URI` |
| Primary identifier | ObjectId | `_id` |
| Foreign identifier | ObjectId | `userId` |

Use consistent naming throughout the backend.

---

# 3. Data Types and Standards

## 3.1 ObjectId

Every primary document must have MongoDB's `_id` field.

Example:

```json
{
  "_id": {
    "$oid": "665f1c2a8a1b4e5d6f7a1234"
  }
}
```

In Rust, use the MongoDB BSON `ObjectId` type.

## 3.2 Monetary Values

Never use floating-point numbers for money.

For USD, store amounts in cents.

Example:

```json
{
  "price": 150000,
  "currency": "USD"
}
```

This represents $1,500.00.

Recommended money representation:

| Field | Type | Example |
|---|---|---:|
| price | Int64 | 150000 |
| compareAtPrice | Int64 | 180000 |
| discountAmount | Int64 | 10000 |
| shippingCost | Int64 | 6000 |
| totalAmount | Int64 | 146000 |

All monetary values must use the same currency and smallest-unit convention.

Cartznz is USD-only: every monetary value is in USD cents, and `currency` is always `"USD"`.

## 3.3 Timestamps

Use BSON DateTime and store timestamps in UTC.

Standard fields:

```json
{
  "createdAt": "UTC datetime",
  "updatedAt": "UTC datetime"
}
```

Do not store timestamps as formatted strings.

## 3.4 Status Values

Use predefined enum values in Rust.

Avoid inconsistent values such as:

- `completed`
- `Complete`
- `complete_order`

Choose one canonical value and use it everywhere.

---

# 4. Database Collections

The following collections form the initial Cartznz database.

| Collection | Purpose |
|---|---|
| `users` | Customer and administrator accounts |
| `categories` | Product categories |
| `products` | Product information |
| `carts` | Active shopping carts |
| `wishlists` | Saved products |
| `orders` | Customer orders |
| `payments` | Payment transactions |
| `reviews` | Product reviews and responses |
| `coupons` | Discount codes |
| `addresses` | Customer shipping addresses |
| `refresh_tokens` | Authentication session management |
| `notifications` | Customer notifications |
| `audit_logs` | Important administrative activities |
| `settings` | Store configuration |

---

# 5. Users Collection

Collection: `users`

Stores customer and administrator account information.

## 5.1 Schema

```json
{
  "_id": "ObjectId",
  "name": "Siam",
  "email": "customer@example.com",
  "phone": "+15551234567",
  "passwordHash": "argon2id_hash",
  "role": "customer",
  "avatar": null,
  "isEmailVerified": false,
  "isPhoneVerified": false,
  "isActive": true,
  "lastLoginAt": null,
  "createdAt": "UTC datetime",
  "updatedAt": "UTC datetime"
}
```

## 5.2 Field Definitions

| Field | Type | Required | Description |
|---|---|---|---|
| `_id` | ObjectId | Yes | Unique user identifier |
| `name` | String | Yes | Full name |
| `email` | String | Yes | Unique normalized email |
| `phone` | String | No | Phone number |
| `passwordHash` | String | Yes | Secure password hash |
| `role` | String | Yes | `customer` or `admin` |
| `avatar` | String/null | No | Profile image URL |
| `isEmailVerified` | Boolean | Yes | Email verification |
| `isPhoneVerified` | Boolean | Yes | Phone verification |
| `isActive` | Boolean | Yes | Account status |
| `lastLoginAt` | Date/null | No | Last login |
| `createdAt` | Date | Yes | Creation time |
| `updatedAt` | Date | Yes | Last update |

## 5.3 Role Management

Supported roles:

```text
customer
admin
```

The application must enforce role-based authorization on the backend.

Do not rely on frontend route protection alone.

For the initial single-vendor architecture, one or more administrators can manage the store.

## 5.4 Security Requirements

- Hash passwords using Argon2id.
- Never store plaintext passwords.
- Never return `passwordHash` from API responses.
- Normalize email addresses before storage.
- Enforce unique email addresses.
- Apply login rate limiting.
- Use secure authentication cookies.
- Avoid allowing users to update their own role.
- Protect administrator accounts with stronger authentication controls where possible.

---

# 6. Categories Collection

Collection: `categories`

Stores product categories.

## 6.1 Schema

```json
{
  "_id": "ObjectId",
  "name": "Electronics",
  "slug": "electronics",
  "description": "Electronic products and accessories",
  "image": "https://cdn.example.com/electronics.webp",
  "parentId": null,
  "isActive": true,
  "sortOrder": 1,
  "createdAt": "UTC datetime",
  "updatedAt": "UTC datetime"
}
```

## 6.2 Field Definitions

| Field | Type | Description |
|---|---|---|
| `_id` | ObjectId | Category identifier |
| `name` | String | Category name |
| `slug` | String | URL-friendly unique identifier |
| `description` | String | Category description |
| `image` | String/null | Category image |
| `parentId` | ObjectId/null | Parent category |
| `isActive` | Boolean | Visibility status |
| `sortOrder` | Int32 | Display order |
| `createdAt` | Date | Creation time |
| `updatedAt` | Date | Last update |

## 6.3 Category Rules

- Category names must not be empty.
- Slugs must be unique.
- Inactive categories should not appear in public category listings.
- Prevent deleting a category while products depend on it, unless those products are reassigned.
- Support nested categories through `parentId`.
- Prevent circular parent-child relationships.

Example hierarchy:

```text
Electronics
    |
    +-- Smartphones
    |
    +-- Laptops
    |
    +-- Accessories

Fashion
    |
    +-- Men's Clothing
    |
    +-- Women's Clothing
```

---

# 7. Products Collection

Collection: `products`

Stores all products available in the Cartznz store.

## 7.1 Schema

```json
{
  "_id": "ObjectId",
  "name": "Wireless Headphones",
  "slug": "wireless-headphones",
  "description": "Premium wireless headphones",
  "shortDescription": "High-quality Bluetooth headphones",

  "categoryId": "ObjectId",

  "sku": "CART-HEAD-001",

  "images": [
    {
      "url": "https://cdn.example.com/headphone-1.webp",
      "alt": "Wireless headphones front view",
      "isPrimary": true,
      "sortOrder": 1
    }
  ],

  "price": 250000,
  "compareAtPrice": 300000,
  "currency": "USD",

  "hasVariants": false,

  "variants": [],

  "inventory": {
    "quantity": 50,
    "reserved": 0,
    "trackInventory": true,
    "lowStockThreshold": 5
  },

  "attributes": {
    "brand": "Example Brand",
    "color": "Black",
    "material": "Plastic"
  },

  "tags": [
    "headphones",
    "wireless",
    "audio"
  ],

  "status": "active",
  "isFeatured": true,

  "seo": {
    "title": "Wireless Headphones",
    "description": "Buy wireless headphones online",
    "keywords": [
      "wireless headphones",
      "bluetooth headphones"
    ]
  },

  "rating": {
    "average": 0,
    "count": 0
  },

  "createdAt": "UTC datetime",
  "updatedAt": "UTC datetime"
}
```

## 7.2 Product Fields

| Field | Type | Description |
|---|---|---|
| `_id` | ObjectId | Product ID |
| `name` | String | Product name |
| `slug` | String | Unique URL slug |
| `description` | String | Full description |
| `shortDescription` | String | Short summary |
| `categoryId` | ObjectId | Category reference |
| `sku` | String | Product SKU |
| `images` | Array | Product images |
| `price` | Int64 | Price in cents (USD) |
| `compareAtPrice` | Int64/null | Original/reference price |
| `currency` | String | Currency code |
| `hasVariants` | Boolean | Variant availability |
| `variants` | Array | Product variants |
| `inventory` | Object | Inventory data |
| `attributes` | Object | Product attributes |
| `tags` | Array | Search tags |
| `status` | String | Product status |
| `isFeatured` | Boolean | Featured product |
| `seo` | Object | SEO metadata |
| `rating` | Object | Rating summary |
| `createdAt` | Date | Creation time |
| `updatedAt` | Date | Last update |

## 7.3 Product Status

Supported values:

```text
draft
active
archived
```

Rules:

- `draft`: Visible only to authorized administrators.
- `active`: Available in the public store if in stock or otherwise purchasable.
- `archived`: Not available for new purchases.

Do not physically delete products that are referenced by historical orders unless there is a compelling data-retention reason.

## 7.4 Product Variants

For products with different sizes, colors, or configurations, use variants.

Example:

```json
{
  "hasVariants": true,
  "variants": [
    {
      "_id": "ObjectId",
      "sku": "SHIRT-BLK-M",
      "name": "Black / Medium",
      "attributes": {
        "color": "Black",
        "size": "M"
      },
      "price": 120000,
      "compareAtPrice": 150000,
      "inventory": {
        "quantity": 20,
        "reserved": 0,
        "trackInventory": true,
        "lowStockThreshold": 3
      },
      "isActive": true
    },
    {
      "_id": "ObjectId",
      "sku": "SHIRT-BLK-L",
      "name": "Black / Large",
      "attributes": {
        "color": "Black",
        "size": "L"
      },
      "price": 120000,
      "compareAtPrice": 150000,
      "inventory": {
        "quantity": 15,
        "reserved": 0,
        "trackInventory": true,
        "lowStockThreshold": 3
      },
      "isActive": true
    }
  ]
}
```

Each variant must have a unique SKU.

The backend must validate variant availability and price before adding a product to the cart or creating an order.

## 7.5 Inventory Rules

Available stock:

```text
availableQuantity = quantity - reserved
```

Rules:

- Inventory must never become negative.
- Reserved inventory must never exceed physical inventory.
- Stock changes must be performed atomically.
- Inventory updates must be recorded through an inventory transaction or audit mechanism.
- Product and variant inventory must be handled consistently.
- Products with `trackInventory: false` do not use stock-based purchase restrictions.

For better traceability, introduce an `inventory_movements` collection when implementing stock adjustments, returns, and restocking.

---

# 8. Carts Collection

Collection: `carts`

Stores each customer's active shopping cart.

## 8.1 Schema

```json
{
  "_id": "ObjectId",
  "userId": "ObjectId",

  "items": [
    {
      "productId": "ObjectId",
      "variantId": null,
      "quantity": 2,
      "addedAt": "UTC datetime"
    }
  ],

  "couponCode": null,

  "createdAt": "UTC datetime",
  "updatedAt": "UTC datetime"
}
```

## 8.2 Cart Rules

- One active cart per authenticated user.
- Each cart item references an existing product.
- Quantity must be a positive integer.
- Variant IDs must belong to the referenced product.
- Validate stock before checkout.
- Recalculate prices from the database when displaying or checking out.
- Do not store the frontend's calculated total as an authoritative value.

Cart totals should be calculated dynamically.

Example:

```text
subtotal = sum(item.price * item.quantity)

discount = calculate_coupon_discount(subtotal)

total = subtotal - discount + shipping_cost
```

The actual calculation must use integer monetary values and backend-validated prices.

---

# 9. Wishlists Collection

Collection: `wishlists`

Stores products customers want to save.

## 9.1 Schema

```json
{
  "_id": "ObjectId",
  "userId": "ObjectId",
  "productIds": [
    "ObjectId"
  ],
  "createdAt": "UTC datetime",
  "updatedAt": "UTC datetime"
}
```

## 9.2 Rules

- One wishlist per user.
- Prevent duplicate product IDs.
- Remove references to products that are permanently deleted.
- Wishlist contents must not directly reserve inventory.

---

# 10. Addresses Collection

Collection: `addresses`

Stores customer delivery addresses.

## 10.1 Schema

```json
{
  "_id": "ObjectId",
  "userId": "ObjectId",

  "fullName": "Customer Name",
  "phone": "+15551234567",

  "addressLine1": "1200 Congress Ave",
  "addressLine2": null,

  "city": "Austin",
  "state": "TX",
  "postalCode": "78701",
  "country": "US",

  "label": "Home",
  "isDefault": true,

  "createdAt": "UTC datetime",
  "updatedAt": "UTC datetime"
}
```

## 10.2 Rules

- Every address belongs to one user.
- A user can have multiple addresses.
- A user should have at most one default address.
- Validate required delivery information.
- Never trust an address ID without checking ownership.

---

# 11. Orders Collection

Collection: `orders`

This is one of the most important collections in Cartznz.

Orders must preserve the product, price, customer, and delivery information as it existed when the order was placed.

Never depend exclusively on the current product document to reconstruct an old order.

## 11.1 Schema

```json
{
  "_id": "ObjectId",

  "orderNumber": "CZ-20261203-000001",

  "userId": "ObjectId",

  "items": [
    {
      "productId": "ObjectId",
      "variantId": null,

      "name": "Wireless Headphones",
      "sku": "CART-HEAD-001",

      "image": "https://cdn.example.com/headphone.webp",

      "variantName": null,

      "unitPrice": 250000,
      "quantity": 2,
      "lineTotal": 500000
    }
  ],

  "pricing": {
    "subtotal": 500000,
    "discount": 50000,
    "shippingCost": 6000,
    "tax": 0,
    "total": 456000,
    "currency": "USD"
  },

  "coupon": {
    "code": "WELCOME10",
    "discountAmount": 50000
  },

  "shippingAddress": {
    "fullName": "Customer Name",
    "phone": "+15551234567",
    "addressLine1": "1200 Congress Ave",
    "addressLine2": null,
    "city": "Austin",
    "state": "TX",
    "postalCode": "78701",
    "country": "US"
  },

  "paymentMethod": "stripe_card",

  "paymentStatus": "pending",

  "orderStatus": "pending",

  "shipping": {
    "provider": null,
    "trackingNumber": null,
    "trackingUrl": null,
    "shippedAt": null,
    "deliveredAt": null
  },

  "customerNote": null,

  "adminNote": null,

  "statusHistory": [
    {
      "status": "pending",
      "changedBy": "ObjectId",
      "note": "Order created",
      "createdAt": "UTC datetime"
    }
  ],

  "createdAt": "UTC datetime",
  "updatedAt": "UTC datetime"
}
```

## 11.2 Order Status

Supported order statuses:

```text
pending
confirmed
processing
shipped
delivered
cancelled
returned
```

Recommended transition flow:

```text
pending
   |
   v
confirmed
   |
   v
processing
   |
   v
shipped
   |
   v
delivered
```

Cancellation may be allowed before fulfillment, subject to store policy.

Returns should be handled through an explicit return workflow rather than treating every delivered order as freely cancellable.

## 11.3 Payment Status

```text
pending
paid
failed
refunded
partially_refunded
```

Payment status and order status must remain separate.

Example:

```text
Order status: shipped
Payment status: paid
```

## 11.4 Order Creation Rules

When a customer creates an order:

1. Authenticate the customer.
2. Validate all product IDs.
3. Validate variant IDs.
4. Retrieve current prices from MongoDB.
5. Validate stock.
6. Validate coupon eligibility.
7. Validate shipping information.
8. Calculate all totals on the backend.
9. Create an order with immutable item and address snapshots.
10. Create the corresponding payment record if applicable.
11. Reserve or decrement inventory according to the inventory strategy.
12. Clear the purchased items from the cart only after successful order creation.

Use MongoDB transactions for operations that require atomic consistency across multiple documents.

For payment workflows, do not hold a database transaction open while waiting for an external payment provider.

## 11.5 Order Number

Generate a unique human-readable order number.

Example:

```text
CZ-20261203-000001
```

Requirements:

- Unique across all orders.
- Generated on the backend.
- Protected by a unique index.
- Do not depend on a timestamp alone for uniqueness.

Use an atomic counter or a collision-safe generation mechanism.

---

# 12. Payments Collection

Collection: `payments`

Stores payment attempts and payment provider information.

## 12.1 Schema

```json
{
  "_id": "ObjectId",

  "orderId": "ObjectId",
  "userId": "ObjectId",

  "paymentMethod": "stripe_card",

  "provider": "stripe",

  "providerTransactionId": "pi_...",

  "amount": 456000,
  "currency": "USD",

  "status": "pending",

  "providerResponse": null,

  "paidAt": null,

  "createdAt": "UTC datetime",
  "updatedAt": "UTC datetime"
}
```

## 12.2 Payment Methods

Cartznz accepts payments through Stripe only.

Supported payment method values:

```text
stripe_card
stripe_apple_pay
stripe_google_pay
```

`provider` is always `stripe`, and `providerTransactionId` stores the Stripe Payment Intent ID (`pi_...`). A payment is only marked `paid` after Stripe's webhook confirms it server-side.

## 12.3 Payment Security

- Never store card numbers or CVV.
- Never trust frontend payment success messages.
- Verify payment status using the provider's server-side verification mechanism.
- Validate webhook signatures where supported.
- Make webhook processing idempotent.
- Prevent duplicate payment confirmation.
- Match provider transaction IDs to the expected order and amount.
- Store only necessary provider metadata.
- Never expose sensitive provider credentials.

A payment record must not be marked `paid` solely because the customer was redirected to a success page.

---

# 13. Reviews Collection

Collection: `reviews`

Stores customer product reviews and administrator responses.

## 13.1 Schema

```json
{
  "_id": "ObjectId",

  "productId": "ObjectId",
  "userId": "ObjectId",
  "orderId": "ObjectId",

  "rating": 5,

  "title": "Excellent Product",
  "comment": "Very good quality and fast delivery.",

  "images": [],

  "isVerifiedPurchase": true,
  "isApproved": true,

  "adminResponse": {
    "message": "Thank you for your feedback!",
    "respondedBy": "ObjectId",
    "respondedAt": "UTC datetime"
  },

  "createdAt": "UTC datetime",
  "updatedAt": "UTC datetime"
}
```

## 13.2 Review Rules

- Rating must be between 1 and 5.
- Only authenticated users can submit reviews.
- Require a valid product reference.
- Prefer verified-purchase reviews.
- Define whether one user can review a product once or once per completed order.
- Admin responses must be stored separately from customer comments.
- Support review moderation.
- Prevent customers from modifying administrator responses.

## 13.3 Product Rating Summary

Maintain a summary in the product document:

```json
{
  "rating": {
    "average": 4.5,
    "count": 20
  }
}
```

Update this summary consistently when a review is approved, removed, or changed.

---

# 14. Coupons Collection

Collection: `coupons`

Stores promotional discount codes.

## 14.1 Schema

```json
{
  "_id": "ObjectId",

  "code": "WELCOME10",

  "description": "Welcome discount",

  "discountType": "percentage",

  "discountValue": 10,

  "minimumOrderAmount": 100000,

  "maximumDiscountAmount": 50000,

  "usageLimit": 100,

  "usedCount": 0,

  "perUserLimit": 1,

  "startsAt": "UTC datetime",
  "expiresAt": "UTC datetime",

  "isActive": true,

  "createdAt": "UTC datetime",
  "updatedAt": "UTC datetime"
}
```

## 14.2 Discount Types

```text
percentage
fixed
```

## 14.3 Coupon Validation

Before applying a coupon, validate:

1. Coupon exists.
2. Coupon is active.
3. Current time is within the validity period.
4. Minimum order amount is satisfied.
5. Global usage limit is not exceeded.
6. User usage limit is not exceeded.
7. Discount does not exceed the order subtotal.
8. Percentage discount respects the maximum discount amount.

Coupon usage must be updated atomically to prevent concurrent requests from exceeding limits.

For accurate per-user usage enforcement, consider a separate `coupon_redemptions` collection.

---

# 15. Refresh Tokens Collection

Collection: `refresh_tokens`

Stores authentication session and refresh token metadata.

Do not store raw refresh tokens.

## 15.1 Schema

```json
{
  "_id": "ObjectId",

  "userId": "ObjectId",

  "tokenHash": "sha256_hash_of_refresh_token",

  "familyId": "ObjectId",

  "expiresAt": "UTC datetime",

  "revokedAt": null,

  "replacedByTokenId": null,

  "userAgent": "Browser information",

  "ipAddress": null,

  "createdAt": "UTC datetime"
}
```

## 15.2 Authentication Strategy

Use:

- Short-lived access JWT.
- Rotating refresh tokens.
- Secure, HttpOnly cookies.
- Token revocation.
- Refresh token reuse detection.

Recommended JWT claims:

```json
{
  "sub": "user_object_id",
  "role": "customer",
  "iat": 0,
  "exp": 0,
  "jti": "unique_token_id"
}
```

The backend must validate:

- Signature.
- Expiration.
- Issuer.
- Audience.
- Subject.
- Allowed algorithm.
- Required claims.

Never trust a role claim without considering account status and the application's authorization rules.

## 15.3 Token Expiration

Suggested starting values:

| Token | Lifetime |
|---|---|
| Access token | 15 minutes |
| Refresh token | 7–30 days |

Adjust according to the security and user-experience requirements.

---

# 16. Notifications Collection

Collection: `notifications`

Stores customer notifications.

## 16.1 Schema

```json
{
  "_id": "ObjectId",

  "userId": "ObjectId",

  "type": "order_status",

  "title": "Your order has shipped",

  "message": "Your order CZ-20261203-000001 is on its way.",

  "data": {
    "orderId": "ObjectId"
  },

  "isRead": false,

  "readAt": null,

  "createdAt": "UTC datetime"
}
```

## 16.2 Notification Types

```text
order_status
payment_success
payment_failed
promotion
review_response
system
```

Notifications should be scoped to the intended user.

---

# 17. Audit Logs Collection

Collection: `audit_logs`

Records important administrator actions.

## 17.1 Schema

```json
{
  "_id": "ObjectId",

  "actorId": "ObjectId",

  "action": "product.updated",

  "entityType": "product",

  "entityId": "ObjectId",

  "changes": {
    "price": {
      "old": 250000,
      "new": 220000
    }
  },

  "ipAddress": null,

  "userAgent": null,

  "createdAt": "UTC datetime"
}
```

## 17.2 Actions to Record

- Product created, updated, archived.
- Product price changed.
- Inventory adjusted.
- Order status changed.
- Payment manually reconciled.
- Coupon created or updated.
- Review approved or removed.
- Administrator account changes.
- Store settings changed.

Never record passwords, raw JWTs, refresh tokens, payment secrets, or other sensitive credentials in audit logs.

Audit logs should be append-only for normal application operations.

---

# 18. Settings Collection

Collection: `settings`

Stores store-wide configuration.

## 18.1 Schema

```json
{
  "_id": "ObjectId",

  "key": "store",

  "value": {
    "storeName": "Cartznz",
    "currency": "USD",
    "market": "Global",
    "supportEmail": "support@example.com",
    "supportPhone": null,

    "shipping": {
      "defaultShippingCost": 999,
      "freeShippingThreshold": 7500
    },

    "tax": {
      "enabled": false,
      "rate": 0
    }
  },

  "updatedBy": "ObjectId",

  "createdAt": "UTC datetime",
  "updatedAt": "UTC datetime"
}
```

Use separate setting documents for different configuration groups if the document becomes large.

Only administrators can modify store settings.

---

# 19. Optional Inventory Movements Collection

Collection: `inventory_movements`

Recommended for reliable inventory tracking.

## 19.1 Schema

```json
{
  "_id": "ObjectId",

  "productId": "ObjectId",
  "variantId": null,

  "type": "stock_in",

  "quantity": 20,

  "referenceType": "manual_adjustment",
  "referenceId": null,

  "note": "New inventory received",

  "createdBy": "ObjectId",

  "createdAt": "UTC datetime"
}
```

## 19.2 Movement Types

```text
stock_in
stock_out
reservation
reservation_release
sale
return
adjustment
```

Every inventory adjustment should have an auditable reason.

---

# 20. Optional Coupon Redemptions Collection

Collection: `coupon_redemptions`

Useful for enforcing coupon limits per customer.

## 20.1 Schema

```json
{
  "_id": "ObjectId",

  "couponId": "ObjectId",
  "userId": "ObjectId",
  "orderId": "ObjectId",

  "discountAmount": 50000,

  "createdAt": "UTC datetime"
}
```

Create a unique compound index on `couponId`, `userId`, and `orderId` where appropriate to prevent duplicate redemption records for an order.

---

# 21. Collection Relationships

MongoDB uses references and embedded documents together.

## 21.1 Relationship Overview

```text
users
  |
  +---- carts
  |
  +---- wishlists
  |
  +---- addresses
  |
  +---- orders
  |
  +---- reviews
  |
  +---- notifications
  |
  +---- refresh_tokens

categories
  |
  +---- products
           |
           +---- reviews
           |
           +---- inventory_movements

orders
  |
  +---- payments
  |
  +---- coupon_redemptions
```

## 21.2 Relationship Table

| Parent | Child | Relationship |
|---|---|---|
| User | Cart | One-to-one |
| User | Wishlist | One-to-one |
| User | Address | One-to-many |
| User | Order | One-to-many |
| User | Review | One-to-many |
| User | Notification | One-to-many |
| User | Refresh Token | One-to-many |
| Category | Product | One-to-many |
| Product | Review | One-to-many |
| Product | Inventory Movement | One-to-many |
| Order | Payment | One-to-many |
| Order | Coupon Redemption | One-to-zero/one |

A payment collection may contain multiple attempts for the same order. Design the payment workflow accordingly.

---

# 22. MongoDB Indexing Strategy

Indexes are essential for query performance and data integrity.

Create indexes during application initialization or through a dedicated database migration process.

## 22.1 Users Indexes

```javascript
db.users.createIndex(
  { email: 1 },
  { unique: true }
);

db.users.createIndex(
  { phone: 1 },
  {
    unique: true,
    partialFilterExpression: {
      phone: { $type: "string" }
    }
  }
);

db.users.createIndex(
  { role: 1, isActive: 1 }
);
```

## 22.2 Categories Indexes

```javascript
db.categories.createIndex(
  { slug: 1 },
  { unique: true }
);

db.categories.createIndex(
  { parentId: 1, isActive: 1, sortOrder: 1 }
);
```

## 22.3 Products Indexes

```javascript
db.products.createIndex(
  { slug: 1 },
  { unique: true }
);

db.products.createIndex(
  { sku: 1 },
  { unique: true }
);

db.products.createIndex(
  { categoryId: 1, status: 1 }
);

db.products.createIndex(
  { status: 1, isFeatured: 1 }
);

db.products.createIndex(
  { createdAt: -1 }
);

db.products.createIndex(
  { price: 1 }
);

db.products.createIndex(
  { "rating.average": -1 }
);

db.products.createIndex(
  { tags: 1 }
);
```

For variant SKUs, use a separate inventory/SKU collection or enforce uniqueness through an appropriate database design. A normal unique multikey index on an array of embedded variant SKUs does not reliably guarantee uniqueness between different array elements within the same product document.

## 22.4 Orders Indexes

```javascript
db.orders.createIndex(
  { orderNumber: 1 },
  { unique: true }
);

db.orders.createIndex(
  { userId: 1, createdAt: -1 }
);

db.orders.createIndex(
  { orderStatus: 1, createdAt: -1 }
);

db.orders.createIndex(
  { paymentStatus: 1 }
);
```

## 22.5 Payments Indexes

```javascript
db.payments.createIndex(
  { orderId: 1, createdAt: -1 }
);

db.payments.createIndex(
  { providerTransactionId: 1 },
  {
    unique: true,
    partialFilterExpression: {
      providerTransactionId: { $type: "string" }
    }
  }
);
```

## 22.6 Reviews Indexes

```javascript
db.reviews.createIndex(
  { productId: 1, isApproved: 1, createdAt: -1 }
);

db.reviews.createIndex(
  { userId: 1, createdAt: -1 }
);
```

If the policy allows only one review per customer per product, add a unique compound index on `{ productId: 1, userId: 1 }`. If reviews are allowed per completed order, use `{ productId: 1, userId: 1, orderId: 1 }` instead.

## 22.7 Other Indexes

```javascript
db.carts.createIndex(
  { userId: 1 },
  { unique: true }
);

db.wishlists.createIndex(
  { userId: 1 },
  { unique: true }
);

db.addresses.createIndex(
  { userId: 1, isDefault: 1 }
);

db.refresh_tokens.createIndex(
  { tokenHash: 1 },
  { unique: true }
);

db.refresh_tokens.createIndex(
  { expiresAt: 1 },
  { expireAfterSeconds: 0 }
);

db.notifications.createIndex(
  { userId: 1, isRead: 1, createdAt: -1 }
);

db.audit_logs.createIndex(
  { actorId: 1, createdAt: -1 }
);

db.inventory_movements.createIndex(
  { productId: 1, createdAt: -1 }
);
```

TTL indexes are suitable for expired refresh-token cleanup, but do not use them for data that must be retained for compliance or historical order records.

---

# 23. Database Validation

Use MongoDB collection validation for important structural constraints, in addition to Rust backend validation.

Example product validator:

```javascript
db.createCollection("products", {
  validator: {
    $jsonSchema: {
      bsonType: "object",
      required: [
        "name",
        "slug",
        "categoryId",
        "price",
        "status",
        "createdAt",
        "updatedAt"
      ],
      properties: {
        name: {
          bsonType: "string",
          minLength: 1
        },
        slug: {
          bsonType: "string",
          minLength: 1
        },
        categoryId: {
          bsonType: "objectId"
        },
        price: {
          bsonType: ["int", "long"],
          minimum: 0
        },
        status: {
          enum: ["draft", "active", "archived"]
        },
        createdAt: {
          bsonType: "date"
        },
        updatedAt: {
          bsonType: "date"
        }
      }
    }
  },
  validationLevel: "strict",
  validationAction: "error"
});
```

Apply similar validators to other collections.

Important: MongoDB validators enforce document structure, but complex business rules such as order totals, ownership, and stock availability must still be enforced by the backend.

---

# 24. Transactions and Data Consistency

MongoDB transactions require a replica set or a supported sharded cluster.

Use transactions when multiple related document changes must succeed or fail together.

Important transaction use cases:

- Order creation and inventory reservation.
- Payment confirmation and order payment status updates.
- Coupon redemption and usage counter updates.
- Inventory adjustment and movement logging.
- Review changes and rating-summary updates.

Example conceptual order workflow:

```text
START TRANSACTION
      |
      v
Validate product and stock
      |
      v
Reserve inventory
      |
      v
Create order
      |
      v
Create payment record
      |
      v
Record coupon redemption
      |
      v
COMMIT
```

If any required operation fails, abort the transaction.

Do not make external API calls inside an open database transaction.

For payment providers, use a separate idempotent payment-confirmation workflow.

---

# 25. Inventory Reservation Strategy

Cartznz should not permanently deduct inventory just because a customer adds an item to their cart.

Recommended strategy:

1. Adding an item to the cart does not reserve inventory.
2. At checkout, validate available inventory.
3. Reserve inventory atomically when the order is created.
4. Release the reservation if payment fails, expires, or the order is cancelled according to the payment policy.
5. Convert reserved inventory into sold inventory when the order reaches the appropriate committed state.
6. Restock returned items only after they are inspected and approved.

Example:

```text
Physical quantity: 20
Reserved quantity: 3
Available quantity: 17
```

Use conditional atomic updates so two concurrent checkout requests cannot reserve the same final units.

For orders awaiting online payment, define a reservation expiration policy and implement a background job to release expired reservations.

For Stripe orders, inventory is reserved while the Payment Intent is pending; it becomes committed when Stripe's webhook confirms payment, and the reservation is released if the payment fails, is cancelled, or expires.

---

# 26. Data Deletion and Retention

Use logical deletion where historical information must remain available.

Recommended policies:

| Collection | Deletion Policy |
|---|---|
| Users | Deactivate or anonymize when appropriate |
| Products | Archive |
| Categories | Deactivate or reassign |
| Orders | Preserve |
| Payments | Preserve |
| Reviews | Moderate or remove under policy |
| Carts | Can be cleared |
| Wishlists | Can be cleared |
| Notifications | Retain for a defined period |
| Refresh Tokens | Expire and delete |
| Audit Logs | Retain according to policy |

When a user requests account deletion, consider privacy obligations, legal retention requirements, and historical order records before deleting or anonymizing data.

---

# 27. Rust Backend Data Models

Use the official MongoDB Rust driver and BSON types.

Recommended dependencies:

```toml
[dependencies]
mongodb = "3"
bson = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
chrono = { version = "0.4", features = ["serde"] }
uuid = { version = "1", features = ["v4", "serde"] }
validator = { version = "0.20", features = ["derive"] }
```

Check current compatible crate versions before implementation and keep BSON/MongoDB dependency versions compatible.

## 27.1 Example Product Model

```rust
use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    #[serde(rename = "_id")]
    pub id: Option<ObjectId>,

    pub name: String,

    pub slug: String,

    pub description: String,

    pub category_id: ObjectId,

    pub sku: String,

    pub price: i64,

    pub compare_at_price: Option<i64>,

    pub currency: String,

    pub status: String,

    pub is_featured: bool,

    pub created_at: bson::DateTime,

    pub updated_at: bson::DateTime,
}
```

## 27.2 Example User Model

```rust
use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    #[serde(rename = "_id")]
    pub id: Option<ObjectId>,

    pub name: String,

    pub email: String,

    pub password_hash: String,

    pub role: String,

    pub is_active: bool,

    pub created_at: bson::DateTime,

    pub updated_at: bson::DateTime,
}
```

These are simplified examples. Production models should use enums, validation types, nested structs, and safe API response DTOs.

## 27.3 Rust Model Organization

```text
backend/
└── src/
    ├── models/
    │   ├── mod.rs
    │   ├── user.rs
    │   ├── product.rs
    │   ├── category.rs
    │   ├── cart.rs
    │   ├── order.rs
    │   ├── payment.rs
    │   ├── review.rs
    │   ├── coupon.rs
    │   ├── address.rs
    │   ├── notification.rs
    │   └── inventory.rs
    │
    ├── database/
    │   ├── mod.rs
    │   ├── connection.rs
    │   ├── indexes.rs
    │   └── validators.rs
```

---

# 28. API and Database Responsibility

The frontend must never directly access MongoDB.

All database operations must go through the Rust backend.

Recommended responsibilities:

| Operation | Backend Responsibility |
|---|---|
| Register | Validate input, hash password, create user |
| Login | Verify credentials and create session |
| Product listing | Filter, sort, paginate |
| Product creation | Validate admin permission and data |
| Cart update | Verify product, variant, and quantity |
| Checkout | Calculate totals and validate stock |
| Order creation | Create order and manage inventory |
| Payment callback | Verify provider and update payment |
| Review submission | Verify user and purchase rules |
| Coupon application | Validate eligibility and calculate discount |
| Analytics | Aggregate trusted database records |

---

# 29. Analytics and Reporting

Admin dashboard metrics should be calculated from authoritative order and payment records.

Recommended metrics:

- Total orders.
- Total revenue.
- Paid revenue.
- Pending orders.
- Cancelled orders.
- Average order value.
- Best-selling products.
- Low-stock products.
- Monthly revenue.
- Daily sales.
- Coupon usage.
- Customer growth.

Example MongoDB aggregation for paid revenue:

```javascript
db.orders.aggregate([
  {
    $match: {
      paymentStatus: "paid"
    }
  },
  {
    $group: {
      _id: null,
      totalRevenue: {
        $sum: "$pricing.total"
      },
      totalOrders: {
        $sum: 1
      }
    }
  }
]);
```

Define revenue reporting rules carefully.

For example:

- Exclude failed and unpaid orders from paid revenue.
- Decide how refunds affect net revenue.
- Avoid counting cancelled orders as sales.
- Use consistent reporting time zones.
- Distinguish gross sales from net revenue.

For frequently requested analytics, consider precomputed daily aggregates later. The original orders and payment records must remain the source of truth.

---

# 30. Search and Pagination

Product listings must support:

- Search by product name.
- Search by SKU.
- Category filtering.
- Price range filtering.
- Featured product filtering.
- Rating filtering.
- Sorting by price.
- Sorting by newest.
- Sorting by popularity.

Example query:

```javascript
db.products.find({
  status: "active",
  categoryId: ObjectId("665f1c2a8a1b4e5d6f7a1234"),
  price: {
    $gte: 100000,
    $lte: 500000
  }
})
.sort({
  createdAt: -1
})
.limit(20);
```

For simple pagination, use `limit` and `skip`.

For large datasets, prefer cursor-based pagination using a stable indexed field such as `createdAt` combined with `_id`.

For text search, start with MongoDB text indexes or a carefully designed search strategy. Consider Atlas Search if using MongoDB Atlas and more advanced search is needed.

---

# 31. Environment Variables

Store database credentials in environment variables.

Example `.env`:

```env
MONGODB_URI=mongodb://localhost:27017
MONGODB_DATABASE=cartznz

JWT_ACCESS_SECRET=replace_with_secure_random_secret
JWT_REFRESH_SECRET=replace_with_secure_random_secret

JWT_ACCESS_EXPIRES_IN=15m
JWT_REFRESH_EXPIRES_IN=7d
```

For production:

- Use MongoDB Atlas or a properly secured MongoDB deployment.
- Enable TLS.
- Use a dedicated database user with least-privilege permissions.
- Never commit `.env` files.
- Use strong, independently generated JWT secrets.
- Rotate secrets when necessary.
- Restrict database network access.
- Keep production and development credentials separate.

---

# 32. Database Migration and Initialization

Create a database initialization process.

Recommended structure:

```text
backend/
└── src/
    └── database/
        ├── connection.rs
        ├── indexes.rs
        ├── validators.rs
        └── seed.rs
```

Initialization should:

1. Connect to MongoDB.
2. Verify database connectivity.
3. Create required collections.
4. Apply validators.
5. Create indexes.
6. Run safe, versioned data migrations.
7. Optionally create development seed data.

Do not create a production administrator with a hardcoded password.

Use a secure one-time setup process or an environment-based bootstrap mechanism.

Database schema changes must be version-controlled and repeatable.

---

# 33. Backup and Recovery

Production database backups are mandatory.

Recommended policies:

- Automated scheduled backups.
- Point-in-time recovery where supported.
- Regular backup restoration tests.
- Encrypted backup storage.
- Restricted backup access.
- Separate production and development databases.

Suggested starting backup schedule:

| Environment | Backup |
|---|---|
| Development | Optional |
| Staging | Before major changes |
| Production | Daily or provider-supported continuous backups |

Do not assume a backup is valid until a restoration test has succeeded.

---

# 34. Performance and Scalability

Follow these guidelines:

1. Add indexes based on actual query patterns.
2. Avoid unbounded arrays inside documents.
3. Use pagination for large result sets.
4. Avoid unnecessary `$lookup` operations.
5. Use projections to retrieve only required fields.
6. Use aggregation for reporting rather than loading all records into Rust.
7. Cache suitable public catalog data when necessary.
8. Keep order snapshots self-contained.
9. Monitor slow queries and index usage.
10. Avoid excessive database round trips.

For large product catalogs, evaluate a dedicated search engine if MongoDB's search capabilities are insufficient.

---

# 35. Data Integrity Checklist

Before considering the database implementation complete, verify:

- [ ] Every collection has a defined schema.
- [ ] Every document has a unique `_id`.
- [ ] Emails are normalized and unique.
- [ ] Product slugs are unique.
- [ ] Product SKUs are unique.
- [ ] Variant SKU uniqueness is enforced.
- [ ] Prices use integer monetary units.
- [ ] All timestamps use UTC.
- [ ] User ownership is validated.
- [ ] Admin permissions are checked server-side.
- [ ] Orders preserve product snapshots.
- [ ] Orders preserve delivery address snapshots.
- [ ] Order numbers are unique.
- [ ] Stock cannot become negative.
- [ ] Coupon usage is concurrency-safe.
- [ ] Payment verification is server-side.
- [ ] Webhooks are idempotent.
- [ ] Refresh tokens are stored as hashes.
- [ ] Sensitive information is never exposed through API responses.
- [ ] Important database operations use transactions where appropriate.
- [ ] Required indexes are created.
- [ ] Backup and recovery procedures are documented.

---

# 36. AI Coding Agent Instructions

Any AI coding agent working on Cartznz must follow these rules.

## Database Implementation Rules

1. Read this `DATABASE.md` before implementing database features.
2. Use MongoDB as the primary database.
3. Use the official Rust MongoDB driver.
4. Keep database access inside the backend.
5. Use BSON `ObjectId` for identifiers.
6. Use strongly typed Rust models.
7. Use `serde` for serialization and deserialization.
8. Use backend validation for every user-controlled input.
9. Implement database indexes.
10. Never expose password hashes or refresh token hashes.
11. Never trust frontend prices or order totals.
12. Preserve order snapshots.
13. Use transactions for multi-document consistency.
14. Implement safe payment webhook handling.
15. Never silently delete historical orders.
16. Keep database operations separate from HTTP handlers.
17. Use reusable repository and service layers.
18. Write tests for critical inventory, payment, coupon, and order operations.

## Important Architecture Rule

Use this separation:

```text
HTTP Handler
     |
     v
Service Layer
     |
     v
Repository Layer
     |
     v
MongoDB
```

- **Handler:** Handles HTTP requests and responses.
- **Service:** Implements business rules.
- **Repository:** Executes database operations.
- **Model:** Defines database document structures.
- **DTO:** Defines API input and output structures.

Do not put complex business logic directly inside route handlers.

## Implementation Priority

Build the database in this order:

**Phase 1 — Foundation**
- MongoDB connection.
- User model.
- Authentication session storage.
- Categories.
- Products.
- Database indexes.

**Phase 2 — Shopping**
- Carts.
- Wishlists.
- Addresses.
- Inventory management.

**Phase 3 — Orders and Payments**
- Orders.
- Payment records.
- Order status history.
- Inventory reservations.
- Coupon redemption.

**Phase 4 — Customer Experience**
- Reviews.
- Admin responses.
- Notifications.

**Phase 5 — Administration**
- Audit logs.
- Store settings.
- Analytics.
- Reporting.

---

# 37. Final Architecture Decision

The Cartznz database should use a hybrid MongoDB modeling approach:

- **References:** Users, categories, products, orders, and payments.
- **Embedded documents:** Product images, variants, order items, shipping snapshots, pricing breakdowns, and status history.
- **Dedicated collections:** Authentication sessions, notifications, audit logs, inventory movements, and coupon redemptions.

This architecture provides a practical foundation for a secure, maintainable, and scalable single-vendor e-commerce platform.

**Source of truth:** MongoDB documents managed exclusively by the Rust backend.

**Important:** This document defines the intended database design. It does not mean all collections and features have already been implemented.
