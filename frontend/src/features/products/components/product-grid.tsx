import { Reveal } from "@/components/shared/reveal";
import type { Product } from "@/types/product";

import { ProductCard } from "./product-card";

export function ProductGrid({ products }: { products: Product[] }) {
  return (
    <div className="grid grid-cols-2 gap-3 sm:gap-4 md:grid-cols-3 xl:grid-cols-4">
      {products.map((product, index) => (
        // Stagger by column position so a row ripples in left-to-right
        // instead of every card animating in lockstep.
        <Reveal key={product.id} delay={(index % 4) * 0.06} className="h-full">
          <ProductCard product={product} />
        </Reveal>
      ))}
    </div>
  );
}
