### Cartznz — Comprehensive E-commerce Product Requirements Document (PRD)

![V+shopping cart by aninndesign on Dribbble](https://images.openai.com/static-rsc-4/9TTN_NHBcEFMdfrpUZVwq7A3eQCmhgRhSXcnoOF9_gqUc3u0dLT81qhgXQakZkjo_LKsIbESrtRLTUvCA5fYjepGgxp_XO-2qGXxGLbv6anvL-qjBqY7MX6_zHSm2Z8m7LMItzIVwOkMPA1ayP2DKhxndvANeYvk9xQjP9VqtEwP1rbkULTQXD3ZIDSX6Rao?purpose=fullsize)

### CARTZNZ

Project PRD v1.0

Single-vendor e-commerce platform · December 2026

> **Scope (updated 2026-12-04):** Cartznz is a **global** store. All prices are in **USD only**, and all payments are processed through **Stripe only** — no cash on delivery and no local/regional payment methods.


### 1\. Project overview

Cartznz is a modern, full-stack, single-vendor e-commerce platform where customers can browse products, search, add items to their cart, place orders, make payments, submit reviews, and track deliveries.

The platform will include a dedicated admin dashboard where the store owner can manage the entire business, including products, inventory, orders, customers, reviews, sales, and revenue analytics.

The architecture will use:

* Frontend: Next.js, TypeScript, Tailwind CSS, shadcn/ui.

* Backend: Rust REST API.

* Database: MongoDB.

* Authentication: Custom JWT-based authentication.

* Architecture: Frontend and backend maintained as separate applications.

### Main objectives

* Build a production-ready e-commerce platform.

* Provide a fast, responsive shopping experience.

* Give the admin complete control over store operations.

* Track sales, revenue, inventory, and customer activity.

* Build a secure and scalable backend using Rust.

* Optimize SEO and performance for organic traffic.

### 2\. Project directory structure

The repository must have two primary folders inside the root directory.

```text
cartznz/
│
├── frontend/
│   ├── public/
│   ├── src/
│   │   ├── app/
│   │   │   ├── (store)/
│   │   │   │   ├── page.tsx
│   │   │   │   ├── products/
│   │   │   │   ├── categories/
│   │   │   │   ├── cart/
│   │   │   │   ├── checkout/
│   │   │   │   ├── orders/
│   │   │   │   └── account/
│   │   │   │
│   │   │   ├── (auth)/
│   │   │   │   ├── login/
│   │   │   │   ├── register/
│   │   │   │   ├── forgot-password/
│   │   │   │   └── reset-password/
│   │   │   │
│   │   │   ├── admin/
│   │   │   │   ├── dashboard/
│   │   │   │   ├── products/
│   │   │   │   ├── categories/
│   │   │   │   ├── orders/
│   │   │   │   ├── customers/
│   │   │   │   ├── reviews/
│   │   │   │   ├── inventory/
│   │   │   │   ├── analytics/
│   │   │   │   ├── coupons/
│   │   │   │   └── settings/
│   │   │   │
│   │   │   ├── layout.tsx
│   │   │   └── globals.css
│   │   │
│   │   ├── components/
│   │   │   ├── ui/
│   │   │   ├── shared/
│   │   │   ├── storefront/
│   │   │   └── admin/
│   │   │
│   │   ├── hooks/
│   │   ├── lib/
│   │   ├── services/
│   │   ├── types/
│   │   ├── stores/
│   │   └── middleware.ts
│   │
│   ├── components.json
│   ├── package.json
│   ├── tsconfig.json
│   └── .env.example
│
├── backend/
│   ├── src/
│   │   ├── main.rs
│   │   ├── config/
│   │   ├── routes/
│   │   ├── handlers/
│   │   ├── services/
│   │   ├── models/
│   │   ├── repositories/
│   │   ├── middleware/
│   │   ├── auth/
│   │   ├── validators/
│   │   ├── errors/
│   │   ├── utils/
│   │   └── state.rs
│   │
│   ├── tests/
│   ├── migrations/
│   ├── Cargo.toml
│   └── .env.example
│
├── README.md
└── .gitignore
```

Architecture rule: Frontend communicates with the backend exclusively through HTTP APIs. Database credentials and MongoDB access must never be exposed to the frontend.

### 3\. Technology stack

| Layer             | Technology                          | Purpose                   |
| ----------------- | ----------------------------------- | ------------------------- |
| Framework         | Next.js (App Router)                | Frontend                  |
| Language          | TypeScript                          | Type safety               |
| UI                | shadcn/ui                           | UI components             |
| Styling           | Tailwind CSS                        | Styling                   |
| Icons             | Lucide React                        | Icons                     |
| Forms             | React Hook Form                     | Form handling             |
| Validation        | Zod                                 | Frontend validation       |
| Server state      | TanStack Query                      | API data management       |
| Local state       | Zustand                             | Cart and UI state         |
| Backend           | Rust                                | Business logic            |
| Web framework     | Axum                                | REST API                  |
| Async runtime     | Tokio                               | Async operations          |
| Database          | MongoDB                             | Data storage              |
| Serialization     | Serde                               | JSON serialization        |
| Authentication    | JWT                                 | Access and refresh tokens |
| Password hashing  | Argon2id                            | Password security         |
| Validation        | validator                           | Backend validation        |
| API documentation | utoipa / Swagger UI                 | API documentation         |
| Logging           | tracing                             | Structured logs           |
| Image storage     | Cloudinary or S3-compatible storage | Product images            |

Recommended Rust dependencies:

* `axum`

* `tokio`

* `mongodb`

* `serde`

* `serde_json`

* `jsonwebtoken`

* `argon2`

* `uuid`

* `chrono`

* `validator`

* `tower-http`

* `tracing`

* `thiserror`

* `anyhow`

* `utoipa`

Use established cryptographic libraries for JWT signing and verification. Custom authentication means implementing your own authentication flow and authorization logic, not inventing your own cryptographic algorithms.

### 4\. User roles and permissions

Cartznz will have two primary roles.

Customer

Public account

Customers can:

* Register and log in.

* Browse and search products.

* Manage their shopping cart.

* Place and cancel eligible orders.

* Make payments.

* Track their orders.

* Manage their profile and addresses.

* Submit product reviews.

* Ask questions about products (optional).

    Administrator

    Full access

    Administrators can:

* Manage products and categories.

* Manage orders and payments.

* Manage inventory and stock.

* Manage customers.

* Reply to product reviews.

* Moderate reviews.

* Manage coupons and discounts.

* View sales and revenue analytics.

* Configure shipping and store settings.

Important authorization requirements:

* Public registration must always create a customer account.

* Admin accounts must be created through a secure seed command or an existing administrator.

* Never trust a role sent from the frontend.

* Every protected backend endpoint must verify the user's identity and permissions.

* Customers must only access their own orders and profile information.

### 5\. Storefront — customer-facing features

### 5.1 Homepage

![Etec - Framer Ecommerce Template - Etsy](https://images.openai.com/static-rsc-4/4VLK0Z17iOgjDO_ZB_O9fBLXARVxDk7lDzkkt4Qe6mlWZQrETUQksBGqoKMSwBGa_83Fvq7DZnvTHXtwd9Prh5jYvKtydZ1vT-zrdEK5wFQfQgyc3icNy3wB-nUmvjqmAYcKVQ1lOnRRbI_XojmVan25E7T5RQW23wX8UO2d48u_JHk5OXELr40_OcXzej6T?purpose=fullsize)

The homepage should contain:

* Responsive navigation bar.

* Cartznz logo.

* Search bar with product suggestions.

* Category navigation.

* Hero banner with promotional CTA.

* Featured products.

* New arrivals.

* Best-selling products.

* Promotional offers.

* Product categories.

* Customer reviews/testimonials.

* Newsletter subscription.

* Footer with contact information and policies.

### 5.2 Product listing page

Features:

* Product grid with responsive columns.

* Product image, name, price and discount.

* Rating and review count.

* Stock availability.

* Add-to-cart button.

* Quick-view functionality.

* Pagination or infinite scrolling.

Filtering:

* Category.

* Minimum and maximum price.

* Brand (if applicable).

* Availability.

* Rating.

* Discount.

Sorting:

* Newest.

* Price: low to high.

* Price: high to low.

* Best selling.

* Highest rated.

### 5.3 Product details page

![Watch Ecommerce Product Page Design by Fstack eCommerce  for Raymiq Lab - Full Cycle Product Design Agency on Dribbble](https://images.openai.com/static-rsc-4/iW32nrP1AQ0Sth7LcUcBVcCNLDSuA3E8AsyyUBKTFhM_XlvWWVnTlYKdOoHkrDVIr_7m2mPBLtISSHZcgilCYMW_Q8VzzR0rv-iY6s4lVZU5Wa-JDpAwPqKlma1b2HPG5rUjiJCoSUD1ZCE-5G-Br-EAlpyasuj09GEhqUR0msbAenTvjwyRKrT3m8rkmT24?purpose=fullsize)

Each product page should contain:

* Product name.

* Multiple product images.

* Main image gallery with zoom.

* SKU.

* Price.

* Discounted price.

* Product description.

* Product specifications.

* Available variants (size, color, etc.).

* Stock availability.

* Quantity selector.

* Add to cart.

* Buy now.

* Estimated delivery.

* Shipping information.

* Return policy.

* Average rating.

* Customer reviews.

* Admin replies to reviews.

* Related products.

* Recently viewed products.

Product variants: Each variant should have its own SKU, price override if applicable, and inventory quantity.

### 5.4 Shopping cart

Features:

* Add and remove products.

* Increase/decrease quantity.

* Change product variants.

* Display item subtotal.

* Apply coupon code.

* Calculate shipping cost.

* Display discount.

* Calculate final total.

* Persist cart between sessions.

Cart calculations must be validated by the backend. Never trust prices or totals submitted by the browser.

### 5.5 Checkout

![Order Details designs, themes, templates and downloadable graphic elements on Dribbble](https://images.openai.com/static-rsc-4/9G7p_ZqHNCzL3vuXwLrsp0b3-Bu4GA4tkZxUzCbXJ2NH7RqhDvFT_psYKCTZnYfCrF9ACc2bq8LzDlcTdy8FUBOaMITdfTo-9BNhLkotpiQi2mlbAMR_hU9Ez5Iy0VAJ-HLjh4bHiQ6EecNBWwfKKsQjVBhSoOtUYhJN69xk5NkftHE6DXyrfEq6rMboFhNC?purpose=fullsize)

Checkout workflow:

* Customer enters shipping information.

* Selects a saved or new address.

* Selects shipping method.

* Chooses payment method.

* Reviews order summary.

* Confirms order.

* Receives order confirmation.

Required customer information:

* Full name.

* Phone number.

* Email (optional if your business rules allow it).

* Address line 1.

* Address line 2 (optional).

* City.

* State / Province / Region.

* Postal code (ZIP).

* Country.

Payment methods:

| Method                          | Priority |
| ------------------------------- | -------- |
| Stripe — card payments          | MVP      |
| Stripe — Apple Pay / Google Pay | Phase 2  |

Cartznz is a global store: display all prices in USD ($) only, and process every payment through Stripe. There is no cash on delivery.

### 5.6 Customer account dashboard

Routes:

* `/account`

* `/account/profile`

* `/account/addresses`

* `/account/orders`

* `/account/orders/[id]`

* `/account/reviews`

* `/account/wishlist`

* `/account/security`

Customer capabilities:

* Update profile.

* Change password.

* Manage addresses.

* View order history.

* Track orders.

* Request eligible cancellations.

* Submit reviews for purchased products.

* Manage wishlist.

* View payment information.

### 5.7 Wishlist

Customers can:

* Add products to wishlist.

* Remove products.

* View saved products.

* Move wishlist products to cart.

### 5.8 Product reviews and ratings

Review functionality:

* Only authenticated customers can review.

* Prefer verified-purchase reviews: a customer can review a product after purchasing it.

* Rating from 1 to 5 stars.

* Written feedback.

* Optional review images.

* One review per customer per product (editable).

* Report inappropriate reviews.

* Admin moderation.

* Admin response to reviews.

Admin responses must be clearly identified as replies from the store.

### 6\. Admin dashboard

The admin panel is one of the most important parts of Cartznz.

### 6.1 Admin dashboard overview

![Modern Admin Dashboard UI by Sujon Hossain for Oripio on Dribbble](https://images.openai.com/static-rsc-4/S_dnDJb0dxByvSyWCbrOgeCilJ2XsPnnGF6Ufg_szVOLkSWqeVAE8ettNIzj92i8urErX6rrKV69DoFkWfM1Cpd1aBM_WAfVpypw22oBzA2r6HlNbrM5euOcE1ZxkzjZFsfCgnzENgTUrlwX_DX807DC855KWwMKLks63MIu5twZvBjTeoBagiIRhPxYqB3c?purpose=fullsize)

Dashboard KPI cards:

| Metric              | Description                        |
| ------------------- | ---------------------------------- |
| Total revenue       | Revenue from completed orders      |
| Total orders        | Number of placed orders            |
| Total products      | Number of active products          |
| Total customers     | Registered customers               |
| Total sales         | Number of successfully sold units  |
| Pending orders      | Orders awaiting processing         |
| Low stock           | Products below stock threshold     |
| Average order value | Average value per qualifying order |

Dashboard charts:

* Revenue over time.

* Orders over time.

* Sales by category.

* Best-selling products.

* Recent orders.

* Top customers.

* Payment method distribution.

Date filters:

* Today.

* Last 7 days.

* Last 30 days.

* Last 90 days.

* This year.

* Custom date range.

### 6.2 Product management

![Inventory Management Table UI – Axel Market by Volodymyr Lazariev on Dribbble](https://images.openai.com/static-rsc-4/NM7t6n1DVKN5AdGCm8vZ2Ob2opAVUMH2-ZM_2337SvCxzgjoyVCHxWq1sioW0XFXpJ7wgDfSkNdnNjRcMpSa4Tx3wtM4lGwsIM_AER73yKSo7NWqY_Bf81KeUtYGw-7Bg_gNMKnQqSCHURrBOvw8AfxgCSeyRABMn-KvXQJPcUCqrDbAy7HiX5bpVPgAOStT?purpose=fullsize)

Admin can:

* Create products.

* Edit products.

* Delete or archive products.

* Publish/unpublish products.

* Upload multiple images.

* Manage product variants.

* Set prices.

* Set discounted prices.

* Manage SKUs.

* Manage inventory.

* Set low-stock thresholds.

* Assign categories.

* Add product specifications.

* Manage SEO metadata.

Product creation form fields:

| Field           | Type                    |
| --------------- | ----------------------- |
| Product name    | Text                    |
| Slug            | Auto-generated/editable |
| SKU             | Unique string           |
| Description     | Rich text               |
| Category        | Selection               |
| Images          | Multiple uploads        |
| Regular price   | Number                  |
| Sale price      | Optional number         |
| Stock quantity  | Integer                 |
| Variants        | Optional                |
| Status          | Draft/Published         |
| Featured        | Boolean                 |
| SEO title       | Text                    |
| SEO description | Text                    |

Product rules:

* SKU must be unique.

* Price cannot be negative.

* Sale price cannot exceed regular price.

* Published products must have essential information.

* Deleting a product with historical order references should be restricted; archive it instead.

* Stock must never become negative.

### 6.3 Category management

Admin can:

* Create categories.

* Edit categories.

* Delete unused categories.

* Upload category images.

* Add category descriptions.

* Create parent and child categories.

* Control category visibility.

Example:

```text
Electronics
├── Smartphones
├── Laptops
├── Accessories
└── Smart Watches

Fashion
├── Men's Fashion
├── Women's Fashion
└── Shoes
```

### 6.4 Order management

![Admin Dashboard Design for Inventory & Stock Control Platforms by Musemind - SaaS Design Agency for Musemind on Dribbble](https://images.openai.com/static-rsc-4/nuQBZbSfePv47el7-ptuwd5T8szPV3Sx-mZVzbEvVadfwJWs4G6gRuhhigdTsUzJWGtXunLS0A3dj5VFNmGjbmTw2whlgDhKDswKl8xx0resK9jcM1bsgmkP8NTx9lNo4gVSWdFIH3Dar-QaVb248u-6AGqrEoKR2uBm8lpVoHlIOVEyEani-wzDLoRxWgbQ?purpose=fullsize)

Admin can:

* View all orders.

* Search by order ID.

* Search by customer name or phone.

* Filter by order status.

* Filter by payment status.

* View order details.

* Update order status.

* Cancel orders with a reason.

* Add internal notes.

* Print invoices.

* View customer delivery information.

* View order timeline.

Order status workflow:

* Pending

    Order has been placed.

* Confirmed

    Admin confirms the order.

* Processing

    Products are being prepared.

* Shipped

    Order has been handed to the delivery service.

* Delivered

    Customer has received the order.

Other terminal statuses: `cancelled`, `returned`, `refunded`.

Keep payment status separate from order status.

Payment statuses:

* Unpaid.

* Pending.

* Paid.

* Failed.

* Partially refunded.

* Refunded.

Order management requirements:

* Generate a unique human-readable order number.

* Maintain an order status history.

* Record who changed the status.

* Notify customers when important statuses change.

* Prevent invalid status transitions.

* Restore stock when a confirmed cancellation or return requires it.

### 6.5 Review management

![WiserReview Product Reviews for WooCommerce – Extension WordPress | WordPress.org Français](https://images.openai.com/static-rsc-4/nPFnAnXTbcsxt-5SXe8Ae9eRTHeApOlpQhxfV2N_y-iLnzpit50A92ec0jnkK5n3Zwnddd2rfkBTzKS5SMlHGGeeT3kw-i5SHXnVTOmyP_M8h_ZC5Uu8Ko77lWIayhjWRgu4yVakK8co_0vxYDRPMv8FWzvcxeaxPrDeKxjluLoxBO9t8PXkfzQCcmbqjyeT?purpose=fullsize)

Admin can:

* View all reviews.

* Filter by rating.

* Filter by product.

* Filter pending moderation.

* Approve or reject reviews.

* Hide inappropriate reviews.

* Reply to customer reviews.

* Edit or remove store replies.

* View verified-purchase indicators.

Review reply example:

Customer:

> Product quality is excellent. Delivery was also fast.

Admin:

> Thank you for shopping with Cartznz! We appreciate your feedback.

Admin replies must be associated with the original review and timestamped.

### 6.6 Customer management

Admin can:

* View customer list.

* Search customers.

* View customer profiles.

* View purchase history.

* View total customer spending.

* View customer order count.

* Block/unblock customer accounts.

* View customer registration date.

Never expose customer passwords, password hashes, refresh tokens, or other authentication secrets in the dashboard.

### 6.7 Inventory management

Inventory functionality:

* Current stock.

* Stock adjustment.

* Stock movement history.

* Low-stock alerts.

* Out-of-stock alerts.

* Product-level stock reports.

* Variant-level stock tracking.

Example:

| Product        | Current stock | Status       |
| -------------- | ------------- | ------------ |
| Wireless Mouse | 45            | In stock     |
| Keyboard       | 5             | Low stock    |
| Headphones     | 0             | Out of stock |

Every stock adjustment must record the reason, previous quantity, new quantity, timestamp, and admin responsible.

### 6.8 Coupons and discounts

Admin can create promotional coupons.

Coupon fields:

* Coupon code.

* Discount type: percentage or fixed.

* Discount amount.

* Minimum order amount.

* Maximum discount.

* Usage limit.

* Per-customer usage limit.

* Start date.

* Expiration date.

* Active/inactive status.

Example:

```text
Code: CARTZNZ10
Discount: 10%
Minimum order: $50.00
Maximum discount: $15.00
Usage limit: 100
```

### 6.9 Analytics and reporting

Admin should have a dedicated analytics page.

Key reports:

Sales analytics

* Gross sales.

* Discounts.

* Refunds.

* Net sales.

* Total units sold.

* Average order value.

Revenue analytics

* Daily revenue.

* Weekly revenue.

* Monthly revenue.

* Yearly revenue.

Product analytics

* Best-selling products.

* Worst-selling products.

* Product views.

* Conversion rates (when tracking is implemented).

* Low-stock products.

Customer analytics

* New customers.

* Returning customers.

* Customer lifetime value.

* Repeat purchase rate.

Order analytics

* Total orders.

* Completed orders.

* Cancelled orders.

* Returned orders.

* Average fulfillment time.

Important calculation definitions:

* Gross sales = merchandise value before discounts and refunds.

* Net sales = merchandise value after discounts and refunds.

* Average order value = qualifying net sales ÷ qualifying orders.

* Total units sold = successfully fulfilled item quantities, adjusted for returned quantities where appropriate.

Shipping charges should be reported separately from merchandise sales. Exclude failed and cancelled orders from sales revenue. Use consistent accounting rules across dashboard cards and reports.

### 7\. Authentication and authorization system

Cartznz must implement its own authentication system using Rust.

### 7.1 Authentication features

* Customer registration.

* Login with email or phone and password.

* Logout.

* Access token generation.

* Refresh token generation.

* Token refresh.

* Forgot password.

* Password reset.

* Change password.

* Account blocking.

* Session revocation.

### 7.2 JWT architecture

Use two tokens:

| Token         | Suggested lifetime | Storage                |
| ------------- | ------------------ | ---------------------- |
| Access token  | 15 minutes         | Secure HttpOnly cookie |
| Refresh token | 7–30 days          | Secure HttpOnly cookie |

JWT payload example:

```json
{
  "sub": "user_object_id",
  "role": "customer",
  "iss": "cartznz-api",
  "aud": "cartznz-frontend",
  "iat": 1796300000,
  "exp": 1796300900,
  "jti": "unique-token-id"
}
```

Recommended authentication flow:

```mermaid

flowchart TD
    A[Customer Login] --> B[Frontend Sends Credentials]
    B --> C[Rust Auth API]
    C --> D[Validate Credentials]
    D --> E{Valid?}
    E -->|No| F[Return Authentication Error]
    E -->|Yes| G[Generate Access JWT]
    G --> H[Generate Refresh Token]
    H --> I[Store Refresh Token Hash]
    I --> J[Set Secure HttpOnly Cookies]
    J --> K[Authenticated Session]
    K --> L[Access Token Expires]
    L --> M[Refresh Endpoint]
    M --> N[Verify and Rotate Refresh Token]
    N --> K
```

Security requirements:

* Hash passwords using Argon2id.

* Sign JWTs using a strong secret or private key.

* Verify signature, issuer, audience, expiration and token type.

* Use refresh token rotation.

* Store only hashed refresh tokens in MongoDB.

* Revoke refresh tokens on logout.

* Use Secure, HttpOnly and appropriate SameSite cookie settings in production.

* Protect cookie-authenticated state-changing endpoints against CSRF.

* Apply login rate limiting.

* Do not store long-lived JWTs in localStorage.

* Never include passwords or sensitive personal information in JWT payloads.

* Implement password reset using short-lived, single-use tokens.

Important: Next.js middleware can provide convenient page protection, but it must not be the actual security boundary. Rust must independently authorize every protected API request.

### 7.3 Role-based authorization

Example permissions:

| Endpoint                | Customer | Admin |
| ----------------------- | -------- | ----- |
| View products           | Yes      | Yes   |
| Place orders            | Yes      | Yes   |
| View own orders         | Yes      | Yes   |
| View all orders         | No       | Yes   |
| Add products            | No       | Yes   |
| Edit products           | No       | Yes   |
| Delete/archive products | No       | Yes   |
| Reply to reviews        | No       | Yes   |
| View analytics          | No       | Yes   |
| Manage customers        | No       | Yes   |

### 8\. MongoDB database design

Use separate MongoDB collections for different entities.

### 8.1 Database collections

```text
cartznz
│
├── users
├── products
├── categories
├── orders
├── carts
├── reviews
├── coupons
├── addresses
├── wishlists
├── refresh_tokens
├── inventory_logs
├── notifications
├── payments
├── store_settings
└── newsletter_subscribers
```

### 8.2 Users collection

```json
{
  "_id": "ObjectId",
  "name": "John Doe",
  "email": "john@example.com",
  "phone": "+15551234567",
  "password_hash": "argon2id_hash",
  "role": "customer",
  "is_active": true,
  "email_verified": false,
  "created_at": "ISODate",
  "updated_at": "ISODate"
}
```

Rules:

* Email should be unique when provided.

* Phone should be unique when provided.

* Password must never be stored as plain text.

* Role should be restricted to `customer` or `admin`.

* Add indexes for email, phone and role.

### 8.3 Products collection

```json
{
  "_id": "ObjectId",
  "name": "Wireless Headphones",
  "slug": "wireless-headphones",
  "sku": "WH-001",
  "description": "Premium wireless headphones",
  "category_id": "ObjectId",
  "images": [
    {
      "url": "https://cdn.example.com/product.jpg",
      "alt": "Wireless headphones",
      "is_primary": true
    }
  ],
  "price": 2500,
  "sale_price": 1999,
  "stock_quantity": 50,
  "low_stock_threshold": 5,
  "variants": [],
  "rating_average": 4.5,
  "review_count": 20,
  "status": "published",
  "featured": true,
  "seo": {
    "title": "Wireless Headphones",
    "description": "Buy wireless headphones"
  },
  "created_at": "ISODate",
  "updated_at": "ISODate"
}
```

For products with variants, inventory should be tracked at the variant level rather than duplicated between product and variant stock.

### 8.4 Orders collection

```json
{
  "_id": "ObjectId",
  "order_number": "CZ-20261203-0001",
  "user_id": "ObjectId",
  "items": [
    {
      "product_id": "ObjectId",
      "product_name": "Wireless Headphones",
      "sku": "WH-001",
      "variant_id": null,
      "image": "https://cdn.example.com/product.jpg",
      "quantity": 2,
      "unit_price": 1999,
      "subtotal": 3998
    }
  ],
  "shipping_address": {
    "name": "John Doe",
    "phone": "+15551234567",
    "city": "Austin",
    "state": "TX",
    "postal_code": "78701",
    "country": "US",
    "address": "1200 Congress Ave"
  },
  "subtotal": 3998,
  "discount": 200,
  "shipping_fee": 100,
  "total": 3898,
  "payment_method": "stripe_card",
  "payment_status": "pending",
  "order_status": "pending",
  "status_history": [],
  "created_at": "ISODate",
  "updated_at": "ISODate"
}
```

Critical data integrity rule: Order items must contain snapshots of product names, SKU, images and purchase prices. Historical orders must not change when an admin edits a product.

### 8.5 Reviews collection

```json
{
  "_id": "ObjectId",
  "product_id": "ObjectId",
  "user_id": "ObjectId",
  "order_id": "ObjectId",
  "rating": 5,
  "comment": "Excellent product!",
  "status": "approved",
  "verified_purchase": true,
  "admin_reply": {
    "message": "Thank you for your feedback!",
    "admin_id": "ObjectId",
    "replied_at": "ISODate"
  },
  "created_at": "ISODate",
  "updated_at": "ISODate"
}
```

### 8.6 Refresh tokens collection

```json
{
  "_id": "ObjectId",
  "user_id": "ObjectId",
  "token_hash": "hashed_refresh_token",
  "jti": "unique-token-id",
  "expires_at": "ISODate",
  "revoked_at": null,
  "created_at": "ISODate"
}
```

Set up MongoDB TTL indexes for expiration cleanup, while still checking expiration and revocation in application code.

### 8.7 Additional database rules

* Use BSON ObjectId for internal entity references.

* Use unique indexes for product slugs, SKUs and order numbers.

* Use compound indexes for common filtering operations.

* Use atomic stock updates to prevent overselling.

* Use MongoDB transactions where supported for operations involving multiple collections.

* Store money as integer minor units — for USD, integer cents (e.g. $19.99 = 1999). Never use floating-point values for money.

* Store timestamps in UTC.

* Use soft deletion or archival for important historical records.

### 9\. Backend REST API specification

Base URL:

```text
/api/v1
```

### 9.1 Authentication APIs

| Method | Endpoint              | Description            |
| ------ | --------------------- | ---------------------- |
| POST   | /auth/register        | Customer registration  |
| POST   | /auth/login           | Login                  |
| POST   | /auth/logout          | Logout                 |
| POST   | /auth/refresh         | Refresh tokens         |
| GET    | /auth/me              | Current user           |
| POST   | /auth/forgot-password | Request password reset |
| POST   | /auth/reset-password  | Reset password         |
| PATCH  | /auth/change-password | Change password        |

### 9.2 Product APIs

| Method | Endpoint                   | Description           |
| ------ | -------------------------- | --------------------- |
| GET    | /products                  | List products         |
| GET    | /products/:slug            | Product details       |
| GET    | /products/featured         | Featured products     |
| GET    | /products/best-selling     | Best-selling products |
| POST   | /admin/products            | Create product        |
| PATCH  | /admin/products/:id        | Update product        |
| DELETE | /admin/products/:id        | Archive product       |
| PATCH  | /admin/products/:id/status | Publish/unpublish     |

### 9.3 Category APIs

| Method | Endpoint              | Description            |
| ------ | --------------------- | ---------------------- |
| GET    | /categories           | Get categories         |
| GET    | /categories/:slug     | Category details       |
| POST   | /admin/categories     | Create category        |
| PATCH  | /admin/categories/:id | Update category        |
| DELETE | /admin/categories/:id | Delete unused category |

### 9.4 Cart APIs

| Method | Endpoint        | Description      |
| ------ | --------------- | ---------------- |
| GET    | /cart           | Get current cart |
| POST   | /cart/items     | Add item         |
| PATCH  | /cart/items/:id | Update quantity  |
| DELETE | /cart/items/:id | Remove item      |
| DELETE | /cart           | Clear cart       |

### 9.5 Order APIs

| Method | Endpoint                 | Description           |
| ------ | ------------------------ | --------------------- |
| POST   | /orders                  | Create order          |
| GET    | /orders                  | Customer's orders     |
| GET    | /orders/:id              | Order details         |
| POST   | /orders/:id/cancel       | Cancel eligible order |
| GET    | /orders/:id/tracking     | Track order           |
| GET    | /admin/orders            | Admin order listing   |
| PATCH  | /admin/orders/:id/status | Update status         |
| GET    | /admin/orders/:id        | Admin order details   |

### 9.6 Review APIs

| Method | Endpoint                  | Description        |
| ------ | ------------------------- | ------------------ |
| GET    | /products/:id/reviews     | Product reviews    |
| POST   | /products/:id/reviews     | Submit review      |
| PATCH  | /reviews/:id              | Edit own review    |
| DELETE | /reviews/:id              | Delete own review  |
| GET    | /admin/reviews            | Admin review list  |
| PATCH  | /admin/reviews/:id/status | Moderate review    |
| POST   | /admin/reviews/:id/reply  | Reply to review    |
| DELETE | /admin/reviews/:id/reply  | Remove admin reply |

### 9.7 Analytics APIs

| Method | Endpoint                      | Description         |
| ------ | ----------------------------- | ------------------- |
| GET    | /admin/analytics/overview     | KPI summary         |
| GET    | /admin/analytics/revenue      | Revenue reports     |
| GET    | /admin/analytics/orders       | Order statistics    |
| GET    | /admin/analytics/products     | Product performance |
| GET    | /admin/analytics/customers    | Customer statistics |
| GET    | /admin/analytics/top-products | Best sellers        |

### 9.8 Other APIs

Also implement:

* `/wishlist`

* `/addresses`

* `/coupons`

* `/admin/inventory`

* `/admin/customers`

* `/notifications`

* `/payments`

* `/admin/settings`

All API responses should follow a consistent structure.

Example success response:

```json
{
  "success": true,
  "message": "Product created successfully",
  "data": {
    "id": "product_id",
    "name": "Wireless Headphones"
  }
}
```

Example error response:

```json
{
  "success": false,
  "message": "Validation failed",
  "error": {
    "code": "VALIDATION_ERROR",
    "details": []
  }
}
```

Use appropriate HTTP status codes, pagination metadata and consistent error codes.

### 10\. Important business logic

These requirements are particularly important because e-commerce applications can encounter serious financial and inventory inconsistencies.

### 10.1 Order creation

When a customer places an order:

* Authenticate customer.

* Validate all cart items.

* Fetch current product information from MongoDB.

* Verify product status and stock.

* Recalculate prices.

* Validate coupons.

* Calculate shipping.

* Create the order with price snapshots.

* Reserve or deduct inventory according to the payment/order policy.

* Return the order confirmation.

Use an idempotency key for order creation to prevent duplicate orders from repeated submissions.

For Stripe payments, reserve inventory when the order is created and give the reservation an expiration: confirm the reservation when Stripe confirms payment (via webhook), and release the stock safely if the Payment Intent fails, is cancelled, or expires.

### 10.2 Inventory consistency

Example:

```text
Available stock: 10
Customer A orders: 7
Customer B orders: 5

Only one order should succeed.
The other order must receive an insufficient-stock error.
```

Use atomic conditional updates or a properly designed transaction/reservation mechanism. Do not rely on checking stock and updating it in separate unprotected operations.

### 10.3 Payment verification

For online payments:

* Create payment requests on the backend.

* Verify payment with the provider.

* Validate webhook signatures.

* Never trust frontend payment success messages.

* Prevent duplicate payment processing.

* Record payment references.

* Support refunds and payment reconciliation.

### 10.4 Order history

Every order should preserve:

* Original purchase price.

* Product name.

* SKU.

* Variant.

* Quantity.

* Discount.

* Shipping amount.

* Payment method.

* Delivery address snapshot.

This ensures historical reporting remains accurate.

### 11\. Additional useful features

These are features I recommend beyond your original requirements.

![How to implement autocomplete with JavaScript on your website - Algolia Blog | Algolia](https://images.openai.com/static-rsc-4/f_wDX3knZIVktfyWl1xgTrxy_P2K1uhUq8QxZ0xmOB-TojyxLeQI1ko7m5oGWMugg0YpXKlZcSt9fqj4lWDvA1GHYhpkpSgYhC990SGNGokr4BNEGV40dZ_b7eI4hq8a3-PQU0Z5FYscKD_fSRHIXgwHojaKsdiC6UgmsWwi7V6POaaVV3hYqa7w-LX_07zX?purpose=fullsize)

1\. Smart product search

Search suggestions, typo tolerance, category-aware search and popular search terms. Improves product discovery.

High priority

![Wbify Inventory Alerts - Get notified before your sellers run out of stock. | Shopify App Store](https://images.openai.com/static-rsc-4/x6lqWaVQQ9smHN4YtKtQB52C8UOzAeMFlwxxfxLkDnmVNBWs4TEgZJBRBIjGjOU2s8xxZnYfC6G93x_pR7Y0NgQ5cxe7fEjdgk1DQW_3Mpae478wBWLmkd8vWi00ckG7xluk8-gfu8CFums5TMi-CSR-N_5iodZUCMpR9A4b1Nc4PG8wH-24l3XqXN585ON3?purpose=fullsize)

2\. Automatic low-stock alerts

Notify admin when stock reaches a configurable threshold.

High priority

![Order Tracking Interface Design for E-commerce Shipment Status](https://images.openai.com/static-rsc-4/8EakaSEt2S32iMGPfzibDUFF9_lF6dasY3D-2OZu53P5duUX0nyPHBzwjLtq1xpTAZkaz6PXXaHZ7WAsSMlm2NYFsZ7eyOz2zlvklsUSqlp7_hUjy1FWA-NYKynUE5uz2fSGsn3pcUEZr6im7siJyJ3WvUL8AsZtSyzCsVyQuUBykZmrUPkrXGuHU8-F8jAm?purpose=fullsize)

3\. Order tracking timeline

Customers can see confirmed, processing, shipped and delivered updates.

High priority

![DAY 017 / PURCHASE RECEIPT by Kristian Storli on Dribbble](https://images.openai.com/static-rsc-4/pElhbywQcLqQQqj0TyOUHFZlHDWHQi6VwFK4FiuxktR8iDEV0mmVL3AG7tcfdzacQA1imPDqMwss3UEy71-C8qaKA4R5HMrNMb3m4Kpc0sDQ4XZJea5bN_h-VFW3-c1Z0zMLsMRtpc-WBex8WbF-ULNxeG5PZSpgFBYS2ayp-SgH2KjF5T-UxLFxUu-t9BSO?purpose=fullsize)

4\. Automatic invoice generation

Generate downloadable PDF invoices with order information and business details.

High priority

![Abandoned Cart Recovery for Shopify & WooCommerce | Metorik](https://images.openai.com/static-rsc-4/ubRIQ_5-YJfrCjyZ51NR7mtCHZBXfvwtEeotJ-5ynDIRuB94Td0_zc6ZiB5xPIjUtGDroWq2UBohvLBulqX7pH0u95j3gHU0ABWOqSTEV_xp4P2_IOK0WxiuxkTT1T1wld_FzDEViAG2r6sJZxUobvlp2GT7meTjx7AH53p9Dl9MJQyx-mraZENjZxYLjqcW?purpose=fullsize)

5\. Abandoned cart recovery

Track carts that were not converted into orders and send reminder emails or notifications with customer consent.

Phase 2

![小売ECプラットフォーム「Stailer（ステイラー）」が小売事業者向けに2つの新機能「クーポン管理機能」「バナー管理機能」の提供を開始 | 株式会社10Xのプレスリリース](https://images.openai.com/static-rsc-4/SKt3iyBLt73lms0akN40RL_nBrXkpZT9awx5YKtIJLRDLkjmejnXR5CfSDX1s-ADFrihJ9mDQBHPvR20_gySI_gi81e8nc6vbDVCL2gDqr-aJe329moUUYvosSIeRTuavKCA4ECzqrkcWzYUlZNhWF9yeGKNTxo9iEcuTa0KTq5nyEm8su8oXcWq3ml8tKJ6?purpose=fullsize)

6\. Promotional banner management

Admin can upload homepage banners, configure links, and schedule campaigns.

Phase 2

![LiveChat | Partner Program](https://images.openai.com/static-rsc-4/EnLkZgoo0gOW_zLJCtiZMlNEfNwZ0JPIFY7EMiCV90I5KAH06miVWmWibWbPLlF_iRaHCuK8vTGWr_wHmwWq5rtN19b4boIFpvaeHelSIwlWWldTj6nHEk-SgQqCabHJ3rc2TwZVIqzztPraCRQRLRLlXyZfNvcC_9g60Hw66VOQ9WlI7fRPzYfueoGXWNjT?purpose=fullsize)

7\. Customer support

Contact form, order-related inquiries and optional live chat.

Phase 2

![Managing product SEO data – Lightspeed eCom (C-Series)](https://images.openai.com/static-rsc-4/QjpRNGINfQFmyIa1vJTq4CkSAocPrDi0nf25hIAdSjHTQIr0eMfwGckYej4Uxr3w6dL_x5EoliRFEXXyF4QuDt6Vx3AN7QIoLCh2XI5uWiXOFpAUVib0s1TY1nWIPkh4tfqeivtaLQiGOE9-2UHo2zJGlpPV9Lkou-sbcSjsejwkqmXkl9kV4fF9Kud4O-rV?purpose=fullsize)

8\. Advanced SEO

Product metadata, structured data, sitemap, canonical URLs, Open Graph images and automatic product schema.

High priority

Other future possibilities:

* Recently viewed products.

* Product comparison.

* Gift cards.

* Referral system.

* Loyalty points.

* Multiple shipping providers.

* WhatsApp order notifications.

* Customer email notifications.

* Admin activity logs.

* Export reports to CSV/Excel.

* Product Q&A.

* Return and refund request management.

### 12\. UI/UX design requirements

### Storefront design

Design direction: Modern, minimal, premium and conversion-focused.

Recommended design system:

* Primary background: White.

* Text: Dark charcoal.

* Primary accent: Black or deep navy.

* Secondary background: Light gray.

* Border: Subtle neutral gray.

* Success: Green.

* Error: Red.

* Typography: Inter or Geist.

* Icons: Lucide.

Requirements:

* Mobile-first responsive design.

* Consistent spacing.

* Reusable shadcn components.

* Skeleton loading states.

* Empty states.

* Error states.

* Toast notifications.

* Confirmation dialogs for destructive actions.

* Accessible forms and keyboard navigation.

* Dark mode can be optional.

### Admin design

Use a dedicated dashboard layout.

```text
Admin Dashboard
│
├── Sidebar
│   ├── Overview
│   ├── Products
│   ├── Categories
│   ├── Orders
│   ├── Customers
│   ├── Reviews
│   ├── Inventory
│   ├── Coupons
│   ├── Analytics
│   ├── Notifications
│   └── Settings
│
├── Header
│   ├── Search
│   ├── Notifications
│   └── Admin Profile
│
└── Main Content
    └── Selected Page
```

Use data tables with sorting, pagination, filtering and responsive behavior.

### 13\. Non-functional requirements

| Requirement          | Target                                                   |
| -------------------- | -------------------------------------------------------- |
| Frontend performance | Optimize Core Web Vitals                                 |
| API response         | Target under 300ms for ordinary database-backed requests |
| Security             | Strong authentication and authorization                  |
| Availability         | Target 99.9%                                             |
| Mobile support       | Fully responsive                                         |
| SEO                  | Server-rendered product pages                            |
| Database             | Indexed queries                                          |
| Scalability          | Stateless API instances                                  |
| Error handling       | Consistent error responses                               |
| Logging              | Structured application logs                              |
| Accessibility        | Aim for WCAG 2.2 AA                                      |

These are engineering targets, not guaranteed performance measurements.

### SEO requirements

* Dynamic page titles and descriptions.

* Product structured data (JSON-LD).

* Open Graph metadata.

* Automatic sitemap.xml.

* robots.txt.

* Canonical URLs.

* SEO-friendly product slugs.

* Optimized images.

* Breadcrumb structured data.

* Category landing pages.

### Security requirements

* HTTPS everywhere.

* Strict CORS configuration.

* Request validation.

* Rate limiting.

* Secure cookies.

* CSRF protection.

* Protection against NoSQL injection.

* File upload validation.

* Image size restrictions.

* Admin audit logs.

* Environment variable protection.

* Regular database backups.

* Dependency vulnerability checks.

### 14\. Environment variables

### Frontend `.env.example`

```env
NEXT_PUBLIC_API_URL=http://localhost:8080/api/v1

NEXT_PUBLIC_APP_URL=http://localhost:3000
```

### Backend `.env.example`

```env
SERVER_HOST=127.0.0.1
SERVER_PORT=8080

MONGODB_URI=mongodb://localhost:27017
MONGODB_DATABASE=cartznz

JWT_ACCESS_SECRET=replace_with_strong_secret
JWT_REFRESH_SECRET=replace_with_another_strong_secret

ACCESS_TOKEN_EXPIRY=900
REFRESH_TOKEN_EXPIRY=604800

FRONTEND_URL=http://localhost:3000

COOKIE_SECURE=false
COOKIE_SAME_SITE=lax

ARGON2_MEMORY_COST=19456
ARGON2_ITERATIONS=2
ARGON2_PARALLELISM=1

STRIPE_SECRET_KEY=replace_with_stripe_secret_key
STRIPE_WEBHOOK_SECRET=replace_with_stripe_webhook_secret
NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY=replace_with_stripe_publishable_key
```

Use production-grade secrets from a secret manager. Never commit `.env` files.

### 15\. Testing requirements

### Frontend testing

* Component testing.

* Form validation testing.

* Cart functionality.

* Checkout functionality.

* Authentication flows.

* Admin dashboard testing.

* Responsive testing.

Recommended tools:

* Vitest.

* React Testing Library.

* Playwright.

### Backend testing

* Authentication tests.

* JWT validation tests.

* Authorization tests.

* Product CRUD tests.

* Order creation tests.

* Inventory concurrency tests.

* Payment verification tests.

* Review and reply tests.

* Analytics calculation tests.

Recommended tools:

* Rust unit tests.

* Axum integration tests.

* MongoDB test database.

* API integration testing.

### Critical acceptance scenarios

| Scenario                                      | Expected result                 |
| --------------------------------------------- | ------------------------------- |
| Customer registers                            | Customer account created        |
| Customer tries admin endpoint                 | HTTP 403                        |
| Unauthenticated user tries protected endpoint | HTTP 401                        |
| Admin creates product                         | Product saved                   |
| Customer pays with Stripe                     | Order created, payment pending until webhook confirms |
| Customer orders unavailable stock             | Request rejected                |
| Customer views another user's order           | Access denied                   |
| Admin replies to review                       | Reply displayed publicly        |
| Admin cancels eligible order                  | Stock handled correctly         |
| Payment webhook repeats                       | No duplicate payment processing |
| Admin views analytics                         | Correct calculations returned   |

### 16\. Development roadmap

I recommend building Cartznz in phases instead of implementing everything simultaneously.

### Development milestones

* Phase 1 — Foundation

    Essential

    * Create frontend and backend projects.

    * Configure Next.js and shadcn/ui.

    * Configure Rust and Axum.

    * Connect MongoDB.

    * Implement configuration and error handling.

    * Establish API response standards.

    Suggested duration: 3–5 days

* Phase 2 — Authentication

    * Registration and login.

    * JWT access and refresh tokens.

    * Argon2id password hashing.

    * Authentication middleware.

    * Role-based authorization.

    * Admin account seeding.

    Suggested duration: 4–6 days

* Phase 3 — Product system

    * Product CRUD.

    * Category CRUD.

    * Image uploads.

    * Product listing and details.

    * Search and filtering.

    * Inventory management.

    Suggested duration: 5–7 days

* Phase 4 — Shopping system

    * Cart.

    * Wishlist.

    * Addresses.

    * Checkout.

    * Order creation.

    * Stripe payments (Payment Intents + webhooks).

    * Stock management.

    Suggested duration: 5–7 days

* Phase 5 — Admin dashboard

    * Dashboard overview.

    * Order management.

    * Customer management.

    * Review management.

    * Admin replies.

    * Coupons.

    Suggested duration: 5–7 days

* Phase 6 — Analytics

    * Revenue analytics.

    * Sales charts.

    * Order statistics.

    * Best-selling products.

    * Customer analytics.

    * Inventory reports.

    Suggested duration: 3–5 days

* Phase 7 — Testing and deployment

    * Security testing.

    * Integration testing.

    * Performance optimization.

    * SEO.

    * Production deployment.

    * Monitoring and backups.

    Suggested duration: 4–6 days

Estimated MVP development time: 29–43 working days.

This is an initial planning estimate for a solo developer; actual duration depends on experience, integrations and testing depth.

### 17\. Deployment architecture

Recommended deployment:

```mermaid

flowchart TD
    U[Customer / Admin]
    U --> V[Next.js Frontend]
    V -->|HTTPS REST API| A[Rust Axum Backend]
    A --> M[(MongoDB Atlas)]
    A --> I[Cloudinary / Image Storage]
    A --> P[Stripe]
    A --> E[Email / Notification Service]
    A --> L[Logging and Monitoring]
```

Suggested services:

| Service    | Recommendation         |
| ---------- | ---------------------- |
| Frontend   | Vercel                 |
| Backend    | Railway, Fly.io or VPS |
| Database   | MongoDB Atlas          |
| Images     | Cloudinary             |
| Domain     | Cloudflare (or any global registrar)              |
| Email      | Resend                 |
| Monitoring | Sentry                 |

Configure production CORS, cookie domain, HTTPS, database network access and secrets carefully. If frontend and backend use different domains, configure cross-origin cookies correctly.

### 18\. MVP scope versus future scope

To prevent scope creep, these should be your first release priorities.

| Feature                   | MVP | Future |
| ------------------------- | --- | ------ |
| Custom JWT authentication |     |        |
| Customer and admin roles  |     |        |
| Product CRUD              |     |        |
| Categories                |     |        |
| Product search            |     |        |
| Shopping cart             |     |        |
| Stripe checkout           |     |        |
| Order management          |     |        |
| Inventory management      |     |        |
| Reviews and admin replies |     |        |
| Basic analytics           |     |        |
| Wishlist                  |     |        |
| Coupons                   |     |        |
| Online payments           |     |        |
| Abandoned cart recovery   |     |        |
| Loyalty system            |     |        |
| Advanced analytics        |     |        |
| Live chat                 |     |        |

### 19\. Definition of done

Cartznz MVP is ready for production when:

* Customer registration and login work.

* JWT authentication and refresh rotation work.

* Admin routes are properly protected.

* Admin can create, edit and archive products.

* Admin can manage categories.

* Customers can search and browse products.

* Cart calculations are performed on the backend.

* Customers can successfully pay by card through Stripe, with payment confirmed by webhook.

* Inventory cannot be oversold.

* Admin can manage order statuses.

* Customers can track their orders.

* Verified customers can submit product reviews.

* Admin can moderate and reply to reviews.

* Admin dashboard displays accurate sales and revenue.

* Mobile and desktop interfaces work correctly.

* SEO metadata is implemented.

* Critical backend and frontend tests pass.

* Production deployment and database backups are configured.

### 20\. Final technical recommendations

For this project, I would make five architectural decisions from the beginning:

1\. Use Axum rather than writing your own HTTP server.

Rust gives you performance and memory safety, while Axum makes routing, middleware and API development easier.

2\. Keep the backend modular.

Separate handlers, services, repositories and models. Avoid placing database queries and business logic directly inside route handlers.

3\. Use MongoDB transactions and atomic operations where necessary.

Inventory, payments and orders need strong consistency. MongoDB is perfectly usable for this project, but your business logic must be designed around its transaction and concurrency behavior.

4\. Keep analytics independent from dashboard UI.

Implement aggregation and reporting services in Rust. The frontend should consume ready-to-display analytics APIs rather than calculate financial metrics itself.

5\. Build the MVP before adding advanced features.

Get authentication, products, cart, orders, inventory and admin management working reliably before introducing complex integrations.

### 21\. Recommended implementation order

My strongest recommendation is to develop the backend first, then connect the frontend module by module.

### Cartznz implementation checklist

1 of 12 completed

### 8%

Initialize Next.js frontend and Rust Axum backend

Configure MongoDB and database indexes

Implement authentication and JWT middleware

Implement user and admin authorization

Implement category and product APIs

Build storefront and product pages

Implement cart and checkout

Implement order and inventory management

Build admin dashboard

Implement reviews and admin replies

Implement analytics and reporting

Test, secure and deploy



