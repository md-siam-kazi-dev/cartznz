# CARTZNZ — UI/UX DESIGN SYSTEM & DESIGN SPECIFICATION

**Project:** Cartznz  
**Document:** DESIGN.md  
**Version:** 1.0.0  
**Platform:** Web Application  
**Design Approach:** Modern, Minimal, Premium E-commerce  
**Frontend:** Next.js, TypeScript, Tailwind CSS, shadcn/ui  
**Icons:** Lucide React  
**Primary Currency:** USD ($) — global store, USD only  
**Payments:** Stripe only  
**Target Devices:** Desktop, Tablet, Mobile

---

# 1. Design Vision

## 1.1 Overview

Cartznz is a modern single-vendor e-commerce platform.

The design must create a shopping experience that feels:

- Modern.
- Premium.
- Minimal.
- Trustworthy.
- Fast.
- Easy to navigate.
- Conversion-focused.

The interface should avoid unnecessary visual complexity.

Customers should be able to discover products, understand product information, add items to their cart, and complete checkout with minimal friction.

The admin dashboard should prioritize operational efficiency, data readability, and easy management of store activities.

## 1.2 Design Philosophy

Follow these design principles:

1. **Simplicity:** Avoid unnecessary visual elements.
2. **Consistency:** Reuse the same design patterns throughout the application.
3. **Clarity:** Important information must be immediately recognizable.
4. **Accessibility:** Interfaces must be usable by people with different abilities.
5. **Responsiveness:** Every page must work on mobile, tablet, and desktop.
6. **Performance:** Avoid unnecessary animations and oversized assets.
7. **Conversion:** Important shopping actions must be easy to discover.
8. **Trust:** Display clear prices, shipping information, reviews, and order details.

## 1.3 Visual Direction

The visual identity should combine a premium retail appearance with a clean technology-inspired interface.

Reference characteristics:

- White and neutral backgrounds.
- Strong dark typography.
- Subtle borders.
- Carefully spaced content.
- Large product photography.
- Rounded but not excessively rounded cards.
- Clear CTA buttons.
- Minimal decorative effects.

Avoid:

- Excessive gradients.
- Too many accent colors.
- Excessive shadows.
- Glassmorphism everywhere.
- Unnecessary animations.
- Oversized dashboard cards.
- Inconsistent corner radii.
- Random icon styles.

---

# 2. Brand Identity

## 2.1 Brand Name

CARTZNZ

## 2.2 Brand Personality

The brand should communicate:

- Reliability.
- Simplicity.
- Convenience.
- Modern shopping.
- Product quality.
- Customer confidence.

## 2.3 Logo Direction

The Cartznz logo should be simple and recognizable.

Recommended direction:

- A custom shopping cart symbol.
- Minimal geometric construction.
- Strong typography.
- A compact symbol suitable for favicon and mobile navigation.
- Wordmark and icon should work independently.

Logo variations:

1. Primary horizontal logo.
2. Icon-only logo.
3. Dark logo.
4. Light logo.
5. Monochrome logo.

Logo rules:

- Never distort the logo.
- Maintain clear space.
- Do not add unnecessary effects.
- Maintain adequate contrast.
- Use SVG for the main logo whenever possible.

Suggested logo assets:

```text
public/
└── brand/
    ├── logo.svg
    ├── logo-dark.svg
    ├── logo-light.svg
    ├── logo-icon.svg
    └── favicon.svg
```

---

# 3. Global Design System

## 3.1 Color Palette

Use a neutral-first color system.

### Primary Colors

| Token | Hex | Usage |
|---|---|---|
| Primary | #171717 | Main buttons and primary actions |
| Primary Foreground | #FFFFFF | Text on primary elements |
| Background | #FFFFFF | Main application background |
| Foreground | #171717 | Primary text |
| Secondary | #F5F5F5 | Secondary surfaces |
| Secondary Foreground | #404040 | Secondary text |
| Muted | #F5F5F5 | Muted backgrounds |
| Muted Foreground | #737373 | Supporting text |
| Border | #E5E5E5 | Borders and separators |
| Input | #E5E5E5 | Input borders |
| Ring | #A3A3A3 | Focus outline |

### Semantic Colors

| Token | Hex | Usage |
|---|---|---|
| Success | #16A34A | Successful operations |
| Warning | #D97706 | Warnings |
| Destructive | #DC2626 | Errors and destructive actions |
| Info | #2563EB | Informational messages |

### Product Status Colors

| Status | Background | Text |
|---|---|---|
| Published | #DCFCE7 | #166534 |
| Draft | #F3F4F6 | #374151 |
| Out of stock | #FEE2E2 | #991B1B |
| Low stock | #FEF3C7 | #92400E |
| Pending | #FEF3C7 | #92400E |
| Processing | #DBEAFE | #1E40AF |
| Shipped | #E0E7FF | #3730A3 |
| Delivered | #DCFCE7 | #166534 |
| Cancelled | #FEE2E2 | #991B1B |

Status colors must always be accompanied by readable text, not color alone.

## 3.2 Dark Mode

Dark mode is optional for the first release.

If implemented, use semantic design tokens rather than hardcoded colors.

Suggested dark palette:

| Token | Hex |
|---|---|
| Background | #0A0A0A |
| Foreground | #FAFAFA |
| Card | #171717 |
| Secondary | #262626 |
| Muted | #262626 |
| Muted Foreground | #A3A3A3 |
| Border | #303030 |
| Primary | #FAFAFA |
| Primary Foreground | #171717 |

The storefront and admin dashboard must use the same token definitions while allowing different visual compositions.

---

# 4. Typography System

Use **Geist Sans** as the primary font.

Fallback:

```css
font-family: Arial, Helvetica, sans-serif;
```

Recommended typography scale:

| Element | Desktop | Mobile | Weight |
|---|---:|---:|---|
| Display | 56px | 36px | 700 |
| H1 | 40px | 30px | 700 |
| H2 | 32px | 26px | 600 |
| H3 | 24px | 22px | 600 |
| H4 | 20px | 18px | 600 |
| Body Large | 18px | 16px | 400 |
| Body | 16px | 14px | 400 |
| Small | 14px | 13px | 400 |
| Caption | 12px | 12px | 400 |

Typography rules:

- Use consistent heading hierarchy.
- Avoid excessively small text.
- Use medium or semibold weight for product names.
- Use tabular numerals for prices and dashboard metrics.
- Keep line height comfortable.
- Use readable paragraph widths.

Recommended line heights:

```text
Headings: 1.2
Body: 1.5
Small text: 1.4
```

---

# 5. Spacing and Layout System

Use a consistent 4px-based spacing scale.

| Token | Value |
|---|---:|
| 1 | 4px |
| 2 | 8px |
| 3 | 12px |
| 4 | 16px |
| 5 | 20px |
| 6 | 24px |
| 8 | 32px |
| 10 | 40px |
| 12 | 48px |
| 16 | 64px |
| 20 | 80px |
| 24 | 96px |

## 5.1 Container Width

Main storefront container:

```css
max-width: 1440px;
width: calc(100% - 48px);
margin-inline: auto;
```

Mobile:

```css
width: calc(100% - 32px);
```

## 5.2 Responsive Breakpoints

Use Tailwind breakpoints:

| Device | Width |
|---|---|
| Mobile | Below 640px |
| Large mobile | 640px–767px |
| Tablet | 768px–1023px |
| Laptop | 1024px–1279px |
| Desktop | 1280px–1535px |
| Large desktop | 1536px+ |

All layouts must be tested at intermediate widths, not just breakpoint boundaries.

## 5.3 Border Radius

| Element | Radius |
|---|---|
| Buttons | 8px |
| Inputs | 8px |
| Cards | 12px |
| Dialogs | 16px |
| Product images | 10px |
| Large sections | 16px |
| Badges | 999px |

## 5.4 Shadows

Use subtle shadows.

```css
--shadow-sm: 0 1px 2px rgba(0, 0, 0, 0.05);
--shadow-md: 0 4px 12px rgba(0, 0, 0, 0.06);
--shadow-lg: 0 12px 32px rgba(0, 0, 0, 0.08);
```

Prefer borders over shadows for most cards and dashboard elements.

---

# 6. Component Design Standards

Use shadcn/ui as the primary component foundation.

Required reusable components:

```text
components/
├── ui/
├── shared/
│   ├── logo.tsx
│   ├── container.tsx
│   ├── page-header.tsx
│   ├── loading-spinner.tsx
│   ├── empty-state.tsx
│   ├── error-state.tsx
│   ├── confirm-dialog.tsx
│   ├── search-input.tsx
│   └── price-display.tsx
│
├── storefront/
│   ├── navbar.tsx
│   ├── footer.tsx
│   ├── product-card.tsx
│   ├── product-grid.tsx
│   ├── category-card.tsx
│   ├── hero-section.tsx
│   ├── product-rating.tsx
│   └── newsletter-section.tsx
│
├── account/
│   ├── account-sidebar.tsx
│   ├── order-card.tsx
│   ├── address-card.tsx
│   └── profile-form.tsx
│
└── admin/
    ├── admin-sidebar.tsx
    ├── admin-header.tsx
    ├── stats-card.tsx
    ├── data-table.tsx
    ├── status-badge.tsx
    ├── date-filter.tsx
    ├── chart-card.tsx
    ├── product-form.tsx
    └── order-details.tsx
```

Component rules:

- Components must have a single clear responsibility.
- Avoid duplicated UI implementations.
- Use consistent component variants.
- Support loading and disabled states.
- Use semantic HTML.
- Provide accessible labels.
- Use consistent spacing.
- Keep data-fetching logic outside presentational components when practical.

---

# 7. Storefront Design

The storefront is the public-facing shopping experience.

It must prioritize product discovery and purchase conversion.

## 7.1 Storefront Layout

```text
Storefront Layout
│
├── Announcement Bar
├── Header / Navbar
├── Main Content
│   └── Current Page
├── Newsletter Section
└── Footer
```

The announcement bar can display:

- Free shipping promotions.
- Seasonal campaigns.
- Discount announcements.
- Important store notices.

It must be configurable by the admin in a future settings module.

## 7.2 Navigation Bar

The navbar should contain:

Left:

- Cartznz logo.

Center:

- Home.
- Shop.
- Categories.
- New Arrivals.
- Offers.

Right:

- Search.
- Account.
- Wishlist.
- Shopping cart.

Desktop navigation should be clean and horizontally aligned.

Mobile navigation should use:

- Compact logo.
- Search action.
- Cart action.
- Mobile menu drawer.

The cart icon should display the current item count.

Navigation must have visible hover, active, and focus states.

## 7.3 Homepage

### Section 1: Hero Banner

Purpose: Communicate the store's primary promotional message.

Content:

- Strong headline.
- Short description.
- Primary shopping CTA.
- Secondary CTA where appropriate.
- High-quality promotional image.

Recommended layout:

```text
-----------------------------------------
|                                       |
|  Discover products                    |
|  worth shopping for.                  |
|                                       |
|  Explore our latest collection.       |
|                                       |
|  [Shop Now] [Explore Categories]      |
|                                       |
|                         Hero Image    |
|                                       |
-----------------------------------------
```

Design requirements:

- Large headline.
- Clear CTA.
- Responsive image positioning.
- Avoid text over busy images.
- Do not use a carousel by default.

### Section 2: Category Showcase

Display popular categories using image-based cards.

Each category card:

- Category image.
- Category name.
- Optional product count.
- Clickable navigation.

Desktop: 4–6 columns depending on content.

Mobile: 2 columns.

### Section 3: Featured Products

Display selected products.

Each product card must include:

- Product image.
- Product name.
- Price.
- Discounted price where applicable.
- Rating.
- Wishlist action.
- Optional discount badge.
- Add-to-cart action.

### Section 4: New Arrivals

Show recently published products.

Use the same product card design.

### Section 5: Promotional Banner

Display seasonal or promotional campaigns.

### Section 6: Best Sellers

Show popular products using actual sales data.

Do not invent popularity labels.

### Section 7: Customer Trust

Display:

- Customer reviews.
- Secure checkout information.
- Delivery information.
- Return policy highlights.

### Section 8: Newsletter

Provide email subscription.

Keep the form simple and explain how customer emails will be used.

### Section 9: Footer

Footer columns:

**Shop**
- All Products.
- Categories.
- New Arrivals.
- Offers.

**Customer Service**
- Contact Us.
- Shipping Policy.
- Return Policy.
- FAQ.

**Company**
- About Us.
- Privacy Policy.
- Terms and Conditions.

**Social**
- Facebook.
- Instagram.
- YouTube.

Include copyright information and payment method information where applicable.

---

# 8. Product Listing Page Design

## 8.1 Page Layout

```text
------------------------------------------
Breadcrumb
Page Title
Description
------------------------------------------
| Filters       | Product Grid            |
|               |                          |
| Category      | Product  Product Product|
| Price         | Product  Product Product|
| Rating        | Product  Product Product|
| Availability  |                          |
------------------------------------------
Pagination
```

## 8.2 Product Grid

| Screen | Columns |
|---|---:|
| Mobile | 2 |
| Tablet | 3 |
| Laptop | 3 |
| Desktop | 4 |
| Wide desktop | 4–5 |

Use responsive grids and consistent card proportions.

## 8.3 Product Card

Product card structure:

```text
┌──────────────────────────┐
│                          │
│      Product Image       │
│                          │
│  [Discount]       [♡]    │
├──────────────────────────┤
│ Product Name             │
│ ★ 4.5 (20 reviews)       │
│                          │
│ $19.99   $24.99          │
│                          │
│ [Add to Cart]            │
└──────────────────────────┘
```

Interaction rules:

- Clicking image opens product details.
- Clicking product title opens product details.
- Wishlist button updates wishlist.
- Add-to-cart adds the selected item.
- Buttons must not trigger the parent card navigation.
- Display out-of-stock state clearly.
- Use image aspect ratio consistently.

## 8.4 Filtering

Desktop:

- Sidebar filters.

Mobile:

- Filter button opens a bottom sheet or drawer.

Filtering must include:

- Category.
- Price range.
- Availability.
- Rating.
- Discount.

Active filters should appear as removable chips.

Sorting options:

- Recommended.
- Newest.
- Price low to high.
- Price high to low.
- Best selling.
- Highest rated.

Maintain filter state in URL query parameters where practical.

---

# 9. Product Details Page

## 9.1 Layout

Desktop:

```text
------------------------------------------------
Breadcrumb

| Product Gallery        | Product Information |
|                         |                     |
| Main Image              | Product Name        |
|                         | Rating              |
| Thumbnail Gallery       | Price               |
|                         | Description         |
|                         | Variants             |
|                         | Quantity             |
|                         | Add to Cart          |
|                         | Buy Now              |
------------------------------------------------

Product Description
Specifications
Customer Reviews
Related Products
```

Mobile:

- Product gallery first.
- Product information below.
- Sticky add-to-cart bar where appropriate.

## 9.2 Product Gallery

Features:

- Main product image.
- Thumbnail navigation.
- Zoom interaction.
- Image loading placeholder.
- Responsive image sizes.
- Accessible image descriptions.

## 9.3 Pricing Display

Example:

```text
$19.99
$24.99
Save 20%
```

Rules:

- Current price must be visually prominent.
- Original price should be crossed out.
- Discount percentage must be calculated by the backend or derived from validated prices.
- Never display misleading discounts.

## 9.4 Variant Selection

Variants can include:

- Size.
- Color.
- Material.
- Model.

Each selection must clearly display availability.

The Add to Cart button must remain disabled until required variants are selected.

## 9.5 Reviews

Review section should include:

- Average rating.
- Rating distribution.
- Review count.
- Review list.
- Customer name.
- Verified purchase badge.
- Review date.
- Admin reply.
- Pagination.

Use a clear visual distinction between customer reviews and store replies.

---

# 10. Cart Page Design

## 10.1 Layout

Desktop:

```text
-----------------------------------------------
Shopping Cart

| Cart Items                 | Order Summary  |
|                            |                |
| Product image              | Subtotal       |
| Product name               | Discount       |
| Variant                    | Shipping       |
| Price                      | Total          |
| Quantity                   |                |
| Remove                     | Checkout       |
-----------------------------------------------
```

Mobile:

- Cart items stacked vertically.
- Order summary below items.
- Sticky checkout action where appropriate.

## 10.2 Cart Item

Display:

- Product image.
- Product name.
- Selected variant.
- Unit price.
- Quantity control.
- Subtotal.
- Remove action.

## 10.3 Order Summary

Display:

- Item subtotal.
- Coupon discount.
- Shipping cost.
- Final total.
- Checkout CTA.

Clearly communicate that final pricing and stock are validated during checkout.

Empty cart state should include:

- Shopping bag icon.
- Friendly message.
- Continue Shopping CTA.

---

# 11. Checkout Design

Checkout should be a simple, distraction-free experience.

## 11.1 Checkout Layout

```text
---------------------------------------------
Checkout

1. Shipping Information
2. Delivery Method
3. Payment Method
4. Order Review

                   Order Summary
                   Subtotal
                   Shipping
                   Discount
                   Total

                   [Place Order]
---------------------------------------------
```

## 11.2 Shipping Form

Fields:

- Full name.
- Phone number.
- Address line 1.
- Address line 2 (optional).
- City.
- State / Province / Region.
- Postal code (ZIP).
- Country.
- Optional delivery instructions.

Requirements:

- Clear labels.
- Inline validation.
- Phone number validation.
- Save address option.
- Loading state during submission.

## 11.3 Payment Selection

All payments are processed through Stripe — there are no other payment methods and no cash on delivery.

- Render the Stripe Payment Element for card entry; never handle raw card numbers in Cartznz UI.
- Apple Pay / Google Pay buttons may appear through Stripe when enabled and supported by the customer's device.
- Show a clear payment-pending state until the backend confirms payment via Stripe webhook.

## 11.4 Checkout Confirmation

After successful order creation, display:

- Order number.
- Confirmation message.
- Total amount.
- Payment method.
- Shipping information.
- Order tracking link.
- Continue shopping action.

Prevent duplicate submission while the order request is being processed.

---

# 12. Customer Account Design

## 12.1 Account Layout

Desktop:

```text
---------------------------------------------
Account

| Sidebar            | Main Content        |
|                    |                     |
| Overview           | Welcome              |
| My Orders          | Account Summary      |
| Addresses          | Recent Orders        |
| Wishlist           |                     |
| My Reviews         |                     |
| Security           |                     |
---------------------------------------------
```

Mobile:

- Sidebar becomes a drawer or compact navigation.
- Main content takes full width.

## 12.2 Account Overview

Display:

- Welcome message.
- Total orders.
- Recent orders.
- Default address.
- Account information.

## 12.3 Orders

Order list card should display:

- Order number.
- Date.
- Total amount.
- Number of items.
- Order status.
- View Details CTA.

Order details page:

- Order timeline.
- Product snapshots.
- Shipping information.
- Payment information.
- Order total.
- Eligible cancellation action.

## 12.4 Profile

Profile form:

- Name.
- Email.
- Phone.
- Profile information.

## 12.5 Address Management

Address cards should display:

- Name.
- Phone.
- Address.
- City, State, Postal code, Country.
- Default address indicator.
- Edit action.
- Delete action.

---

# 13. Authentication Pages

Pages:

- Login.
- Registration.
- Forgot Password.
- Reset Password.

Design requirements:

- Simple layout.
- Minimal distractions.
- Centered form.
- Brand logo.
- Clear input labels.
- Password visibility toggle.
- Inline validation.
- Loading state.
- Error feedback.
- Accessible form controls.

Login fields:

- Email or phone.
- Password.
- Remember session option if implemented.
- Forgot password link.

Registration fields:

- Full name.
- Email or phone.
- Password.
- Confirm password.
- Terms acceptance.

Do not allow public users to choose an administrator role.

---

# 14. Admin Dashboard Design

The admin dashboard should have a distinct visual composition from the storefront.

Design direction:

- Professional.
- Data-focused.
- Minimal.
- Functional.
- Dense enough for operational work.
- Consistent with the Cartznz brand.

## 14.1 Admin Layout

```text
┌─────────────────────────────────────────────────┐
│ Logo       Search              Notifications     │
├───────────────┬─────────────────────────────────┤
│               │                                 │
│ Overview      │ Page Title                      │
│ Products      │                                 │
│ Categories    │ Main Content                    │
│ Orders        │                                 │
│ Customers     │                                 │
│ Reviews       │                                 │
│ Inventory     │                                 │
│ Coupons       │                                 │
│ Analytics     │                                 │
│ Settings      │                                 │
│               │                                 │
│ Admin Profile │                                 │
└───────────────┴─────────────────────────────────┘
```

## 14.2 Admin Sidebar

Sidebar sections:

**General**
- Overview.

**Catalog**
- Products.
- Categories.
- Inventory.

**Sales**
- Orders.
- Customers.
- Reviews.
- Coupons.

**Insights**
- Analytics.

**Configuration**
- Store Settings.

Requirements:

- Active navigation indicator.
- Collapsible desktop sidebar.
- Mobile drawer.
- Consistent icons.
- Clear labels.
- Keyboard navigation.

## 14.3 Admin Header

Include:

- Current page title or breadcrumb.
- Global search where supported.
- Notifications.
- Admin profile menu.
- Mobile sidebar trigger.

---

# 15. Admin Dashboard Overview

## 15.1 KPI Cards

Display four primary cards in the first row:

1. Total Revenue.
2. Total Orders.
3. Total Customers.
4. Total Products.

Secondary metrics:

- Pending Orders.
- Total Units Sold.
- Average Order Value.
- Low Stock Products.

KPI card structure:

```text
┌──────────────────────────────┐
│ Total Revenue                │
│                              │
│ $125,000                     │
│                              │
│ +12.5% compared to period    │
└──────────────────────────────┘
```

Requirements:

- Clear metric title.
- Large numerical value.
- Optional comparison percentage.
- Relevant icon.
- Consistent spacing.
- No unnecessary gradients.

Only display growth comparisons when sufficient historical data exists.

## 15.2 Sales Chart

Display:

- Revenue over time.
- Date range selector.
- Daily, weekly and monthly grouping.
- Tooltip with exact amount.
- Accessible chart labels.

## 15.3 Recent Orders

Display a compact table:

- Order number.
- Customer.
- Date.
- Amount.
- Status.
- Action.

## 15.4 Best-Selling Products

Display:

- Product image.
- Product name.
- Units sold.
- Revenue.

## 15.5 Low Stock Alert

Show products that have reached their configured stock threshold.

Provide a direct link to inventory management.

---

# 16. Admin Product Management

## 16.1 Product List Page

Layout:

```text
Products

[Search Products] [Category] [Status] [+ Add Product]

----------------------------------------------------
Image | Product | SKU | Price | Stock | Status | ...
----------------------------------------------------
```

Features:

- Search.
- Filters.
- Sorting.
- Pagination.
- Bulk selection.
- Bulk archive where appropriate.
- Add Product CTA.
- Edit action.
- Archive action.

Product status badges:

- Draft.
- Published.
- Archived.
- Out of Stock.

## 16.2 Add Product Page

Use a structured form with sections.

### Basic Information

- Product name.
- Slug.
- SKU.
- Description.
- Category.

### Media

- Main image.
- Additional images.
- Image ordering.
- Image preview.
- Remove image.

### Pricing

- Regular price.
- Sale price.
- Discount preview.

### Inventory

- Stock quantity.
- Low-stock threshold.
- SKU.

### Variants

- Variant name.
- Variant values.
- Variant SKU.
- Variant price.
- Variant stock.

### Publishing

- Draft or Published.
- Featured product.

### SEO

- SEO title.
- Meta description.
- Product slug preview.

Form requirements:

- Group fields logically.
- Display validation errors near fields.
- Show upload progress.
- Warn before leaving with unsaved changes.
- Provide Save Draft and Publish actions.

## 16.3 Product Editing

The editing page should reuse the creation form.

Requirements:

- Load existing product information.
- Preserve unchanged fields.
- Allow image management.
- Validate changes.
- Display saving state.
- Show success or failure feedback.

---

# 17. Admin Order Management

## 17.1 Order Table

Columns:

- Order number.
- Customer.
- Date.
- Items.
- Total.
- Payment status.
- Order status.
- Actions.

Filters:

- Order status.
- Payment status.
- Date range.
- Payment method.

Search:

- Order number.
- Customer name.
- Customer phone.

## 17.2 Order Details Page

Sections:

1. Order overview.
2. Customer information.
3. Product items.
4. Shipping address.
5. Payment information.
6. Order timeline.
7. Internal admin notes.
8. Order actions.

Status updates should use a confirmation dialog when the transition has important business consequences.

Cancellation and refund actions must clearly communicate their effects.

---

# 18. Admin Review Management

Review table:

- Customer.
- Product.
- Rating.
- Review text.
- Verification status.
- Moderation status.
- Date.
- Actions.

Review details:

- Customer review.
- Product link.
- Rating.
- Verified purchase label.
- Existing admin response.
- Reply editor.

Reply editor:

- Multiline text field.
- Character limit.
- Submit reply button.
- Edit reply action.

Moderation actions:

- Approve.
- Reject.
- Hide.
- Reported review investigation.

Admin responses must visually appear as store replies on the public product page.

---

# 19. Inventory Management UI

Display:

- Product.
- SKU.
- Current stock.
- Reserved stock.
- Available stock.
- Low-stock threshold.
- Inventory status.

Actions:

- Adjust stock.
- View movement history.
- View product.
- Manage variants.

Stock adjustment dialog:

- Adjustment type.
- Quantity.
- Reason.
- Confirmation.

Never allow the admin UI to imply that a stock change succeeded before the backend confirms it.

---

# 20. Analytics Page

Analytics should use a consistent reporting layout.

## 20.1 Header

- Page title.
- Date range selector.
- Export report action.

## 20.2 Revenue Analytics

- Gross merchandise sales.
- Net merchandise sales.
- Refunds.
- Discounts.
- Shipping income.

## 20.3 Sales Analytics

- Orders over time.
- Units sold.
- Average order value.
- Cancellation rate.

## 20.4 Product Analytics

- Best-selling products.
- Lowest-selling products.
- Product revenue.
- Inventory performance.

## 20.5 Customer Analytics

- New customers.
- Returning customers.
- Repeat purchase rate.
- Customer lifetime value.

All charts must have:

- Clear titles.
- Labels.
- Tooltips.
- Empty states.
- Loading states.
- Date context.
- Accessible text alternatives.

Do not use misleading percentage comparisons.

---

# 21. Design of Additional UI Components

## 21.1 Search

Search should support:

- Search input.
- Debounced suggestions.
- Product thumbnails.
- Product names.
- Current prices.
- Search result page.

Keyboard interactions:

- Arrow keys to navigate suggestions.
- Enter to select.
- Escape to close.

## 21.2 Notifications

Notification types:

- New order.
- Low inventory.
- Payment received.
- New customer review.
- Customer cancellation request.

Notifications should include:

- Title.
- Short description.
- Timestamp.
- Read/unread status.
- Relevant destination.

## 21.3 Empty States

Every major listing page should have an empty state.

Examples:

- No products found.
- No orders yet.
- No reviews yet.
- Empty wishlist.
- Empty cart.
- No notifications.

Each empty state should explain what happened and provide a relevant action where possible.

## 21.4 Loading States

Use skeletons for:

- Product cards.
- Product details.
- Dashboard metrics.
- Tables.
- Order details.

Avoid displaying large blank spaces while loading.

## 21.5 Error States

Display:

- Clear error message.
- Retry action where appropriate.
- Helpful next step.

Do not display raw backend errors or technical stack traces.

---

# 22. Motion and Interaction Design

Use Framer Motion only when animation improves the experience.

## 22.1 Animation Guidelines

| Interaction | Recommended duration |
|---|---:|
| Button feedback | 100–150ms |
| Hover transition | 150ms |
| Dropdown | 150–200ms |
| Dialog | 180–250ms |
| Drawer | 200–300ms |
| Page transition | 150–250ms |

## 22.2 Recommended Animations

- Product card hover.
- Add-to-cart feedback.
- Wishlist heart interaction.
- Drawer opening.
- Dialog transitions.
- Dropdown transitions.
- Toast entrance.
- Skeleton loading.

## 22.3 Animation Restrictions

- Avoid excessive movement.
- Avoid distracting background animations.
- Avoid long entrance animations.
- Respect `prefers-reduced-motion`.
- Do not animate every element.
- Ensure animations never block essential interactions.

---

# 23. Responsive Design Rules

## 23.1 Mobile

Priorities:

- Compact navigation.
- Two-column product grid.
- Touch-friendly buttons.
- Mobile filter drawer.
- Readable typography.
- Single-column forms.
- Sticky purchase action where useful.
- Mobile-friendly admin navigation.

## 23.2 Tablet

Priorities:

- Adaptive navigation.
- Three-column product grid where space allows.
- Collapsible admin sidebar.
- Responsive tables.
- Appropriate content spacing.

## 23.3 Desktop

Priorities:

- Full navigation.
- Four-column product grid.
- Product gallery and information side by side.
- Admin sidebar.
- Multi-column dashboard.
- Data tables.

## 23.4 Touch Targets

Interactive controls should ideally provide at least 44×44px touch targets.

Do not rely only on hover interactions.

---

# 24. Accessibility Standards

Target WCAG 2.2 AA.

Requirements:

- Semantic HTML.
- Keyboard navigation.
- Visible focus indicators.
- Proper form labels.
- Accessible dialogs.
- Accessible dropdowns.
- Appropriate ARIA attributes.
- Sufficient color contrast.
- Alternative text for meaningful images.
- Screen-reader-friendly status messages.
- Reduced-motion support.

Never communicate important information through color alone.

Charts must have textual summaries or accessible data alternatives.

---

# 25. SEO and Visual Content

Public-facing pages must support:

- Unique page titles.
- Meta descriptions.
- Canonical URLs.
- Open Graph metadata.
- Product structured data.
- Breadcrumb navigation.
- Sitemap.
- Robots directives.
- Descriptive image alt text.

Product images must:

- Have consistent proportions.
- Use optimized formats.
- Load responsively.
- Avoid layout shifts.
- Have suitable background and contrast.

Avoid generic or misleading product photography.

---

# 26. Frontend Design Tokens

Define tokens centrally.

Recommended structure:

```text
frontend/src/
├── app/
│   └── globals.css
├── components/
│   └── ui/
├── lib/
│   └── utils.ts
└── styles/
    └── tokens.css
```

Example:

```css
:root {
  --background: 0 0% 100%;
  --foreground: 0 0% 9%;

  --primary: 0 0% 9%;
  --primary-foreground: 0 0% 100%;

  --secondary: 0 0% 96%;
  --secondary-foreground: 0 0% 25%;

  --muted: 0 0% 96%;
  --muted-foreground: 0 0% 45%;

  --border: 0 0% 90%;
  --input: 0 0% 90%;
  --ring: 0 0% 64%;

  --radius: 0.5rem;
}
```

Adapt token syntax to the installed Tailwind CSS and shadcn/ui version.

Avoid hardcoding colors repeatedly in individual components.

---

# 27. Recommended Frontend Dependencies

Primary dependencies:

```text
next
react
react-dom
typescript
tailwindcss
shadcn/ui
lucide-react
```

Form and validation:

```text
react-hook-form
zod
@hookform/resolvers
```

State management:

```text
@tanstack/react-query
zustand
```

Additional UI utilities:

```text
sonner
date-fns
recharts
framer-motion
```

Use Framer Motion and additional packages only when required.

Do not add multiple libraries for the same purpose.

---

# 28. Design Quality Checklist

Before considering any page complete, verify the following.

## Visual Quality

- [ ] Consistent typography.
- [ ] Consistent spacing.
- [ ] Correct colors.
- [ ] Consistent borders.
- [ ] Consistent corner radius.
- [ ] Proper image proportions.
- [ ] Clear visual hierarchy.
- [ ] No unnecessary decoration.

## Functionality

- [ ] All buttons work.
- [ ] All links navigate correctly.
- [ ] Forms validate correctly.
- [ ] Loading states exist.
- [ ] Error states exist.
- [ ] Empty states exist.
- [ ] Confirmation dialogs work.
- [ ] API integration works.

## Responsive

- [ ] Mobile layout works.
- [ ] Tablet layout works.
- [ ] Desktop layout works.
- [ ] No horizontal overflow.
- [ ] Tables remain usable.
- [ ] Dialogs fit small screens.
- [ ] Touch interactions work.

## Accessibility

- [ ] Keyboard navigation works.
- [ ] Focus indicators exist.
- [ ] Forms have labels.
- [ ] Contrast is sufficient.
- [ ] Images have appropriate alt text.
- [ ] Reduced motion is supported.

---

# 29. AI Coding Agent Design Instructions

Any AI coding agent working on Cartznz must follow this document.

Before implementing a UI feature:

1. Read `DESIGN.md`.
2. Read `ARCHITECTURE.md`.
3. Inspect the existing frontend structure.
4. Reuse existing components.
5. Follow the established design tokens.
6. Implement responsive behavior.
7. Implement loading, error and empty states.
8. Ensure all interactive elements have real functionality.
9. Test the implementation.
10. Update documentation if design decisions change.

Additional rules:

- Do not create a different visual system for every page.
- Do not introduce arbitrary colors.
- Do not use random spacing values.
- Do not create unnecessary duplicate components.
- Do not use placeholder buttons without functionality.
- Do not invent API responses.
- Do not use mock data in production.
- Do not compromise accessibility for visual appearance.
- Do not introduce a new UI framework without approval.
- Do not modify backend business logic while performing a frontend-only design task.

When implementing a page, prioritize consistency with existing Cartznz components over introducing new patterns.

---

# 30. Final Design Direction

Cartznz should look and feel like a professional modern e-commerce brand.

The storefront should emphasize:

- Product photography.
- Simple navigation.
- Clear pricing.
- Easy shopping.
- Trustworthy checkout.

The admin dashboard should emphasize:

- Operational clarity.
- Accurate metrics.
- Efficient management.
- Readable tables.
- Clear status indicators.

The entire platform must share one coherent visual identity.

**Final design principle:**

Build a clean, premium and conversion-focused shopping experience without sacrificing usability, accessibility, responsiveness or performance.
