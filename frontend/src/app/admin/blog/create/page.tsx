import { BlogPostForm } from "@/features/blog/components/blog-post-form";

export default function CreateBlogPostPage() {
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold tracking-tight">New article</h1>
        <p className="text-sm text-muted-foreground">
          Save as a draft, publish now, or schedule it for later.
        </p>
      </div>
      <BlogPostForm />
    </div>
  );
}
