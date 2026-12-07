import { TaxonomyManager } from "@/features/blog/components/taxonomy-manager";

export default function AdminBlogCategoriesPage() {
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold tracking-tight">Blog categories</h1>
        <p className="text-sm text-muted-foreground">
          Categories group articles into topics and get their own pages at
          /blog/category/…
        </p>
      </div>
      <TaxonomyManager kind="categories" />
    </div>
  );
}
