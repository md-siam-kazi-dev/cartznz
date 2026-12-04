# CARTZNZ — System Architecture

**Project:** Cartznz  
**Architecture Version:** 1.0.0  
**Application Type:** Single-Vendor E-commerce Platform  
**Architecture Style:** Modular Monolith + REST API  
**Frontend:** Next.js + TypeScript + shadcn/ui  
**Backend:** Rust + Axum  
**Database:** MongoDB  
**Authentication:** Custom JWT Authentication  
**Primary Currency:** USD ($) — global store, USD only  
**Payments:** Stripe only  
**Repository Structure:** Monorepo with separate frontend and backend applications

---

# 1. Architecture Overview

## 1.1 Project Description

Cartznz is a full-stack, single-vendor e-commerce platform designed to provide customers with a seamless shopping experience and administrators with complete control over store operations.

The platform consists of two independent applications:

1. **Frontend:** A Next.js application responsible for the storefront, customer dashboard, authentication interfaces, and admin dashboard.
2. **Backend:** A Rust application responsible for business logic, authentication, authorization, database operations, inventory management, order processing, payments, and analytics.

MongoDB is the primary database.

The frontend communicates with the backend through versioned REST APIs over HTTPS.

The frontend must never connect directly to MongoDB.

## 1.2 Core Architecture Principles

The architecture must follow these principles:

- Separation of concerns.
- Modular backend architecture.
- Reusable frontend components.
- API-first development.
- Strict TypeScript typing.
- Strong Rust type safety.
- Centralized error handling.
- Secure authentication and authorization.
- Consistent database access patterns.
- Business logic must remain independent of HTTP handlers.
- Database operations must remain independent of frontend implementation.
- All critical business operations must be validated by the backend.
- Avoid unnecessary abstraction and premature microservices.

## 1.3 High-Level Architecture

```mermaid
flowchart TB
    Customer[Customer Browser]
    Admin[Admin Browser]

    subgraph Frontend["Frontend - Next.js"]
        Store[Storefront]
        Account[Customer Dashboard]
        AdminUI[Admin Dashboard]
        APIClient[API Client]
        State[Client State Management]
    end

    subgraph Backend["Backend - Rust + Axum"]
        Router[API Router]
        Middleware[Middleware]
        Handler[HTTP Handlers]
        Service[Business Services]
        Repository[Repository Layer]
        Auth[Authentication Module]
    end

    subgraph Infrastructure["Infrastructure"]
        Mongo[(MongoDB)]
        Images[Cloudinary / Image Storage]
        Email[Email Provider]
        Payment[Stripe]
        Logs[Logging and Monitoring]
    end

    Customer --> Store
    Customer --> Account
    Admin --> AdminUI

    Store --> APIClient
    Account --> APIClient
    AdminUI --> APIClient

    State --> APIClient
    APIClient --> Router

    Router --> Middleware
    Middleware --> Handler
    Middleware --> Auth
    Handler --> Service
    Auth --> Service
    Service --> Repository
    Repository --> Mongo

    Service --> Images
    Service --> Email
    Service --> Payment
    Service --> Logs
```

---

# 2. Repository Architecture

The root directory must contain two primary application folders:

- `frontend/`
- `backend/`

Shared documentation and repository-level configuration can exist in the root.

```text
cartznz/
│
├── frontend/
│   ├── public/
│   │   ├── images/
│   │   ├── icons/
│   │   └── fonts/
│   │
│   ├── src/
│   │   ├── app/
│   │   │   │
│   │   │   ├── (store)/
│   │   │   │   ├── page.tsx
│   │   │   │   ├── products/
│   │   │   │   │   ├── page.tsx
│   │   │   │   │   └── [slug]/
│   │   │   │   │       └── page.tsx
│   │   │   │   ├── categories/
│   │   │   │   ├── cart/
│   │   │   │   ├── checkout/
│   │   │   │   ├── orders/
│   │   │   │   ├── wishlist/
│   │   │   │   └── search/
│   │   │   │
│   │   │   ├── (auth)/
│   │   │   │   ├── login/
│   │   │   │   ├── register/
│   │   │   │   ├── forgot-password/
│   │   │   │   └── reset-password/
│   │   │   │
│   │   │   ├── account/
│   │   │   │   ├── profile/
│   │   │   │   ├── addresses/
│   │   │   │   ├── orders/
│   │   │   │   └── security/
│   │   │   │
│   │   │   ├── admin/
│   │   │   │   ├── layout.tsx
│   │   │   │   ├── dashboard/
│   │   │   │   ├── products/
│   │   │   │   ├── categories/
│   │   │   │   ├── orders/
│   │   │   │   ├── customers/
│   │   │   │   ├── reviews/
│   │   │   │   ├── inventory/
│   │   │   │   ├── coupons/
│   │   │   │   ├── analytics/
│   │   │   │   └── settings/
│   │   │   │
│   │   │   ├── api/
│   │   │   │   └── auth/
│   │   │   │       └── session/
│   │   │   │
│   │   │   ├── layout.tsx
│   │   │   ├── globals.css
│   │   │   └── not-found.tsx
│   │   │
│   │   ├── components/
│   │   │   ├── ui/
│   │   │   ├── shared/
│   │   │   ├── storefront/
│   │   │   ├── account/
│   │   │   └── admin/
│   │   │
│   │   ├── features/
│   │   │   ├── auth/
│   │   │   ├── products/
│   │   │   ├── cart/
│   │   │   ├── checkout/
│   │   │   ├── orders/
│   │   │   ├── reviews/
│   │   │   ├── wishlist/
│   │   │   └── analytics/
│   │   │
│   │   ├── services/
│   │   │   ├── api-client.ts
│   │   │   ├── auth.service.ts
│   │   │   ├── product.service.ts
│   │   │   ├── order.service.ts
│   │   │   └── analytics.service.ts
│   │   │
│   │   ├── hooks/
│   │   ├── stores/
│   │   ├── lib/
│   │   ├── types/
│   │   ├── schemas/
│   │   ├── constants/
│   │   └── middleware.ts
│   │
│   ├── components.json
│   ├── package.json
│   ├── tsconfig.json
│   ├── next.config.ts
│   └── .env.example
│
├── backend/
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── app.rs
│   │   ├── state.rs
│   │   │
│   │   ├── config/
│   │   ├── database/
│   │   ├── routes/
│   │   ├── middleware/
│   │   │
│   │   ├── modules/
│   │   │   ├── auth/
│   │   │   ├── users/
│   │   │   ├── products/
│   │   │   ├── categories/
│   │   │   ├── cart/
│   │   │   ├── orders/
│   │   │   ├── inventory/
│   │   │   ├── reviews/
│   │   │   ├── coupons/
│   │   │   ├── payments/
│   │   │   ├── analytics/
│   │   │   ├── wishlist/
│   │   │   ├── notifications/
│   │   │   └── settings/
│   │   │
│   │   ├── common/
│   │   │   ├── errors/
│   │   │   ├── responses/
│   │   │   ├── pagination/
│   │   │   ├── validation/
│   │   │   ├── security/
│   │   │   ├── utils/
│   │   │   └── types/
│   │   │
│   │   └── infrastructure/
│   │       ├── email/
│   │       ├── storage/
│   │       ├── payment/
│   │       └── logging/
│   │
│   ├── tests/
│   ├── migrations/
│   ├── scripts/
│   ├── Cargo.toml
│   ├── Cargo.lock
│   └── .env.example
│
├── docs/
│   ├── ARCHITECTURE.md
│   ├── API.md
│   ├── DATABASE.md
│   ├── AUTHENTICATION.md
│   ├── DEVELOPMENT.md
│   └── DEPLOYMENT.md
│
├── .gitignore
└── README.md
```

The structure may evolve, but module boundaries must remain clear.

---

# 3. Frontend Architecture

## 3.1 Frontend Responsibilities

The frontend is responsible for:

- Rendering the storefront.
- Rendering customer account pages.
- Rendering the admin dashboard.
- Managing user interactions.
- Form validation.
- Displaying loading and error states.
- Managing local UI state.
- Communicating with the Rust API.
- Managing client-side shopping cart interactions.
- SEO metadata and server rendering.

The frontend must not implement authoritative business logic.

For example:

- Frontend can display a calculated order total.
- Backend must independently calculate and verify the actual order total.
- Frontend can hide admin navigation from customers.
- Backend must enforce admin authorization.

## 3.2 Frontend Technology

| Technology | Responsibility |
|---|---|
| Next.js App Router | Routing and rendering |
| TypeScript | Type safety |
| Tailwind CSS | Styling |
| shadcn/ui | UI components |
| React Hook Form | Form management |
| Zod | Form validation |
| TanStack Query | Server state |
| Zustand | Client state |
| Lucide React | Icons |
| Sonner | Toast notifications |

## 3.3 Rendering Strategy

Use different rendering strategies according to the page.

| Page | Rendering |
|---|---|
| Homepage | Server rendering |
| Product listing | Server rendering |
| Product details | Server rendering |
| Category pages | Server rendering |
| Search results | Server rendering with URL parameters |
| Cart | Client rendering |
| Checkout | Client-interactive |
| Customer account | Authenticated rendering |
| Admin dashboard | Authenticated rendering |

Public product pages should be SEO-friendly.

Do not expose private customer information in publicly cached server-rendered responses.

Use appropriate cache policies and invalidation for products, inventory and other changing data.

## 3.4 Feature-Based Frontend Structure

Each major feature should own its components, hooks, types and schemas.

Example:

```text
features/
└── products/
    ├── components/
    │   ├── product-card.tsx
    │   ├── product-grid.tsx
    │   ├── product-gallery.tsx
    │   └── product-filters.tsx
    │
    ├── hooks/
    │   ├── use-products.ts
    │   └── use-product.ts
    │
    ├── schemas/
    │   └── product.schema.ts
    │
    ├── types/
    │   └── product.types.ts
    │
    └── index.ts
```

Avoid creating giant components that contain unrelated functionality.

## 3.5 Frontend API Layer

All backend requests must go through a centralized API client.

Example:

```text
services/
├── api-client.ts
├── auth.service.ts
├── product.service.ts
├── category.service.ts
├── cart.service.ts
├── order.service.ts
├── review.service.ts
└── analytics.service.ts
```

Requirements:

- Centralized API base URL.
- Consistent request headers.
- Cookie credentials enabled.
- Standard response parsing.
- Centralized error handling.
- Authentication refresh handling.
- Request cancellation where appropriate.
- Type-safe request and response interfaces.

Do not call `fetch()` directly throughout random components.

A small API client abstraction should handle requests consistently.

## 3.6 Frontend State Management

Use three categories of state.

### Server State

Managed using TanStack Query.

Examples:

- Products.
- Categories.
- Orders.
- Customer information.
- Admin analytics.
- Reviews.
- Inventory.

### Client State

Managed using Zustand.

Examples:

- Cart interface state.
- Wishlist interface state.
- Temporary UI preferences.
- Product comparison state if implemented.

The backend remains authoritative for cart pricing and inventory.

### Form State

Managed using React Hook Form and Zod.

Examples:

- Login form.
- Registration form.
- Product creation form.
- Product editing form.
- Checkout form.
- Address form.

## 3.7 Frontend Authentication

Authentication uses backend-issued HttpOnly cookies.

The browser sends cookies with API requests when configured correctly.

Do not store access or refresh tokens in localStorage or sessionStorage.

The frontend authentication layer should provide:

- Current-user retrieval.
- Login.
- Registration.
- Logout.
- Session refresh.
- Authentication loading state.
- Role-aware page rendering.

The admin layout should check authentication and role before displaying admin content.

However, frontend checks are only for user experience. The Rust backend must independently verify permissions.

## 3.8 Frontend Component Rules

- Prefer server components for static and data-driven content.
- Use client components only when interactivity requires them.
- Reuse shadcn/ui components.
- Maintain consistent design tokens.
- Keep business logic out of presentational components.
- Use reusable data tables for admin management pages.
- Implement loading, empty and error states.
- Ensure responsive layouts.
- Follow accessible HTML and keyboard navigation practices.

---

# 4. Backend Architecture

## 4.1 Backend Responsibilities

The Rust backend is the central authority for all business operations.

It handles:

- Authentication.
- Authorization.
- User management.
- Product management.
- Category management.
- Cart validation.
- Order processing.
- Inventory consistency.
- Payment verification.
- Review management.
- Coupons.
- Analytics.
- Notifications.
- Database access.
- Input validation.
- Business error handling.

## 4.2 Backend Technology

| Technology | Responsibility |
|---|---|
| Rust | Backend language |
| Axum | HTTP framework |
| Tokio | Async runtime |
| MongoDB | Database |
| Serde | Serialization |
| Validator | Request validation |
| Argon2 | Password hashing |
| jsonwebtoken | JWT operations |
| Tower HTTP | HTTP middleware |
| Tracing | Structured logging |
| Thiserror | Application errors |
| Anyhow | Application-level error context |
| Utoipa | OpenAPI documentation |

Use compatible, maintained versions of all dependencies.

## 4.3 Backend Architecture Pattern

Use a modular monolith with a layered architecture.

Every business module should generally follow this pattern:

```text
HTTP Request
     |
     v
Route
     |
     v
Middleware
     |
     v
Handler
     |
     v
Service
     |
     v
Repository
     |
     v
MongoDB
```

### Route Layer

Responsibilities:

- Register endpoints.
- Attach middleware.
- Connect routes to handlers.
- Apply authentication and role restrictions.

Routes should not contain business logic.

### Handler Layer

Responsibilities:

- Extract request data.
- Validate HTTP-level input.
- Call the appropriate service.
- Convert service results into HTTP responses.

Handlers should remain thin.

### Service Layer

Responsibilities:

- Implement business rules.
- Coordinate multiple repositories.
- Validate permissions and ownership where appropriate.
- Manage order workflows.
- Coordinate inventory operations.
- Coordinate payments.
- Manage transactions and consistency.

Business logic belongs here.

### Repository Layer

Responsibilities:

- Communicate with MongoDB.
- Execute database queries.
- Handle insert, update, delete and aggregation operations.
- Encapsulate MongoDB-specific implementation details.

Repositories must not make HTTP responses or depend on Axum handlers.

### Model Layer

Contains:

- MongoDB document structures.
- Domain entities.
- Request DTOs.
- Response DTOs.
- Enums.

Keep persistence models separate from public API response models.

## 4.4 Example Backend Module

```text
modules/
└── products/
    ├── mod.rs
    ├── routes.rs
    ├── handler.rs
    ├── service.rs
    ├── repository.rs
    ├── model.rs
    ├── dto.rs
    └── validator.rs
```

Module responsibilities:

**model.rs**
- Product document.
- Product status.
- Product image.
- Product variant.

**dto.rs**
- CreateProductRequest.
- UpdateProductRequest.
- ProductResponse.
- ProductQuery.

**repository.rs**
- Insert product.
- Find product by ID.
- Find product by slug.
- Update product.
- Archive product.
- Search products.

**service.rs**
- Validate product business rules.
- Check SKU uniqueness.
- Validate category.
- Manage image metadata.
- Create or update products.

**handler.rs**
- Handle HTTP requests.
- Extract request body and parameters.
- Call services.
- Return API responses.

**routes.rs**
- Register product routes.
- Apply appropriate authentication middleware.

The same modular structure should be used for authentication, orders, reviews and other business modules.

## 4.5 Shared Application State

Use a shared application state object.

Conceptual example:

```rust
pub struct AppState {
    pub db: mongodb::Database,
    pub config: AppConfig,
}
```

As integrations are added, the state may also contain:

- Email provider client.
- Image storage client.
- Payment provider client.
- Application configuration.
- Other reusable infrastructure clients.

Use `Arc<AppState>` or Axum's appropriate shared state mechanism.

Do not create a new MongoDB client for every request.

## 4.6 Backend Module Boundaries

| Module | Responsibilities |
|---|---|
| auth | Registration, login, JWT, refresh tokens |
| users | Customer profiles and account management |
| products | Product CRUD, search and variants |
| categories | Category hierarchy and management |
| cart | Cart operations and validation |
| orders | Checkout and order lifecycle |
| inventory | Stock reservations and movements |
| reviews | Customer reviews and admin replies |
| coupons | Discounts and promotion validation |
| payments | Payment initiation and verification |
| analytics | Revenue, sales and reporting |
| wishlist | Saved products |
| notifications | Customer and admin notifications |
| settings | Store configuration |

Modules must communicate through explicit service interfaces rather than directly modifying one another's database collections.

---

# 5. MongoDB Architecture

## 5.1 Database

Database name:

```text
cartznz
```

Primary collections:

```text
users
products
categories
orders
carts
reviews
addresses
wishlists
coupons
payments
refresh_tokens
inventory_logs
notifications
store_settings
newsletter_subscribers
```

## 5.2 Collection Ownership

| Collection | Owning module |
|---|---|
| users | users |
| products | products |
| categories | categories |
| orders | orders |
| carts | cart |
| reviews | reviews |
| addresses | users |
| wishlists | wishlist |
| coupons | coupons |
| payments | payments |
| refresh_tokens | auth |
| inventory_logs | inventory |
| notifications | notifications |
| store_settings | settings |

Only the owning module should control writes to its collections.

Other modules should interact through well-defined service interfaces.

## 5.3 Data Modeling Rules

- Use BSON ObjectId for internal references.
- Store timestamps in UTC.
- Use integer amounts for money.
- Add indexes for frequently queried fields.
- Use unique indexes for unique business identifiers.
- Keep order item snapshots.
- Avoid storing unbounded arrays inside documents.
- Use references for large or independently managed entities.
- Use soft deletion for products and important historical entities.
- Use MongoDB transactions where multi-document atomicity is required.

## 5.4 Money Representation

Use integer USD cents for all monetary amounts (e.g. $19.99 is stored as 1999).

Example:

```json
{
  "currency": "USD",
  "unit_amount": 1999,
  "quantity": 2,
  "subtotal": 3998
}
```

Never use floating-point numbers for financial calculations.

All monetary calculations must be performed on the backend.

## 5.5 Important Indexes

### Users

```javascript
{ email: 1 }
{ phone: 1 }
{ role: 1 }
```

Use partial unique indexes for optional email and phone fields.

### Products

```javascript
{ slug: 1 }
{ sku: 1 }
{ category_id: 1 }
{ status: 1 }
{ featured: 1 }
{ created_at: -1 }
```

### Orders

```javascript
{ order_number: 1 }
{ user_id: 1, created_at: -1 }
{ order_status: 1, created_at: -1 }
{ payment_status: 1 }
```

### Reviews

```javascript
{ product_id: 1, created_at: -1 }
{ user_id: 1 }
{ status: 1 }
```

Use an appropriate unique compound index for the review policy.

### Refresh Tokens

```javascript
{ token_hash: 1 }
{ user_id: 1 }
{ expires_at: 1 }
```

The expiration field should have a TTL index where appropriate.

Create and verify indexes during database initialization or through versioned database scripts.

---

# 6. Authentication Architecture

## 6.1 Authentication Method

Cartznz uses custom JWT authentication.

Password hashing:

```text
Argon2id
```

Token signing:

```text
JWT
```

Use a strong signing algorithm and securely managed secrets.

Do not create a custom cryptographic algorithm.

## 6.2 Token Strategy

Two tokens are required:

| Token | Lifetime | Purpose |
|---|---|---|
| Access Token | 15 minutes | API authentication |
| Refresh Token | 7 days initially | Renew access token |

Production lifetimes should be configurable.

Use secure HttpOnly cookies.

Recommended cookie properties:

```text
HttpOnly = true
Secure = true
SameSite = Lax
Path = /
```

Cookie domain and SameSite settings must be configured according to the actual frontend and API deployment domains.

## 6.3 JWT Payload

Example:

```json
{
  "sub": "user_object_id",
  "role": "customer",
  "iss": "cartznz-api",
  "aud": "cartznz-frontend",
  "iat": 1796300000,
  "exp": 1796300900,
  "jti": "unique-token-id",
  "token_type": "access"
}
```

Do not include:

- Passwords.
- Password hashes.
- Phone numbers.
- Addresses.
- Payment information.
- Sensitive customer information.

## 6.4 Authentication Flow

```mermaid
sequenceDiagram
    participant U as User
    participant F as Next.js
    participant B as Rust API
    participant M as MongoDB

    U->>F: Submit login form
    F->>B: POST /auth/login
    B->>M: Find user
    M-->>B: User document
    B->>B: Verify Argon2 password
    B->>B: Generate access JWT
    B->>B: Generate refresh token
    B->>M: Store refresh token hash
    B-->>F: Set HttpOnly cookies
    F-->>U: Login successful

    U->>F: Request protected data
    F->>B: API request with cookies
    B->>B: Verify access JWT
    B->>M: Fetch required data
    M-->>B: Data
    B-->>F: JSON response
```

## 6.5 Refresh Token Rotation

When an access token expires:

1. Frontend calls `/api/v1/auth/refresh`.
2. Backend reads the refresh token from its cookie.
3. Backend verifies its signature and expiration.
4. Backend checks its hashed token record.
5. Backend checks that the session has not been revoked.
6. Backend invalidates the old refresh token.
7. Backend generates a new access token and refresh token.
8. Backend stores the new refresh token hash.
9. Backend returns new secure cookies.

Detect refresh token reuse and revoke the associated token family when appropriate.

Use an atomic database operation or transaction to prevent concurrent refresh requests from creating multiple valid token generations.

## 6.6 Role-Based Authorization

Supported roles:

```rust
pub enum UserRole {
    Customer,
    Admin,
}
```

Authorization must be enforced in the backend.

Never trust a role value received from a client request.

---

# 7. API Architecture

## 7.1 API Versioning

Base URL:

```text
/api/v1
```

All business APIs must use this prefix.

## 7.2 Route Organization

```text
/api/v1
│
├── auth
├── users
├── products
├── categories
├── cart
├── orders
├── reviews
├── wishlist
├── addresses
├── coupons
├── payments
├── notifications
│
└── admin
    ├── dashboard
    ├── products
    ├── categories
    ├── orders
    ├── customers
    ├── reviews
    ├── inventory
    ├── coupons
    ├── analytics
    └── settings
```

## 7.3 API Response Convention

Success:

```json
{
  "success": true,
  "message": "Product retrieved successfully",
  "data": {}
}
```

Error:

```json
{
  "success": false,
  "message": "Something went wrong",
  "error": {
    "code": "INTERNAL_SERVER_ERROR",
    "details": []
  }
}
```

Paginated response:

```json
{
  "success": true,
  "message": "Products retrieved",
  "data": {
    "items": [],
    "pagination": {
      "page": 1,
      "limit": 20,
      "total_items": 100,
      "total_pages": 5
    }
  }
}
```

Use consistent HTTP status codes:

| Status | Meaning |
|---|---|
| 200 | Successful request |
| 201 | Resource created |
| 204 | Successful request without response body |
| 400 | Invalid request |
| 401 | Unauthenticated |
| 403 | Forbidden |
| 404 | Resource not found |
| 409 | Conflict |
| 422 | Validation error |
| 429 | Rate limit exceeded |
| 500 | Internal server error |

## 7.4 API Documentation

Use OpenAPI documentation through Utoipa.

The API documentation should contain:

- Endpoint descriptions.
- HTTP methods.
- Authentication requirements.
- Request schemas.
- Response schemas.
- Error responses.
- Pagination information.
- Example requests.

The OpenAPI document should be generated from the actual Rust API implementation where practical.

---

# 8. Order Processing Architecture

Order processing is a critical business domain.

It must be implemented carefully to avoid duplicate orders, incorrect prices and inventory inconsistencies.

## 8.1 Order Lifecycle

```mermaid
stateDiagram-v2
    [*] --> Pending
    Pending --> Confirmed
    Pending --> Cancelled

    Confirmed --> Processing
    Confirmed --> Cancelled

    Processing --> Shipped
    Processing --> Cancelled

    Shipped --> Delivered
    Shipped --> Returned

    Delivered --> Returned
    Delivered --> Refunded

    Cancelled --> [*]
    Returned --> Refunded
    Refunded --> [*]
```

The backend must enforce allowed transitions.

Order status and payment status must be separate.

## 8.2 Order Creation Flow

```mermaid
flowchart TD
    A[Customer Checkout] --> B[Authenticate Customer]
    B --> C[Validate Cart]
    C --> D[Fetch Current Product Prices]
    D --> E[Check Inventory]
    E --> F[Validate Coupon]
    F --> G[Calculate Shipping]
    G --> H[Calculate Final Amount]
    H --> I[Reserve Inventory]
    I --> J[Create Order]
    J --> K[Return Order Confirmation]
```

## 8.3 Business Rules

- Never trust frontend prices.
- Never trust frontend discount amounts.
- Never trust frontend shipping calculations.
- Always verify product availability.
- Generate order numbers on the backend.
- Store immutable purchase snapshots.
- Use idempotency keys for checkout.
- Record order status history.
- Track who changed order status.
- Prevent invalid status transitions.
- Handle inventory restoration correctly.

## 8.4 Inventory Consistency

Inventory must support safe concurrent purchasing.

Example:

```text
Available quantity = 10

Customer A requests 7.
Customer B requests 5.

Only one reservation may succeed.
The other must receive an insufficient-stock response.
```

Use conditional atomic updates or MongoDB transactions.

Do not perform a separate stock read and unconditional stock update.

## 8.5 Inventory Reservation

For online payments:

- Reserve stock during checkout.
- Give reservations a configurable expiration.
- Confirm reservations after verified payment.
- Release reservations after failed or expired payments.

For Stripe payments:

- Reserve stock when checkout creates the Payment Intent.
- Avoid allowing indefinite payment-pending orders to block inventory — expire reservations after a configurable window.
- Confirm the reservation only when Stripe's webhook confirms payment; release it on failure, cancellation, or expiry.
- Restore stock after eligible cancellations and refunds.

Every inventory change must create an inventory movement record.

---

# 9. Payment Architecture

Payments are processed exclusively through Stripe. Keep the Stripe integration behind a thin provider module so its API details stay in one place.

```text
infrastructure/
└── payment/
    ├── mod.rs
    ├── provider.rs
    └── stripe.rs
```

Define a common payment provider interface.

Responsibilities:

- Initiate payments.
- Verify transactions.
- Process webhooks.
- Handle payment failures.
- Handle refunds.
- Reconcile payment status.

Supported methods (all through Stripe):

- Card payments (Stripe Payment Intents).
- Apple Pay and Google Pay, when enabled in Stripe.

## 9.1 Payment Security

- Never trust frontend payment confirmation.
- Verify payments on the backend.
- Verify provider webhook signatures.
- Validate transaction references.
- Prevent duplicate webhook processing.
- Use idempotent payment processing.
- Store payment records independently of orders.
- Never store card numbers or CVV values.

Payment and order status must be updated through controlled backend workflows.

---

# 10. Product Review Architecture

Reviews are associated with:

- Product.
- Customer.
- Order.
- Rating.
- Review text.
- Review status.
- Admin reply.

Review statuses:

```text
pending
approved
rejected
hidden
```

Rules:

1. Only authenticated customers can submit reviews.
2. Verified purchase should be required for public reviews.
3. A customer can review a product according to the configured review policy.
4. Customers can edit their own reviews.
5. Admins can moderate reviews.
6. Admins can reply to reviews.
7. Admin replies must include admin ID and timestamp.
8. Public product pages only display approved reviews.
9. Rating aggregates must be updated consistently.

Avoid allowing customers to modify admin replies.

---

# 11. Analytics Architecture

Analytics calculations must be implemented on the backend.

The frontend must only render the results returned by analytics APIs.

## 11.1 Core Metrics

### Revenue

```text
Gross Merchandise Sales =
Sum of qualifying order item subtotals before discounts

Net Merchandise Sales =
Gross Merchandise Sales
- Discounts
- Merchandise Refunds
```

Keep shipping income, taxes, payment fees and refunds separately identifiable.

Define revenue recognition rules clearly. For an operational sales dashboard, delivered orders can be used as a primary sales metric, but accounting reports should follow a consistent financial policy.

### Total Orders

Count qualifying orders according to the selected order status and reporting period.

### Average Order Value

```text
AOV = Qualifying Net Sales / Qualifying Orders
```

### Units Sold

```text
Units Sold =
Fulfilled Quantity - Returned Quantity
```

## 11.2 Analytics Endpoints

```text
GET /api/v1/admin/analytics/overview
GET /api/v1/admin/analytics/revenue
GET /api/v1/admin/analytics/orders
GET /api/v1/admin/analytics/products
GET /api/v1/admin/analytics/customers
GET /api/v1/admin/analytics/top-products
```

Support date filtering.

Example:

```text
GET /api/v1/admin/analytics/revenue?period=30d
```

For large datasets, consider daily aggregation documents and scheduled background jobs.

Do not create an analytics microservice for the MVP.

---

# 12. File Storage Architecture

Product images must not be stored directly inside MongoDB documents as large binary payloads.

Use Cloudinary or an S3-compatible object storage provider.

## 12.1 Image Upload Flow

```mermaid
sequenceDiagram
    participant A as Admin
    participant F as Next.js
    participant B as Rust API
    participant S as Image Storage
    participant M as MongoDB

    A->>F: Select product image
    F->>B: Request upload authorization
    B->>B: Verify admin role
    B->>S: Generate upload authorization
    B-->>F: Upload authorization
    F->>S: Upload image
    S-->>F: Image URL and asset ID
    F->>B: Submit product with image metadata
    B->>B: Validate image metadata
    B->>M: Save product
    M-->>B: Product saved
    B-->>F: Success
```

## 12.2 Image Rules

- Validate file MIME type.
- Validate file size.
- Restrict supported formats.
- Generate unique object identifiers.
- Do not trust filenames.
- Use image optimization.
- Store asset identifiers.
- Prevent unauthorized uploads.
- Clean up unused images.
- Avoid exposing storage secrets.

Recommended formats:

- WebP.
- AVIF.
- JPEG.
- PNG.

---

# 13. Security Architecture

Security must be implemented at every application layer.

## 13.1 Authentication Security

- Argon2id password hashing.
- Secure JWT signing.
- Short-lived access tokens.
- Refresh token rotation.
- Refresh token revocation.
- Login rate limiting.
- Password reset token expiration.
- Session invalidation.

## 13.2 API Security

- HTTPS only in production.
- Strict CORS allowlist.
- Request body size limits.
- Input validation.
- NoSQL injection prevention.
- Rate limiting.
- Secure headers.
- Consistent error responses.
- Authentication and authorization middleware.

## 13.3 Cookie Security

- HttpOnly.
- Secure.
- Appropriate SameSite policy.
- Correct cookie domain.
- CSRF protection for state-changing requests.

If the frontend and backend are deployed on different sites, cookie and CSRF behavior must be tested explicitly.

## 13.4 Admin Security

- Admin registration disabled.
- Secure initial admin provisioning.
- Strong password requirements.
- Admin endpoint authorization.
- Admin activity logging.
- Account blocking.
- Session revocation.

## 13.5 Audit Logging

Record important admin actions:

- Product creation.
- Product updates.
- Product archival.
- Order status changes.
- Refunds.
- Inventory adjustments.
- Review moderation.
- Customer account blocking.
- Store configuration changes.

Each audit event should contain:

```text
actor_id
action
resource_type
resource_id
changes_summary
timestamp
request_id
```

Never store passwords, tokens or other secrets in audit logs.

---

# 14. Error Handling Architecture

Use centralized application errors.

Suggested structure:

```text
common/
└── errors/
    ├── mod.rs
    ├── app_error.rs
    └── error_code.rs
```

Example:

```rust
pub enum AppError {
    Validation(String),
    Unauthorized,
    Forbidden,
    NotFound(String),
    Conflict(String),
    InsufficientStock,
    Database(String),
    Internal(String),
}
```

Map errors into consistent HTTP responses.

Do not expose internal database errors, stack traces or secrets to clients.

Log detailed errors internally with a request ID.

---

# 15. Logging and Monitoring

Use `tracing` for backend logging.

Log important events:

- Application startup.
- Database connection.
- Authentication failures.
- API errors.
- Order creation.
- Payment processing.
- Inventory adjustments.
- Admin activities.
- External service failures.

Include:

- Timestamp.
- Log level.
- Request ID.
- Route.
- Status code.
- Execution duration.

Do not log passwords, JWTs, refresh tokens or payment secrets.

Health endpoints:

```text
GET /health
GET /ready
```

`/health` checks whether the application process is alive.

`/ready` checks whether required dependencies, including MongoDB, are available.

---

# 16. Performance Architecture

## 16.1 Frontend Performance

- Use Next.js server rendering for public product pages.
- Optimize images.
- Lazy-load non-critical components.
- Use appropriate caching.
- Avoid unnecessary client components.
- Minimize JavaScript bundles.
- Use pagination.
- Prevent unnecessary rerenders.

## 16.2 Backend Performance

- Reuse MongoDB clients.
- Use indexes.
- Use asynchronous database operations.
- Paginate large results.
- Limit API response payloads.
- Avoid N+1 query patterns.
- Use aggregation pipelines for reporting.
- Avoid blocking operations inside async handlers.
- Configure connection pool limits.

## 16.3 Caching

Potential caching targets:

- Product categories.
- Published product information.
- Homepage banners.
- Store settings.
- Public product listing results.

Do not publicly cache:

- Customer profiles.
- Private orders.
- Cart data.
- Admin analytics without appropriate authorization.

Invalidate product and category caches after relevant admin updates.

---

# 17. Environment Configuration

## 17.1 Frontend

`.env.example`

```env
NEXT_PUBLIC_APP_URL=http://localhost:3000
BACKEND_API_URL=http://localhost:8080/api/v1
```

`BACKEND_API_URL` is a **server-only** variable (no `NEXT_PUBLIC_` prefix): the frontend uses a BFF pattern — all API calls go through Next.js Server Actions backed by a server-only client — so the backend URL is never inlined into the browser bundle or visible to visitors.

## 17.2 Backend

`.env.example`

```env
APP_ENV=development

SERVER_HOST=127.0.0.1
SERVER_PORT=8080

MONGODB_URI=mongodb://localhost:27017
MONGODB_DATABASE=cartznz

JWT_ACCESS_SECRET=replace_me
JWT_REFRESH_SECRET=replace_me

ACCESS_TOKEN_EXPIRY=900
REFRESH_TOKEN_EXPIRY=604800

FRONTEND_URL=http://localhost:3000

COOKIE_SECURE=false
COOKIE_SAME_SITE=lax

CLOUDINARY_CLOUD_NAME=
CLOUDINARY_API_KEY=
CLOUDINARY_API_SECRET=

EMAIL_PROVIDER_API_KEY=

STRIPE_SECRET_KEY=
STRIPE_WEBHOOK_SECRET=
NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY=
```

Production secrets must be stored in a secure secrets manager.

Never commit `.env` files.

Validate all required environment variables at startup.

---

# 18. Deployment Architecture

Recommended production architecture:

```mermaid
flowchart TD
    U[Customers and Admins]
    U --> CDN[CDN / HTTPS]
    CDN --> FE[Next.js on Vercel]
    FE --> API[Rust Axum Backend]
    API --> DB[(MongoDB Atlas)]
    API --> IMG[Cloudinary / S3]
    API --> MAIL[Email Provider]
    API --> PAY[Payment Provider]
    API --> MON[Monitoring]
```

Recommended services:

| Component | Service |
|---|---|
| Frontend | Vercel |
| Backend | Railway, Fly.io or VPS |
| Database | MongoDB Atlas |
| Images | Cloudinary |
| Domain | Cloudflare (or any global registrar) |
| Email | Resend |
| Monitoring | Sentry |

Production requirements:

- HTTPS.
- Secure cookies.
- Correct CORS configuration.
- Database backups.
- Database access restrictions.
- Environment secrets.
- Error monitoring.
- Application health checks.
- Deployment rollback strategy.

---

# 19. Testing Architecture

## 19.1 Frontend Testing

Recommended tools:

- Vitest.
- React Testing Library.
- Playwright.

Test:

- Login and registration.
- Product browsing.
- Search and filtering.
- Cart operations.
- Checkout.
- Admin product management.
- Order management.
- Review submission.
- Responsive behavior.

## 19.2 Backend Testing

Use:

- Rust unit tests.
- Axum integration tests.
- MongoDB integration tests.

Test:

- Authentication.
- JWT validation.
- Role authorization.
- Product CRUD.
- Order creation.
- Inventory concurrency.
- Payment verification.
- Coupon validation.
- Review moderation.
- Analytics calculations.

## 19.3 Critical Integration Tests

1. Customer cannot access admin endpoints.
2. Admin can create products.
3. Customer cannot modify product inventory.
4. Customers cannot access other customers' orders.
5. Duplicate checkout requests do not create duplicate orders.
6. Concurrent orders cannot oversell inventory.
7. Repeated payment webhooks do not duplicate payment processing.
8. Invalid order transitions are rejected.
9. Historical orders retain original product prices.
10. Refresh token reuse is detected and handled.

---

# 20. Development Workflow

Development must proceed in controlled stages.

## Phase 1: Foundation

- Initialize frontend.
- Initialize backend.
- Configure MongoDB.
- Configure Axum.
- Configure application state.
- Configure centralized errors.
- Establish API response conventions.

## Phase 2: Authentication

- User registration.
- Login.
- Password hashing.
- JWT generation.
- Refresh token rotation.
- Authentication middleware.
- Admin authorization.

## Phase 3: Catalog

- Categories.
- Products.
- Product variants.
- Image uploads.
- Product search.
- Filtering and sorting.

## Phase 4: Shopping

- Cart.
- Addresses.
- Checkout.
- Order creation.
- Inventory management.
- Stripe payment flow (Payment Intent, webhook confirmation, refunds).

## Phase 5: Administration

- Admin dashboard.
- Product management.
- Order management.
- Customer management.
- Review management.
- Inventory management.

## Phase 6: Analytics

- Revenue reporting.
- Sales reporting.
- Order statistics.
- Product performance.
- Customer statistics.

## Phase 7: Production

- Testing.
- Security audit.
- Performance optimization.
- SEO.
- Deployment.
- Monitoring.
- Backups.

---

# 21. Coding Standards and Architecture Rules

All developers and AI coding agents must follow these rules.

## Frontend Rules

1. Use TypeScript.
2. Use Next.js App Router.
3. Use shadcn/ui for common UI components.
4. Keep components reusable.
5. Use feature-based organization.
6. Keep API calls inside the service layer.
7. Use TanStack Query for server state.
8. Use Zustand for client state.
9. Use React Hook Form and Zod for forms.
10. Avoid unnecessary client components.
11. Never access MongoDB from frontend.
12. Never expose backend secrets.
13. Do not trust frontend calculations for money or stock.

## Backend Rules

1. Use Rust and Axum.
2. Follow modular monolith architecture.
3. Keep handlers thin.
4. Keep business logic in service modules.
5. Keep MongoDB queries in repositories.
6. Use DTOs for API requests and responses.
7. Validate all untrusted input.
8. Use centralized error handling.
9. Use typed identifiers where practical.
10. Use asynchronous operations.
11. Enforce role-based authorization.
12. Never trust frontend-supplied prices.
13. Never allow unsafe inventory updates.
14. Never expose internal errors to clients.
15. Add tests for critical business logic.

## Database Rules

1. Use MongoDB.
2. Use ObjectId for internal references.
3. Use integer monetary values.
4. Store timestamps in UTC.
5. Add appropriate indexes.
6. Preserve historical order snapshots.
7. Use transactions where needed.
8. Use atomic inventory operations.
9. Avoid unbounded document arrays.
10. Archive historical products instead of destructively deleting them.

## General Rules

1. Do not introduce microservices for the MVP.
2. Do not duplicate business logic between frontend and backend.
3. Do not introduce dependencies without a clear reason.
4. Do not change the architecture without updating documentation.
5. Do not break existing API contracts without versioning or migration.
6. Write tests for important features.
7. Keep documentation synchronized with implementation.
8. Do not implement unfinished features as if they were production-ready.

---

# 22. Architecture Decision Records

The following decisions establish the initial architecture.

| Decision | Selected approach | Reason |
|---|---|---|
| Application architecture | Modular monolith | Simpler development and deployment |
| Frontend framework | Next.js | SEO and server rendering |
| UI system | shadcn/ui | Reusable and customizable components |
| Backend language | Rust | Performance and type safety |
| HTTP framework | Axum | Async and modular routing |
| Database | MongoDB | Flexible document data model |
| Authentication | Custom JWT | Full authentication flow control |
| Password hashing | Argon2id | Secure password storage |
| API architecture | REST | Clear frontend/backend separation |
| State management | TanStack Query + Zustand | Separate server and client state |
| Image storage | Cloudinary/S3 | External media storage |
| Deployment | Separate frontend/backend | Independent deployments |

Future architectural changes must be documented with:

- Decision title.
- Context.
- Alternatives considered.
- Chosen approach.
- Consequences.

---

# 23. Final Architecture Summary

Cartznz will use a two-application architecture:

```text
CARTZNZ
│
├── FRONTEND
│   ├── Next.js
│   ├── TypeScript
│   ├── shadcn/ui
│   ├── Tailwind CSS
│   ├── TanStack Query
│   └── Zustand
│
└── BACKEND
    ├── Rust
    ├── Axum
    ├── Tokio
    ├── MongoDB
    ├── JWT Authentication
    ├── Argon2id
    ├── Modular Business Services
    └── REST API
```

The backend is the single source of truth for:

- Authentication.
- Authorization.
- Product prices.
- Inventory.
- Orders.
- Payments.
- Discounts.
- Reviews.
- Revenue.
- Analytics.

The frontend is responsible for presenting information and collecting user input.

The architecture should remain simple, secure, maintainable and extensible.

**Primary objective:** Build a reliable commercial e-commerce platform with a clean separation between frontend presentation and backend business logic.
