"use client";

import { useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import {
  AdminCard,
  AdminCardActions,
  AdminCardHeader,
  AdminCardRow,
  MobileCardList,
} from "@/components/admin/responsive-cards";
import { EmptyState } from "@/components/shared/empty-state";
import { TableSkeleton } from "@/components/skeletons/admin-skeletons";
import { Button } from "@/components/ui/button";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { ApiError } from "@/lib/api-error";
import { categoryService } from "@/services/category.service";
import type { Category } from "@/types/product";

const inputClass =
  "h-10 w-full rounded-md border border-input bg-background px-3 text-sm";
const labelClass = "flex flex-col gap-1 text-sm font-medium";

interface CategoryFormState {
  name: string;
  slug: string;
  description: string;
  parentId: string;
  isActive: boolean;
  sortOrder: number;
}

const EMPTY_FORM: CategoryFormState = {
  name: "",
  slug: "",
  description: "",
  parentId: "",
  isActive: true,
  sortOrder: 0,
};

export default function AdminCategoriesPage() {
  const queryClient = useQueryClient();
  const [editing, setEditing] = useState<Category | null>(null);
  const [form, setForm] = useState<CategoryFormState>(EMPTY_FORM);
  const [saving, setSaving] = useState(false);

  const categories = useQuery({
    queryKey: ["admin", "categories"],
    queryFn: () => categoryService.adminList(),
  });

  function invalidate() {
    queryClient.invalidateQueries({ queryKey: ["admin", "categories"] });
  }

  function startEdit(category: Category) {
    setEditing(category);
    setForm({
      name: category.name,
      slug: category.slug,
      description: category.description ?? "",
      parentId: category.parent_id ?? "",
      isActive: category.is_active,
      sortOrder: category.sort_order,
    });
  }

  function resetForm() {
    setEditing(null);
    setForm(EMPTY_FORM);
  }

  async function onSubmit(event: React.FormEvent) {
    event.preventDefault();
    setSaving(true);
    try {
      if (editing) {
        const parentChanged = (editing.parent_id ?? "") !== form.parentId;
        await categoryService.adminUpdate(editing.id, {
          name: form.name,
          slug: form.slug || undefined,
          description: form.description || null,
          is_active: form.isActive,
          sort_order: form.sortOrder,
          ...(parentChanged
            ? form.parentId
              ? { parent_id: form.parentId }
              : { clear_parent: true }
            : {}),
        });
        toast.success("Category updated");
      } else {
        await categoryService.adminCreate({
          name: form.name,
          slug: form.slug || undefined,
          description: form.description || undefined,
          parent_id: form.parentId || undefined,
          is_active: form.isActive,
          sort_order: form.sortOrder,
        });
        toast.success("Category created");
      }
      resetForm();
      invalidate();
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setSaving(false);
    }
  }

  async function onDelete(category: Category) {
    if (!window.confirm(`Delete category “${category.name}”?`)) return;
    try {
      await categoryService.adminDelete(category.id);
      toast.success(`Deleted ${category.name}`);
      if (editing?.id === category.id) resetForm();
      invalidate();
    } catch (error) {
      // A 409 means the category is still in use — surface the
      // backend's explanation rather than a generic failure.
      toast.error(
        error instanceof ApiError && error.status === 409
          ? error.message
          : adminErrorMessage(error),
      );
    }
  }

  const all = categories.data ?? [];

  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-2xl font-semibold tracking-tight">Categories</h1>

      <form
        onSubmit={onSubmit}
        className="flex max-w-xl flex-col gap-4 rounded-xl border border-border p-4"
      >
        <h2 className="text-base font-semibold">
          {editing ? `Edit “${editing.name}”` : "Add category"}
        </h2>
        <label className={labelClass}>
          Name
          <input
            className={inputClass}
            value={form.name}
            onChange={(e) => setForm({ ...form, name: e.target.value })}
            required
          />
        </label>
        <label className={labelClass}>
          Slug <span className="font-normal text-muted-foreground">(optional, auto-generated)</span>
          <input
            className={inputClass}
            value={form.slug}
            onChange={(e) => setForm({ ...form, slug: e.target.value })}
          />
        </label>
        <label className={labelClass}>
          Description
          <textarea
            rows={2}
            className="rounded-md border border-input bg-background px-3 py-2 text-sm"
            value={form.description}
            onChange={(e) => setForm({ ...form, description: e.target.value })}
          />
        </label>
        <div className="grid gap-4 sm:grid-cols-2">
          <label className={labelClass}>
            Parent category
            <select
              className={inputClass}
              value={form.parentId}
              onChange={(e) => setForm({ ...form, parentId: e.target.value })}
            >
              <option value="">None (top level)</option>
              {all
                .filter((c) => c.id !== editing?.id)
                .map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.name}
                  </option>
                ))}
            </select>
          </label>
          <label className={labelClass}>
            Sort order
            <input
              type="number"
              className={inputClass}
              value={form.sortOrder}
              onChange={(e) =>
                setForm({ ...form, sortOrder: Math.trunc(Number(e.target.value) || 0) })
              }
            />
          </label>
        </div>
        <label className="flex items-center gap-2 text-sm">
          <input
            type="checkbox"
            checked={form.isActive}
            onChange={(e) => setForm({ ...form, isActive: e.target.checked })}
          />
          Active (visible in the store)
        </label>
        <div className="flex gap-2">
          <Button type="submit" disabled={saving}>
            {saving ? "Saving…" : editing ? "Save changes" : "Create category"}
          </Button>
          {editing && (
            <Button type="button" variant="outline" onClick={resetForm}>
              Cancel edit
            </Button>
          )}
        </div>
      </form>

      {categories.isPending ? (
        <TableSkeleton rows={8} cols={6} />
      ) : categories.isError ? (
        <EmptyState
          title="Could not load categories"
          description={adminErrorMessage(categories.error)}
        />
      ) : all.length === 0 ? (
        <EmptyState
          title="No categories yet"
          description="Create the first category with the form above."
        />
      ) : (
        <>
        <MobileCardList>
          {all.map((c) => (
            <AdminCard key={c.id}>
              <AdminCardHeader title={c.name} />
              <AdminCardRow label="Slug">{c.slug}</AdminCardRow>
              <AdminCardRow label="Parent">
                {all.find((p) => p.id === c.parent_id)?.name ?? "Top level"}
              </AdminCardRow>
              <AdminCardRow label="Active">{c.is_active ? "Yes" : "No"}</AdminCardRow>
              <AdminCardRow label="Sort">{c.sort_order}</AdminCardRow>
              <AdminCardActions>
                <Button variant="outline" size="sm" onClick={() => startEdit(c)}>
                  Edit
                </Button>
                <Button variant="ghost" size="sm" onClick={() => onDelete(c)}>
                  Delete
                </Button>
              </AdminCardActions>
            </AdminCard>
          ))}
        </MobileCardList>
        <div className="hidden md:block">
        <div className="overflow-x-auto rounded-xl border border-border">
          <table className="w-full text-left text-sm">
            <thead className="bg-muted/60 text-xs uppercase tracking-wide text-muted-foreground">
              <tr>
                <th className="px-4 py-3 font-medium">Name</th>
                <th className="px-4 py-3 font-medium">Slug</th>
                <th className="px-4 py-3 font-medium">Parent</th>
                <th className="px-4 py-3 font-medium">Active</th>
                <th className="px-4 py-3 font-medium">Sort</th>
                <th className="px-4 py-3 font-medium">Actions</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border">
              {all.map((c) => (
                <tr key={c.id}>
                  <td className="px-4 py-3 font-medium">{c.name}</td>
                  <td className="px-4 py-3">{c.slug}</td>
                  <td className="px-4 py-3">
                    {all.find((p) => p.id === c.parent_id)?.name ?? "—"}
                  </td>
                  <td className="px-4 py-3">{c.is_active ? "Yes" : "No"}</td>
                  <td className="px-4 py-3 tabular-nums">{c.sort_order}</td>
                  <td className="px-4 py-3">
                    <span className="flex gap-2">
                      <Button variant="outline" size="sm" onClick={() => startEdit(c)}>
                        Edit
                      </Button>
                      <Button variant="ghost" size="sm" onClick={() => onDelete(c)}>
                        Delete
                      </Button>
                    </span>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        </div>
        </>
      )}
    </div>
  );
}
