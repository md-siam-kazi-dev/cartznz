import { Container } from "@/components/shared/container";
import { HomeCatalogSkeleton } from "@/components/skeletons/product-skeletons";
import { Skeleton } from "@/components/ui/skeleton";

/** Home page loading state: mirrors the hero + catalog sections. */
export default function HomeLoading() {
  return (
    <>
      <main className="flex flex-1 flex-col">
        <section className="border-b border-border">
          <Container className="flex flex-col items-start gap-6 py-20 sm:py-28">
            <div className="flex w-full max-w-2xl flex-col gap-3">
              <Skeleton className="h-11 w-full sm:h-12" />
              <Skeleton className="h-11 w-2/3 sm:h-12" />
            </div>
            <div className="flex w-full max-w-xl flex-col gap-2">
              <Skeleton className="h-5 w-full" />
              <Skeleton className="h-5 w-3/4" />
            </div>
            <div className="flex flex-wrap gap-3">
              <Skeleton className="h-11 w-32" />
              <Skeleton className="h-11 w-40" />
            </div>
          </Container>
        </section>
        <HomeCatalogSkeleton />
      </main>
    </>
  );
}
