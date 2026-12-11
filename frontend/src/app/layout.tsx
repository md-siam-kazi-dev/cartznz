import type { Metadata } from "next";
import { Geist, Geist_Mono } from "next/font/google";
import "./globals.css";

import { Providers } from "./providers";
import { APP_URL } from "@/constants";

const SITE_DESCRIPTION =
  "Cartznz is a global single-vendor store. Prices in USD, payments by Stripe.";

const geistSans = Geist({
  variable: "--font-geist-sans",
  subsets: ["latin"],
});

const geistMono = Geist_Mono({
  variable: "--font-geist-mono",
  subsets: ["latin"],
});

export const metadata: Metadata = {
  // metadataBase makes relative canonical/OpenGraph URLs on child
  // pages resolve against NEXT_PUBLIC_APP_URL (localhost by default).
  metadataBase: new URL(APP_URL),
  title: {
    default: "Cartznz — Global Store",
    template: "%s | Cartznz",
  },
  description: SITE_DESCRIPTION,
  openGraph: {
    type: "website",
    siteName: "Cartznz",
    title: "Cartznz — Global Store",
    description: SITE_DESCRIPTION,
    url: "/",
  },
  twitter: {
    card: "summary_large_image",
    title: "Cartznz — Global Store",
    description: SITE_DESCRIPTION,
  },
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html
      lang="en"
      suppressHydrationWarning
      className={`${geistSans.variable} ${geistMono.variable} h-full antialiased`}
    >
      <body className="flex min-h-full flex-col bg-background text-foreground">
        {/* Scroll-reveal starts hidden and is revealed by JS; without
            JS the content must simply be visible. */}
        <noscript>
          <style>{`.reveal{opacity:1;transform:none}`}</style>
        </noscript>
        <Providers>{children}</Providers>
      </body>
    </html>
  );
}
