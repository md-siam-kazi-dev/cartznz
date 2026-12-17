import type { ReactNode } from "react";

import { SmoothScroll } from "@/components/shared/smooth-scroll";
import { Footer } from "@/components/storefront/footer";
import { Header } from "@/components/storefront/header";

/**
 * Storefront chrome for every customer-facing page (home, products,
 * cart, checkout, wishlist, account, auth): the sticky Header — which
 * carries the dark-theme toggle — and the Footer always show. The
 * /admin area lives outside this route group and keeps its own shell.
 */
export default function StorefrontLayout({
  children,
}: {
  children: ReactNode;
}) {
  return (
    <SmoothScroll>
      <Header />
      <div className="page-enter">{children}</div>
      <Footer />
    </SmoothScroll>
  );
}
