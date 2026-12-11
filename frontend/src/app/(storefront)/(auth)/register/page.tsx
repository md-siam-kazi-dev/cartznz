import type { Metadata } from "next";
import { connection } from "next/server";

import { RegisterForm } from "@/features/auth/components/register-form";
import { GuestOnly } from "@/features/auth/components/guest-only";

export const metadata: Metadata = {
  title: "Create account",
  robots: { index: false, follow: false },
};

export default async function RegisterPage() {
  await connection();
  return (
    <GuestOnly>
      <div className="flex flex-col items-center gap-2 text-center">
        <h1 className="text-2xl font-bold tracking-tight">Create your account</h1>
        <p className="text-sm text-muted-foreground">
          Shop globally — prices in USD, secure checkout by Stripe.
        </p>
      </div>
      <RegisterForm />
    </GuestOnly>
  );
}
