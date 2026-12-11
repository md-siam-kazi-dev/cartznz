import type { Metadata } from "next";
import { connection } from "next/server";

import { LoginForm } from "@/features/auth/components/login-form";
import { GuestOnly } from "@/features/auth/components/guest-only";

export const metadata: Metadata = {
  title: "Sign in",
  robots: { index: false, follow: false },
};

export default async function LoginPage() {
  // Render per request instead of a static shell with a streamed
  // hole: the guest check is runtime data, and the streamed form
  // caused a hydration mismatch + layout shift under PageSpeed.
  await connection();
  return (
    <GuestOnly>
      <div className="flex flex-col items-center gap-2 text-center">
        <h1 className="text-2xl font-bold tracking-tight">Welcome back</h1>
        <p className="text-sm text-muted-foreground">
          Sign in to your Cartznz account.
        </p>
      </div>
      <LoginForm />
    </GuestOnly>
  );
}
