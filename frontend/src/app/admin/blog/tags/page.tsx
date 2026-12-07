import { TaxonomyManager } from "@/features/blog/components/taxonomy-manager";

export default function AdminBlogTagsPage() {
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold tracking-tight">Blog tags</h1>
        <p className="text-sm text-muted-foreground">
          Tags label articles across categories and get their own pages at
          /blog/tag/…
        </p>
      </div>
      <TaxonomyManager kind="tags" />
    </div>
  );
}
