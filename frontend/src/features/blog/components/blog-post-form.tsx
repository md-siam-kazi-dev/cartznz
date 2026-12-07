"use client";

import { useRef, useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useQuery } from "@tanstack/react-query";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { RichTextEditor } from "@/features/blog/components/rich-text-editor";
import { cn } from "@/lib/utils";

// This codebase styles native form controls directly (no shadcn
// Input component); these wrappers keep that convention.
function Input(props: React.InputHTMLAttributes<HTMLInputElement>) {
  return (
    <input
      {...props}
      className={cn(
        "h-9 w-full rounded-md border border-input bg-background px-3 text-sm",
        props.className,
      )}
    />
  );
}

function Textarea(props: React.TextareaHTMLAttributes<HTMLTextAreaElement>) {
  return (
    <textarea
      {...props}
      className={cn(
        "w-full rounded-md border border-input bg-background px-3 py-2 text-sm",
        props.className,
      )}
    />
  );
}

function Label({
  htmlFor,
  children,
}: {
  htmlFor?: string;
  children: React.ReactNode;
}) {
  return (
    <label htmlFor={htmlFor} className="text-sm font-medium">
      {children}
    </label>
  );
}
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { blogService } from "@/services/blog.service";
import { productService } from "@/services/product.service";
import type { BlogPostAdmin, UpsertBlogPostInput } from "@/types/blog";

/** ISO string -> the `yyyy-MM-ddThh:mm` a datetime-local input wants. */
function toLocalInput(iso: string | null): string {
  if (!iso) return "";
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return "";
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

interface FormState {
  title: string;
  slug: string;
  excerpt: string;
  contentHtml: string;
  featuredImage: string;
  categoryIds: string[];
  tagIds: string[];
  relatedProductIds: string[];
  featured: boolean;
  status: string;
  scheduledAt: string;
  metaTitle: string;
  metaDescription: string;
  focusKeyword: string;
  canonicalUrl: string;
  ogImage: string;
  noIndex: boolean;
}

function stateFromPost(post: BlogPostAdmin): FormState {
  return {
    title: post.title,
    slug: post.slug,
    excerpt: post.excerpt,
    contentHtml: post.contentHtml,
    featuredImage: post.featuredImage ?? "",
    categoryIds: post.categoryIds,
    tagIds: post.tagIds,
    relatedProductIds: post.relatedProductIds,
    featured: post.featured,
    status: post.status,
    scheduledAt: post.scheduledAt ?? "",
    metaTitle: post.seo.metaTitle ?? "",
    metaDescription: post.seo.metaDescription ?? "",
    focusKeyword: post.seo.focusKeyword ?? "",
    canonicalUrl: post.seo.canonicalUrl ?? "",
    ogImage: post.seo.ogImage ?? "",
    noIndex: post.seo.noIndex ?? false,
  };
}

const EMPTY: FormState = {
  title: "",
  slug: "",
  excerpt: "",
  contentHtml: "",
  featuredImage: "",
  categoryIds: [],
  tagIds: [],
  relatedProductIds: [],
  featured: false,
  status: "draft",
  scheduledAt: "",
  metaTitle: "",
  metaDescription: "",
  focusKeyword: "",
  canonicalUrl: "",
  ogImage: "",
  noIndex: false,
};

export function BlogPostForm({ postId }: { postId?: string }) {
  const router = useRouter();
  const [form, setForm] = useState<FormState | null>(postId ? null : EMPTY);
  const [saving, setSaving] = useState(false);
  const [productSearch, setProductSearch] = useState("");
  const featuredFileRef = useRef<HTMLInputElement>(null);

  const postQuery = useQuery({
    queryKey: ["admin", "blog", "post", postId],
    queryFn: () => blogService.adminGet(postId as string),
    enabled: Boolean(postId),
  });
  if (postId && postQuery.data && form === null) {
    // One-time hydration from the loaded post (render-phase set,
    // the pattern this codebase uses instead of an effect).
    setForm(stateFromPost(postQuery.data));
  }

  const categoriesQuery = useQuery({
    queryKey: ["admin", "blog", "categories"],
    queryFn: () => blogService.adminCategories(),
  });
  const tagsQuery = useQuery({
    queryKey: ["admin", "blog", "tags"],
    queryFn: () => blogService.adminTags(),
  });
  const productsQuery = useQuery({
    queryKey: ["admin", "blog", "product-search", productSearch],
    queryFn: () => productService.adminList({ q: productSearch, limit: 8 }),
    enabled: productSearch.trim().length >= 2,
  });
  const selectedProductsQuery = useQuery({
    queryKey: ["admin", "blog", "selected-products", form?.relatedProductIds],
    queryFn: () => productService.adminList({ limit: 100 }),
    enabled: (form?.relatedProductIds.length ?? 0) > 0,
  });

  if (postId && (postQuery.isLoading || form === null)) {
    return <p className="text-sm text-muted-foreground">Loading article…</p>;
  }
  if (postId && postQuery.isError) {
    return (
      <p className="text-sm text-destructive">
        Could not load this article. {adminErrorMessage(postQuery.error)}
      </p>
    );
  }
  if (!form) return null;

  const set = <K extends keyof FormState>(key: K, value: FormState[K]) =>
    setForm((prev) => (prev ? { ...prev, [key]: value } : prev));

  const toggleId = (key: "categoryIds" | "tagIds", id: string) =>
    setForm((prev) => {
      if (!prev) return prev;
      const list = prev[key].includes(id)
        ? prev[key].filter((x) => x !== id)
        : [...prev[key], id];
      return { ...prev, [key]: list };
    });

  function buildInput(): UpsertBlogPostInput {
    return {
      title: form!.title,
      slug: form!.slug.trim() || undefined,
      excerpt: form!.excerpt.trim() || undefined,
      contentHtml: form!.contentHtml,
      featuredImage: form!.featuredImage.trim() || null,
      categoryIds: form!.categoryIds,
      tagIds: form!.tagIds,
      relatedProductIds: form!.relatedProductIds,
      featured: form!.featured,
      status: form!.status,
      scheduledAt:
        form!.status === "scheduled" && form!.scheduledAt
          ? new Date(form!.scheduledAt).toISOString()
          : null,
      seo: {
        metaTitle: form!.metaTitle.trim() || null,
        metaDescription: form!.metaDescription.trim() || null,
        focusKeyword: form!.focusKeyword.trim() || null,
        canonicalUrl: form!.canonicalUrl.trim() || null,
        ogImage: form!.ogImage.trim() || null,
        noIndex: form!.noIndex,
      },
    };
  }

  async function save(openPreview = false) {
    if (!form!.title.trim()) {
      toast.error("A title is required.");
      return;
    }
    if (form!.status === "scheduled" && !form!.scheduledAt) {
      toast.error("Pick a date and time to schedule for.");
      return;
    }
    setSaving(true);
    try {
      const saved = postId
        ? await blogService.adminUpdate(postId, buildInput())
        : await blogService.adminCreate(buildInput());
      toast.success(postId ? "Article saved." : "Article created.");
      if (!postId) {
        router.push(`/admin/blog/edit/${saved.id}`);
      } else {
        setForm(stateFromPost(saved));
        if (openPreview) {
          window.open(`/blog/preview/${saved.id}`, "_blank");
        }
      }
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setSaving(false);
    }
  }

  async function uploadFeatured(file: File) {
    const dataUrl = await new Promise<string | null>((resolve) => {
      const reader = new FileReader();
      reader.onload = () => resolve(reader.result as string);
      reader.onerror = () => resolve(null);
      reader.readAsDataURL(file);
    });
    if (!dataUrl) {
      toast.error("Could not read that file.");
      return;
    }
    try {
      const uploaded = await productService.uploadImage({
        filename: file.name,
        data_base64: dataUrl,
      });
      set("featuredImage", uploaded.url);
      toast.success("Featured image uploaded.");
    } catch (error) {
      toast.error(adminErrorMessage(error));
    }
  }

  const selectedProducts = (selectedProductsQuery.data?.items ?? []).filter((p) =>
    form.relatedProductIds.includes(p.id),
  );

  return (
    <div className="grid gap-6 lg:grid-cols-[1fr_320px]">
      <div className="space-y-5">
        <div className="space-y-2">
          <Label htmlFor="title">Title</Label>
          <Input
            id="title"
            value={form.title}
            onChange={(e) => set("title", e.target.value)}
            placeholder="Best Budget Smartphones in 2026"
            maxLength={200}
          />
        </div>
        <div className="space-y-2">
          <Label htmlFor="slug">URL slug</Label>
          <Input
            id="slug"
            value={form.slug}
            onChange={(e) => set("slug", e.target.value)}
            placeholder="best-budget-smartphones-2026 (blank = auto from title)"
          />
          <p className="text-xs text-muted-foreground">
            Published at /blog/{form.slug || "your-slug"}
          </p>
        </div>
        <div className="space-y-2">
          <Label htmlFor="excerpt">Excerpt / short description</Label>
          <Textarea
            id="excerpt"
            value={form.excerpt}
            onChange={(e) => set("excerpt", e.target.value)}
            placeholder="One or two sentences shown on cards and search results. Blank = auto from the article."
            rows={2}
            maxLength={320}
          />
        </div>
        <div className="space-y-2">
          <Label>Content</Label>
          <RichTextEditor
            value={form.contentHtml}
            onChange={(html) => set("contentHtml", html)}
          />
        </div>

        <details className="rounded-md border border-border p-4">
          <summary className="cursor-pointer text-sm font-semibold">
            SEO settings
          </summary>
          <div className="mt-4 space-y-4">
            <div className="space-y-2">
              <Label htmlFor="metaTitle">SEO title</Label>
              <Input
                id="metaTitle"
                value={form.metaTitle}
                onChange={(e) => set("metaTitle", e.target.value)}
                placeholder="Blank = article title"
                maxLength={70}
              />
            </div>
            <div className="space-y-2">
              <Label htmlFor="metaDescription">Meta description</Label>
              <Textarea
                id="metaDescription"
                value={form.metaDescription}
                onChange={(e) => set("metaDescription", e.target.value)}
                placeholder="Blank = excerpt"
                rows={2}
                maxLength={170}
              />
              <p className="text-xs text-muted-foreground">
                {form.metaDescription.length}/170 characters
              </p>
            </div>
            <div className="grid gap-4 sm:grid-cols-2">
              <div className="space-y-2">
                <Label htmlFor="focusKeyword">Focus keyword</Label>
                <Input
                  id="focusKeyword"
                  value={form.focusKeyword}
                  onChange={(e) => set("focusKeyword", e.target.value)}
                  placeholder="budget smartphones"
                />
              </div>
              <div className="space-y-2">
                <Label htmlFor="ogImage">Open Graph image URL</Label>
                <Input
                  id="ogImage"
                  value={form.ogImage}
                  onChange={(e) => set("ogImage", e.target.value)}
                  placeholder="Blank = featured image"
                />
              </div>
            </div>
            <div className="space-y-2">
              <Label htmlFor="canonicalUrl">Canonical URL</Label>
              <Input
                id="canonicalUrl"
                value={form.canonicalUrl}
                onChange={(e) => set("canonicalUrl", e.target.value)}
                placeholder="Blank = this article's own URL"
              />
            </div>
            <label className="flex items-center gap-2 text-sm">
              <input
                type="checkbox"
                checked={form.noIndex}
                onChange={(e) => set("noIndex", e.target.checked)}
                className="h-4 w-4"
              />
              Noindex — ask search engines not to index this article
            </label>
          </div>
        </details>
      </div>

      <aside className="space-y-5">
        <div className="space-y-3 rounded-md border border-border p-4">
          <p className="text-sm font-semibold">Publishing</p>
          <div className="space-y-2">
            <Label htmlFor="status">Status</Label>
            <select
              id="status"
              value={form.status}
              onChange={(e) => set("status", e.target.value)}
              className="h-9 w-full rounded-md border border-input bg-background px-2 text-sm"
            >
              <option value="draft">Draft</option>
              <option value="published">Published</option>
              <option value="scheduled">Scheduled</option>
            </select>
          </div>
          {form.status === "scheduled" && (
            <div className="space-y-2">
              <Label htmlFor="scheduledAt">Publish at</Label>
              <Input
                id="scheduledAt"
                type="datetime-local"
                value={toLocalInput(form.scheduledAt)}
                onChange={(e) => set("scheduledAt", e.target.value)}
              />
            </div>
          )}
          <label className="flex items-center gap-2 text-sm">
            <input
              type="checkbox"
              checked={form.featured}
              onChange={(e) => set("featured", e.target.checked)}
              className="h-4 w-4"
            />
            Featured article (blog homepage hero)
          </label>
          <div className="flex flex-wrap gap-2 pt-1">
            <Button onClick={() => void save()} disabled={saving}>
              {saving ? "Saving…" : postId ? "Save changes" : "Create article"}
            </Button>
            {postId && (
              <Button
                variant="outline"
                onClick={() => void save(true)}
                disabled={saving}
              >
                Save & preview
              </Button>
            )}
            {postId && form.status === "published" && (
              <Button asChild variant="ghost">
                <Link href={`/blog/${form.slug}`} target="_blank">
                  View live
                </Link>
              </Button>
            )}
          </div>
        </div>

        <div className="space-y-3 rounded-md border border-border p-4">
          <p className="text-sm font-semibold">Featured image</p>
          {form.featuredImage && (
            // eslint-disable-next-line @next/next/no-img-element
            <img
              src={form.featuredImage}
              alt=""
              className="aspect-[16/9] w-full rounded-md object-cover"
            />
          )}
          <Input
            value={form.featuredImage}
            onChange={(e) => set("featuredImage", e.target.value)}
            placeholder="Image URL"
          />
          <Button
            type="button"
            variant="outline"
            size="sm"
            onClick={() => featuredFileRef.current?.click()}
          >
            Upload image
          </Button>
          <input
            ref={featuredFileRef}
            type="file"
            accept="image/jpeg,image/png,image/gif,image/webp"
            className="hidden"
            onChange={(event) => {
              const file = event.target.files?.[0];
              event.target.value = "";
              if (file) void uploadFeatured(file);
            }}
          />
        </div>

        <div className="space-y-2 rounded-md border border-border p-4">
          <p className="text-sm font-semibold">Categories</p>
          {(categoriesQuery.data ?? []).map((cat) => (
            <label key={cat.id} className="flex items-center gap-2 text-sm">
              <input
                type="checkbox"
                checked={form.categoryIds.includes(cat.id)}
                onChange={() => toggleId("categoryIds", cat.id)}
                className="h-4 w-4"
              />
              {cat.name}
            </label>
          ))}
          {(categoriesQuery.data ?? []).length === 0 && (
            <p className="text-xs text-muted-foreground">
              None yet — create some under Blog → Categories.
            </p>
          )}
        </div>

        <div className="space-y-2 rounded-md border border-border p-4">
          <p className="text-sm font-semibold">Tags</p>
          <div className="flex flex-wrap gap-2">
            {(tagsQuery.data ?? []).map((tag) => (
              <button
                key={tag.id}
                type="button"
                onClick={() => toggleId("tagIds", tag.id)}
                className={
                  form.tagIds.includes(tag.id)
                    ? "rounded-full bg-primary px-2.5 py-1 text-xs font-medium text-primary-foreground"
                    : "rounded-full bg-secondary px-2.5 py-1 text-xs font-medium text-secondary-foreground"
                }
              >
                #{tag.name}
              </button>
            ))}
          </div>
          {(tagsQuery.data ?? []).length === 0 && (
            <p className="text-xs text-muted-foreground">
              None yet — create some under Blog → Tags.
            </p>
          )}
        </div>

        <div className="space-y-3 rounded-md border border-border p-4">
          <p className="text-sm font-semibold">Related products</p>
          <Input
            value={productSearch}
            onChange={(e) => setProductSearch(e.target.value)}
            placeholder="Search products to link…"
          />
          {(productsQuery.data?.items ?? [])
            .filter((p) => !form.relatedProductIds.includes(p.id))
            .map((p) => (
              <button
                key={p.id}
                type="button"
                onClick={() =>
                  set("relatedProductIds", [...form.relatedProductIds, p.id])
                }
                className="block w-full rounded-md border border-border px-2 py-1.5 text-left text-sm hover:bg-accent"
              >
                {p.name} — add
              </button>
            ))}
          {selectedProducts.map((p) => (
            <div
              key={p.id}
              className="flex items-center justify-between gap-2 rounded-md bg-secondary px-2 py-1.5 text-sm"
            >
              <span className="truncate">{p.name}</span>
              <button
                type="button"
                aria-label={`Remove ${p.name}`}
                onClick={() =>
                  set(
                    "relatedProductIds",
                    form.relatedProductIds.filter((id) => id !== p.id),
                  )
                }
                className="text-muted-foreground hover:text-foreground"
              >
                ✕
              </button>
            </div>
          ))}
          <p className="text-xs text-muted-foreground">
            Linked products appear as Shop the guide cards in the article,
            and the article appears under Related Buying Guides on those
            product pages.
          </p>
        </div>
      </aside>
    </div>
  );
}
