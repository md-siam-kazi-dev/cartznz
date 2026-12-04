"use client";

import { useMemo, useState, type FormEvent } from "react";
import { useRouter } from "next/navigation";
import {
  Elements,
  PaymentElement,
  useElements,
  useStripe,
} from "@stripe/react-stripe-js";
import { loadStripe } from "@stripe/stripe-js";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";

function PaymentFormInner({ orderId }: { orderId: string }) {
  const stripe = useStripe();
  const elements = useElements();
  const router = useRouter();
  const [busy, setBusy] = useState(false);

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    if (!stripe || !elements) return;
    setBusy(true);
    const returnUrl = `${window.location.origin}/checkout/confirmation?orderId=${orderId}`;
    const { error, paymentIntent } = await stripe.confirmPayment({
      elements,
      confirmParams: { return_url: returnUrl },
      redirect: "if_required",
    });
    if (error) {
      toast.error(error.message ?? "Payment could not be completed");
      setBusy(false);
      return;
    }
    if (
      paymentIntent &&
      (paymentIntent.status === "succeeded" ||
        paymentIntent.status === "processing")
    ) {
      router.push(`/checkout/confirmation?orderId=${orderId}`);
      return;
    }
    setBusy(false);
  }

  return (
    <form onSubmit={handleSubmit} className="flex flex-col gap-4">
      <PaymentElement />
      <Button type="submit" size="lg" disabled={!stripe || busy}>
        {busy ? "Processing payment…" : "Pay now"}
      </Button>
      <p className="text-xs text-muted-foreground">
        Payments are processed securely by Stripe. Your card details never
        touch our servers; the order is confirmed once Stripe notifies us.
      </p>
    </form>
  );
}

/** Stripe Payment Element bound to the clientSecret from POST /orders. */
export function StripePaymentForm({
  publishableKey,
  clientSecret,
  orderId,
}: {
  publishableKey: string;
  clientSecret: string;
  orderId: string;
}) {
  const stripePromise = useMemo(
    () => loadStripe(publishableKey),
    [publishableKey],
  );
  return (
    <Elements stripe={stripePromise} options={{ clientSecret }}>
      <PaymentFormInner orderId={orderId} />
    </Elements>
  );
}
