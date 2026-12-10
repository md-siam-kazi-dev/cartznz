import { BlogArticleSkeleton } from "@/components/skeletons/blog-skeletons";
import { Container } from "@/components/shared/container";

/** Article loading state: mirrors the article page container. */
export default function BlogArticleLoading() {
  return (
    <Container className="py-8">
      <BlogArticleSkeleton />
    </Container>
  );
}
