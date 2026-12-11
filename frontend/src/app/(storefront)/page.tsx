import { Suspense } from "react";
import Image from "next/image";
import Link from "next/link";
import { CreditCard, Globe2, RotateCcw, ShieldCheck } from "lucide-react";

import { Container } from "@/components/shared/container";
import { EmptyState } from "@/components/shared/empty-state";
import { Reveal } from "@/components/shared/reveal";
import { Button } from "@/components/ui/button";
import { HomeCatalogSkeleton } from "@/components/skeletons/product-skeletons";
import { ProductGrid } from "@/features/products/components/product-grid";
import { categoryService } from "@/services/category.service";
import { productService } from "@/services/product.service";
import type { Category, Product } from "@/types/product";

// Catalog data comes from the API at request time; nothing is baked in
// at build time and no product data is hardcoded anywhere on this page.
// The data sections live in <CatalogSections> behind a Suspense
// boundary (Next 16 Cache Components pattern for uncached data).

/** Fetch a section's data, returning null when the API is unreachable. */
async function tryFetch<T>(fn: () => Promise<T>): Promise<T | null> {
  try {
    return await fn();
  } catch {
    return null;
  }
}

function ProductSection({
  title,
  products,
  viewAllHref,
  banded = false,
}: {
  title: string;
  products: Product[] | null;
  viewAllHref: string;
  /** Alternate section band: a quiet muted surface separates this
   *  section from its neighbours so the page has rhythm instead of
   *  one uniform stack of identical white sections. */
  banded?: boolean;
}) {
  return (
    <section className={banded ? "border-y border-border bg-muted/40 py-12" : "py-12"}>
      <Container>
        <Reveal>
          <div className="mb-6 flex items-end justify-between">
            <h2 className="text-2xl font-semibold tracking-tight">{title}</h2>
            <Link
              href={viewAllHref}
              className="text-sm font-medium underline-offset-4 hover:underline"
            >
              View all
            </Link>
          </div>
        </Reveal>
        {products === null ? (
          <EmptyState
            title="Could not load products"
            description="The store API is unreachable right now. Please try again shortly."
          />
        ) : products.length === 0 ? (
          <EmptyState
            title="Nothing here yet"
            description="Products will appear in this section as the catalog grows."
          />
        ) : (
          <ProductGrid products={products} />
        )}
      </Container>
    </section>
  );
}

async function CatalogSections() {
  const [categories, featured, newest, bestSelling] = await Promise.all([
    tryFetch(() => categoryService.list()),
    tryFetch(() => productService.featured()),
    tryFetch(() => productService.list({ sort: "newest", limit: 8 })),
    tryFetch(() => productService.bestSelling()),
  ]);
  const topCategories: Category[] = (categories ?? []).filter(
    (c) => c.parent_id === null,
  );

  return (
    <>
        {/* Category showcase */}
        <section id="categories" className="scroll-mt-20 py-14">
          <Container>
            <Reveal>
              <h2 className="mb-6 text-2xl font-semibold tracking-tight">
                Shop by category
              </h2>
            </Reveal>
            {categories === null ? (
              <EmptyState
                title="Could not load categories"
                description="The store API is unreachable right now. Please try again shortly."
              />
            ) : topCategories.length === 0 ? (
              <EmptyState
                title="No categories yet"
                description="Categories will appear here once the catalog is set up."
              />
            ) : (
              <div className="grid grid-cols-2 gap-4 md:grid-cols-3 xl:grid-cols-4">
                {topCategories.map((category, index) => (
                  <Reveal
                    key={category.id}
                    delay={(index % 4) * 0.06}
                    className="h-full"
                  >
                  <Link
                    href={`/products?category=${category.slug}`}
                    className="flex h-full flex-col gap-2 rounded-xl border border-border bg-card p-5 hover:bg-accent"
                  >
                    {category.image && (
                      <span className="relative block aspect-video w-full overflow-hidden rounded-lg">
                        <Image
                          src={category.image}
                          alt={category.name}
                          fill
                          sizes="(max-width: 767px) 50vw, 25vw"
                          className="object-cover"
                        />
                      </span>
                    )}
                    <span className="font-medium">{category.name}</span>
                    {category.description && (
                      <span className="line-clamp-2 text-sm text-muted-foreground">
                        {category.description}
                      </span>
                    )}
                  </Link>
                  </Reveal>
                ))}
              </div>
            )}
          </Container>
        </section>

        <ProductSection
          title="Featured products"
          products={featured}
          viewAllHref="/products?featured=true"
        />
        <ProductSection
          title="New arrivals"
          products={newest?.items ?? null}
          viewAllHref="/products?sort=newest"
          banded
        />

        {/* Promotional banner */}
        <section className="py-10">
          <Container>
            <Reveal>
              <div className="flex flex-col items-start gap-3 rounded-2xl bg-primary p-8 text-primary-foreground sm:p-10">
                <h2 className="text-2xl font-semibold tracking-tight">
                  Sale picks, refreshed regularly
                </h2>
                <p className="max-w-lg text-primary-foreground/80">
                  Discounted products across the store — every price in USD,
                  every discount calculated from the real compare-at price.
                </p>
                <Button asChild variant="secondary" size="lg">
                  <Link href="/products?onSale=true">Shop the sale</Link>
                </Button>
              </div>
            </Reveal>
          </Container>
        </section>

        <ProductSection
          title="Best sellers"
          products={bestSelling}
          viewAllHref="/products?sort=best_selling"
        />
    </>
  );
}

export default function Home() {
  return (
    <>
      <main className="flex flex-1 flex-col">
        {/* Hero — DESIGN.md section 7.3 */}
        <section className="border-b border-border">
          <Container className="flex flex-col items-start gap-6 py-20 sm:py-28">
            <Reveal immediate>
              <h1 className="max-w-2xl text-4xl font-bold leading-tight tracking-tight sm:text-5xl">
                Discover products worth shopping for.
              </h1>
            </Reveal>
            <Reveal immediate delay={0.08}>
              <p className="max-w-xl text-lg text-muted-foreground">
                Explore our latest collection — clear prices in USD, secure
                Stripe checkout, and delivery wherever you are.
              </p>
            </Reveal>
            <Reveal immediate delay={0.16}>
              <div className="flex flex-wrap gap-3">
                <Button asChild size="lg">
                  <Link href="/products">Shop now</Link>
                </Button>
                <Button asChild size="lg" variant="outline">
                  <Link href="#categories">Explore categories</Link>
                </Button>
              </div>
            </Reveal>
          </Container>
        </section>

        <Suspense fallback={<HomeCatalogSkeleton />}>
          <CatalogSections />
        </Suspense>

        {/* Trust section */}
        <section className="border-t border-border py-14">
          <Container className="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
            {[
              {
                icon: CreditCard,
                title: "Secure checkout",
                text: "Payments are processed by Stripe. We never see or store your card number.",
              },
              {
                icon: Globe2,
                title: "Global delivery",
                text: "We ship internationally, with tracking on every order.",
              },
              {
                icon: RotateCcw,
                title: "Easy returns",
                text: "Changed your mind? Return eligible items within the return window.",
              },
              {
                icon: ShieldCheck,
                title: "Clear USD pricing",
                text: "One currency, no surprises — the price you see is the price you pay.",
              },
            ].map(({ icon: Icon, title, text }, index) => (
              <Reveal key={title} delay={index * 0.06}>
                <div className="flex flex-col gap-2">
                  <Icon className="h-6 w-6" />
                  <h3 className="font-medium">{title}</h3>
                  <p className="text-sm text-muted-foreground">{text}</p>
                </div>
              </Reveal>
            ))}
          </Container>
        </section>

        {/* Newsletter — UI only. There is no newsletter backend yet, so
            the form is honestly disabled instead of faking a signup. */}
        <section className="border-t border-border py-14">
          <Container className="flex flex-col items-start gap-4">
            <Reveal>
              <h2 className="text-2xl font-semibold tracking-tight">
                Get store updates
              </h2>
            </Reveal>
            <p className="max-w-md text-muted-foreground">
              New arrivals and sale announcements, by email. We only use
              your address for store updates.
            </p>
            <form className="flex w-full max-w-md gap-2">
              <input
                type="email"
                disabled
                placeholder="you@example.com"
                aria-label="Email address"
                className="h-10 flex-1 rounded-md border border-input bg-background px-3 text-sm disabled:opacity-60"
              />
              <Button type="submit" disabled>
                Subscribe
              </Button>
            </form>
            <p className="text-xs text-muted-foreground">
              Newsletter signup is coming soon — subscriptions are not being
              collected yet.
            </p>
          </Container>
        </section>
      </main>
    </>
  );
}
