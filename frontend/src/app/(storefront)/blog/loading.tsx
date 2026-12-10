import { BlogGridSkeleton } from "@/components/skeletons/blog-skeletons";
import { Container } from "@/components/shared/container";
import { Skeleton } from "@/components/ui/skeleton";

export default function BlogLoading() {
  return (
    <Container className="py-8">
      <Skeleton className="mb-3 h-9 w-64" />
      <Skeleton className="mb-8 h-4 w-96 max-w-full" />
      <BlogGridSkeleton count={6} />
    </Container>
  );
}
