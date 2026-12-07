import { Suspense } from "react";
import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";

import { Container } from "@/components/shared/container";
import { ProductDetailSkeleton } from "@/components/skeletons/product-skeletons";
import { ArticleCard } from "@/features/blog/components/article-card";
import { ProductDetail } from "@/features/products/components/product-detail";
import { ProductDescription } from "@/features/products/components/product-description";
import { blogService } from "@/services/blog.service";
import { ProductReviews } from "@/features/reviews/components/product-reviews";
import { ProductGrid } from "@/features/products/components/product-grid";
import { ApiError } from "@/lib/api-error";
import { productService } from "@/services/product.service";
import type { Product } from "@/types/product";

async function fetchProduct(slug: string): Promise<Product | null> {
  try {
    return await productService.bySlug(slug);
  } catch (err) {
    if (err instanceof ApiError && err.status === 404) return null;
    throw err;
  }
}

export async function generateMetadata({
  params,
}: {
  params: Promise<{ slug: string }>;
}): Promise<Metadata> {
  const { slug } = await params;
  const product = await fetchProduct(slug).catch(() => null);
  if (!product) return { title: "Product not found" };
  const title = product.seo.title || product.name;
  const description =
    product.seo.description ||
    product.short_description ||
    product.description.slice(0, 160);
  const primary = product.images.find((i) => i.is_primary) ?? product.images[0];
  return {
    title,
    description,
    keywords: product.seo.keywords,
    // Canonical product URL (resolves against metadataBase) — filter
    // or tracking query strings must not create duplicate listings.
    alternates: { canonical: `/products/${product.slug}` },
    openGraph: {
      title,
      description,
      type: "website",
      url: `/products/${product.slug}`,
      images: primary ? [{ url: primary.url, alt: primary.alt }] : undefined,
    },
    twitter: {
      card: "summary_large_image",
      title,
      description,
      images: primary ? [primary.url] : undefined,
    },
  };
}

export default function ProductPage({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  return (
    <>
      <main className="flex flex-1 flex-col">
        <Suspense
          fallback={
            <Container className="py-8">
              <ProductDetailSkeleton />
            </Container>
          }
        >
          <ProductContent params={params} />
        </Suspense>
      </main>
    </>
  );
}

async function ProductContent({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  const { slug } = await params;
  const product = await fetchProduct(slug);
  if (!product) notFound();

  const related = await productService.related(slug).catch(() => []);
  const guides = await blogService.forProduct(product.id).catch(() => []);

  const jsonLd = {
    "@context": "https://schema.org",
    "@type": "Product",
    name: product.name,
    description: product.description,
    sku: product.sku,
    image: product.images.map((i) => i.url),
    offers: {
      "@type": "Offer",
      priceCurrency: "USD",
      price: (product.price / 100).toFixed(2),
      availability:
        product.inventory.track_inventory &&
        product.inventory.quantity - product.inventory.reserved <= 0 &&
        !product.has_variants
          ? "https://schema.org/OutOfStock"
          : "https://schema.org/InStock",
    },
    ...(product.rating.count > 0
      ? {
          aggregateRating: {
            "@type": "AggregateRating",
            ratingValue: product.rating.average,
            reviewCount: product.rating.count,
          },
        }
      : {}),
  };

  return (
        <Container className="py-8">
          <script
            type="application/ld+json"
            dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd) }}
          />
          <nav className="mb-6 text-sm text-muted-foreground" aria-label="Breadcrumb">
            <Link href="/" className="hover:underline">
              Home
            </Link>{" "}
            /{" "}
            <Link href="/products" className="hover:underline">
              Products
            </Link>{" "}
            / <span className="text-foreground">{product.name}</span>
          </nav>

          <ProductDetail product={product} />

          {product.description && (
            <section className="mt-12 max-w-3xl">
              <h2 className="mb-3 text-xl font-semibold">Description</h2>
              <ProductDescription description={product.description} />
            </section>
          )}

          {Object.keys(product.attributes).length > 0 && (
            <section className="mt-10 max-w-3xl">
              <h2 className="mb-3 text-xl font-semibold">Specifications</h2>
              <dl className="divide-y divide-border rounded-xl border border-border">
                {Object.entries(product.attributes).map(([key, value]) => (
                  <div
                    key={key}
                    className="flex items-center justify-between gap-4 px-4 py-2.5 text-sm"
                  >
                    <dt className="shrink-0 font-medium capitalize">{key}</dt>
                    <dd className="min-w-0 break-words text-right text-muted-foreground">{value}</dd>
                  </div>
                ))}
              </dl>
            </section>
          )}

          <section className="mt-10 max-w-3xl">
            <h2 className="mb-3 text-xl font-semibold">Reviews</h2>
            <ProductReviews productId={product.id} />
          </section>

          {guides.length > 0 && (
            <section className="mt-14">
              <h2 className="mb-6 text-2xl font-semibold tracking-tight">
                Related buying guides
              </h2>
              <div className="grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
                {guides.map((guide) => (
                  <ArticleCard key={guide.id} post={guide} />
                ))}
              </div>
            </section>
          )}

          {related.length > 0 && (
            <section className="mt-14">
              <h2 className="mb-6 text-2xl font-semibold tracking-tight">
                Related products
              </h2>
              <ProductGrid products={related} />
            </section>
          )}
        </Container>
  );
}
