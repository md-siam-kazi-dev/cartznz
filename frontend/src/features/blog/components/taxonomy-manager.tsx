"use client";

import { useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { cn } from "@/lib/utils";

// Native-control wrappers, matching the codebase's form styling.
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
import { blogService } from "@/services/blog.service";

interface TaxonomyItem {
  id: string;
  name: string;
  slug: string;
  postCount: number;
  description?: string;
}

/**
 * Shared CRUD manager for blog categories and tags: create form
 * on top, rows with inline edit and two-step delete below.
 * Deleting also removes the reference from every article
 * (backend behavior).
 */
export function TaxonomyManager({ kind }: { kind: "categories" | "tags" }) {
  const queryClient = useQueryClient();
  const isCategory = kind === "categories";
  const noun = isCategory ? "category" : "tag";

  const [name, setName] = useState("");
  const [slug, setSlug] = useState("");
  const [description, setDescription] = useState("");
  const [editing, setEditing] = useState<TaxonomyItem | null>(null);
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const query = useQuery({
    queryKey: ["admin", "blog", kind],
    queryFn: () =>
      isCategory ? blogService.adminCategories() : blogService.adminTags(),
  });

  const invalidate = () =>
    void queryClient.invalidateQueries({ queryKey: ["admin", "blog"] });

  async function create() {
    if (!name.trim()) {
      toast.error(`A ${noun} name is required.`);
      return;
    }
    setBusy(true);
    try {
      if (isCategory) {
        await blogService.adminCreateCategory({
          name: name.trim(),
          slug: slug.trim() || undefined,
          description: description.trim() || undefined,
        });
      } else {
        await blogService.adminCreateTag({
          name: name.trim(),
          slug: slug.trim() || undefined,
        });
      }
      setName("");
      setSlug("");
      setDescription("");
      toast.success(`${isCategory ? "Category" : "Tag"} created.`);
      invalidate();
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setBusy(false);
    }
  }

  async function saveEdit() {
    if (!editing) return;
    setBusy(true);
    try {
      if (isCategory) {
        await blogService.adminUpdateCategory(editing.id, {
          name: editing.name,
          slug: editing.slug,
          description: editing.description ?? "",
        });
      } else {
        await blogService.adminUpdateTag(editing.id, {
          name: editing.name,
          slug: editing.slug,
        });
      }
      setEditing(null);
      toast.success("Saved.");
      invalidate();
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setBusy(false);
    }
  }

  async function remove(id: string) {
    setBusy(true);
    try {
      if (isCategory) {
        await blogService.adminDeleteCategory(id);
      } else {
        await blogService.adminDeleteTag(id);
      }
      setConfirmDeleteId(null);
      toast.success("Deleted — articles no longer reference it.");
      invalidate();
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setBusy(false);
    }
  }

  const items = (query.data ?? []) as TaxonomyItem[];

  return (
    <div className="space-y-6">
      <div className="space-y-3 rounded-md border border-border p-4">
        <p className="text-sm font-semibold">New {noun}</p>
        <div className="grid gap-3 sm:grid-cols-2">
          <div className="space-y-1">
            <Label htmlFor="tax-name">Name</Label>
            <Input
              id="tax-name"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder={isCategory ? "Buying Guides" : "smartphones"}
            />
          </div>
          <div className="space-y-1">
            <Label htmlFor="tax-slug">Slug (optional)</Label>
            <Input
              id="tax-slug"
              value={slug}
              onChange={(e) => setSlug(e.target.value)}
              placeholder="auto from name"
            />
          </div>
        </div>
        {isCategory && (
          <div className="space-y-1">
            <Label htmlFor="tax-desc">Description (optional)</Label>
            <Input
              id="tax-desc"
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              placeholder="Shown on the category page and used in its meta description"
            />
          </div>
        )}
        <Button onClick={() => void create()} disabled={busy}>
          Create {noun}
        </Button>
      </div>

      {query.isLoading ? (
        <p className="text-sm text-muted-foreground">Loading…</p>
      ) : items.length === 0 ? (
        <p className="text-sm text-muted-foreground">No {kind} yet.</p>
      ) : (
        <ul className="divide-y divide-border rounded-md border border-border">
          {items.map((item) =>
            editing?.id === item.id ? (
              <li key={item.id} className="space-y-2 p-3">
                <div className="grid gap-2 sm:grid-cols-2">
                  <Input
                    value={editing.name}
                    onChange={(e) =>
                      setEditing({ ...editing, name: e.target.value })
                    }
                    aria-label="Name"
                  />
                  <Input
                    value={editing.slug}
                    onChange={(e) =>
                      setEditing({ ...editing, slug: e.target.value })
                    }
                    aria-label="Slug"
                  />
                </div>
                {isCategory && (
                  <Input
                    value={editing.description ?? ""}
                    onChange={(e) =>
                      setEditing({ ...editing, description: e.target.value })
                    }
                    aria-label="Description"
                    placeholder="Description"
                  />
                )}
                <div className="flex gap-2">
                  <Button size="sm" onClick={() => void saveEdit()} disabled={busy}>
                    Save
                  </Button>
                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() => setEditing(null)}
                  >
                    Cancel
                  </Button>
                </div>
              </li>
            ) : (
              <li key={item.id} className="flex items-center gap-3 p-3">
                <div className="min-w-0 flex-1">
                  <p className="truncate text-sm font-medium">{item.name}</p>
                  <p className="truncate text-xs text-muted-foreground">
                    /blog/{isCategory ? "category" : "tag"}/{item.slug} ·{" "}
                    {item.postCount} article{item.postCount === 1 ? "" : "s"}
                  </p>
                </div>
                <Button
                  size="sm"
                  variant="outline"
                  onClick={() => setEditing(item)}
                >
                  Edit
                </Button>
                {confirmDeleteId === item.id ? (
                  <Button
                    size="sm"
                    variant="destructive"
                    disabled={busy}
                    onClick={() => void remove(item.id)}
                  >
                    Confirm delete
                  </Button>
                ) : (
                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() => setConfirmDeleteId(item.id)}
                  >
                    Delete
                  </Button>
                )}
              </li>
            ),
          )}
        </ul>
      )}
    </div>
  );
}
