"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { SlidersHorizontal } from "lucide-react";

import { Button } from "@/components/ui/button";
import type { Category } from "@/types/product";

export interface FilterValues {
  q?: string;
  category?: string;
  minPrice?: string; // cents, as in the URL/API
  maxPrice?: string;
  availability?: string;
  minRating?: string;
  onSale?: string;
  featured?: string;
  sort?: string;
}

const SORT_OPTIONS: { value: string; label: string }[] = [
  { value: "recommended", label: "Recommended" },
  { value: "newest", label: "Newest" },
  { value: "price_asc", label: "Price: low to high" },
  { value: "price_desc", label: "Price: high to low" },
  { value: "best_selling", label: "Best selling" },
  { value: "highest_rated", label: "Highest rated" },
];

const inputClass =
  "h-10 w-full rounded-md border border-input bg-background px-3 text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring";
const labelClass = "text-sm font-medium";

function centsToDollars(cents?: string): string {
  if (!cents) return "";
  const n = Number(cents);
  return Number.isFinite(n) ? String(n / 100) : "";
}

function dollarsToCents(dollars: string): string | undefined {
  const n = Number(dollars);
  if (dollars.trim() === "" || !Number.isFinite(n) || n < 0) return undefined;
  return String(Math.round(n * 100));
}

export function ProductFilters({
  categories,
  current,
  onApply,
}: {
  categories: Category[];
  current: FilterValues;
  /** When set, filters apply in place instead of navigating. */
  onApply?: (values: FilterValues) => void;
}) {
  const router = useRouter();
  const [open, setOpen] = useState(false);
  const [category, setCategory] = useState(current.category ?? "");
  const [minDollars, setMinDollars] = useState(centsToDollars(current.minPrice));
  const [maxDollars, setMaxDollars] = useState(centsToDollars(current.maxPrice));
  const [availability, setAvailability] = useState(current.availability ?? "");
  const [minRating, setMinRating] = useState(current.minRating ?? "");
  const [onSale, setOnSale] = useState(current.onSale === "true");
  const [featured, setFeatured] = useState(current.featured === "true");
  const [sort, setSort] = useState(current.sort ?? "recommended");

  function apply(event: React.FormEvent) {
    event.preventDefault();
    const params = new URLSearchParams();
    if (current.q) params.set("q", current.q);
    if (category) params.set("category", category);
    const min = dollarsToCents(minDollars);
    const max = dollarsToCents(maxDollars);
    if (min) params.set("minPrice", min);
    if (max) params.set("maxPrice", max);
    if (availability) params.set("availability", availability);
    if (minRating) params.set("minRating", minRating);
    if (onSale) params.set("onSale", "true");
    if (featured) params.set("featured", "true");
    if (sort && sort !== "recommended") params.set("sort", sort);
    const qs = params.toString();
    if (onApply) {
      onApply(Object.fromEntries(params.entries()));
    } else {
      router.push(qs ? `/products?${qs}` : "/products");
    }
    setOpen(false);
  }

  const renderForm = (idSuffix: string) => (
    <form onSubmit={apply} className="flex flex-col gap-5">
      <div className="flex flex-col gap-2">
        <label htmlFor={`filter-category-${idSuffix}`} className={labelClass}>
          Category
        </label>
        <select
          id={`filter-category-${idSuffix}`}
          value={category}
          onChange={(e) => setCategory(e.target.value)}
          className={inputClass}
        >
          <option value="">All categories</option>
          {categories.map((c) => (
            <option key={c.id} value={c.slug}>
              {c.parent_id ? `— ${c.name}` : c.name}
            </option>
          ))}
        </select>
      </div>

      <fieldset className="flex flex-col gap-2">
        <legend className={labelClass}>Price (USD)</legend>
        <div className="flex items-center gap-2">
          <input
            type="number"
            min="0"
            step="0.01"
            value={minDollars}
            onChange={(e) => setMinDollars(e.target.value)}
            placeholder="Min"
            aria-label="Minimum price in dollars"
            className={inputClass}
          />
          <span className="text-muted-foreground">–</span>
          <input
            type="number"
            min="0"
            step="0.01"
            value={maxDollars}
            onChange={(e) => setMaxDollars(e.target.value)}
            placeholder="Max"
            aria-label="Maximum price in dollars"
            className={inputClass}
          />
        </div>
      </fieldset>

      <div className="flex flex-col gap-2">
        <label htmlFor={`filter-availability-${idSuffix}`} className={labelClass}>
          Availability
        </label>
        <select
          id={`filter-availability-${idSuffix}`}
          value={availability}
          onChange={(e) => setAvailability(e.target.value)}
          className={inputClass}
        >
          <option value="">Any</option>
          <option value="in_stock">In stock</option>
          <option value="out_of_stock">Out of stock</option>
        </select>
      </div>

      <div className="flex flex-col gap-2">
        <label htmlFor={`filter-rating-${idSuffix}`} className={labelClass}>
          Minimum rating
        </label>
        <select
          id={`filter-rating-${idSuffix}`}
          value={minRating}
          onChange={(e) => setMinRating(e.target.value)}
          className={inputClass}
        >
          <option value="">Any rating</option>
          <option value="4">4 stars & up</option>
          <option value="3">3 stars & up</option>
          <option value="2">2 stars & up</option>
          <option value="1">1 star & up</option>
        </select>
      </div>

      <label className="flex items-center gap-2 text-sm">
        <input
          type="checkbox"
          checked={onSale}
          onChange={(e) => setOnSale(e.target.checked)}
          className="h-4 w-4"
        />
        On sale only
      </label>
      <label className="flex items-center gap-2 text-sm">
        <input
          type="checkbox"
          checked={featured}
          onChange={(e) => setFeatured(e.target.checked)}
          className="h-4 w-4"
        />
        Featured only
      </label>

      <div className="flex flex-col gap-2">
        <label htmlFor={`filter-sort-${idSuffix}`} className={labelClass}>
          Sort by
        </label>
        <select
          id={`filter-sort-${idSuffix}`}
          value={sort}
          onChange={(e) => setSort(e.target.value)}
          className={inputClass}
        >
          {SORT_OPTIONS.map((o) => (
            <option key={o.value} value={o.value}>
              {o.label}
            </option>
          ))}
        </select>
      </div>

      <div className="flex gap-2">
        <Button type="submit" className="flex-1">
          Apply filters
        </Button>
        <Button
          type="button"
          variant="outline"
          onClick={() =>
            onApply
              ? onApply(current.q ? { q: current.q } : {})
              : router.push(
                  current.q
                    ? `/products?q=${encodeURIComponent(current.q)}`
                    : "/products",
                )
          }
        >
          Clear
        </Button>
      </div>
    </form>
  );

  return (
    <>
      {/* Desktop sidebar */}
      <div className="hidden w-64 shrink-0 lg:block">{renderForm("desktop")}</div>
      {/* Mobile drawer (collapsible panel above the grid) */}
      <div className="lg:hidden">
        <Button
          type="button"
          variant="outline"
          onClick={() => setOpen((v) => !v)}
          aria-expanded={open}
          className="mb-4"
        >
          <SlidersHorizontal /> Filters & sorting
        </Button>
        {open && <div className="mb-6 rounded-xl border border-border p-4">{renderForm("mobile")}</div>}
      </div>
    </>
  );
}
