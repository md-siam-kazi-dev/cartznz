import { BlogPostForm } from "@/features/blog/components/blog-post-form";

export default async function EditBlogPostPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = await params;
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold tracking-tight">Edit article</h1>
        <p className="text-sm text-muted-foreground">
          Changes to a published article go live as soon as you save.
        </p>
      </div>
      <BlogPostForm postId={id} />
    </div>
  );
}
