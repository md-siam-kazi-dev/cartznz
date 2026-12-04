"use client";

import { Suspense } from "react";
import Link from "next/link";
import { useSearchParams } from "next/navigation";
import { useQuery } from "@tanstack/react-query";
import { CheckCircle2, Clock, XCircle } from "lucide-react";

import { Container } from "@/components/shared/container";
import { Button } from "@/components/ui/button";
import { formatUsd } from "@/lib/utils";
import { orderService } from "@/services/order.service";

function ConfirmationInner() {
  const searchParams = useSearchParams();
  const orderId = searchParams.get("orderId");

  const query = useQuery({
    queryKey: ["orders", orderId],
    queryFn: () => orderService.get(orderId as string),
    enabled: !!orderId,
    retry: false,
    // Poll while the webhook has not confirmed the payment yet.
    refetchInterval: (q) =>
      q.state.data && q.state.data.payment_status === "pending" ? 3000 : false,
  });
  const order = query.data;

  if (!orderId) {
    return (
      <p className="text-sm text-muted-foreground">
        No order was specified. Check your{" "}
        <Link href="/account/orders" className="underline">
          order history
        </Link>
        .
      </p>
    );
  }
  if (query.isLoading || !order) {
    return <p className="text-sm text-muted-foreground">Loading your order…</p>;
  }

  const paid = order.payment_status === "paid";
  const failed =
    order.payment_status === "failed" || order.order_status === "cancelled";

  return (
    <div className="mx-auto flex max-w-lg flex-col items-center gap-4 text-center">
      {paid ? (
        <CheckCircle2 className="h-14 w-14 text-success" />
      ) : failed ? (
        <XCircle className="h-14 w-14 text-destructive" />
      ) : (
        <Clock className="h-14 w-14 text-warning" />
      )}
      <h1 className="text-3xl font-semibold tracking-tight">
        {paid
          ? "Payment confirmed — thank you!"
          : failed
            ? "Payment did not go through"
            : "Payment is being confirmed"}
      </h1>
      <p className="text-muted-foreground">
        Order <strong>{order.order_number}</strong> ·{" "}
        {formatUsd(order.pricing.total)}
      </p>
      {paid && (
        <p className="text-sm text-muted-foreground">
          Your payment was confirmed by Stripe and your order is being
          prepared. You can follow it from your account.
        </p>
      )}
      {failed && (
        <p className="text-sm text-muted-foreground">
          The payment failed or was cancelled, so this order was cancelled and
          any reserved stock was released. No charge was completed — you can
          try again from your cart.
        </p>
      )}
      {!paid && !failed && (
        <p className="text-sm text-muted-foreground">
          Stripe has received your payment and we are waiting for the final
          confirmation webhook. This page refreshes automatically — if it
          stays pending for more than a few minutes, check your order history.
        </p>
      )}
      <div className="flex gap-2">
        <Button asChild>
          <Link href={`/account/orders/${order.id}`}>View order</Link>
        </Button>
        <Button asChild variant="outline">
          <Link href="/products">Continue shopping</Link>
        </Button>
      </div>
    </div>
  );
}

export default function CheckoutConfirmationPage() {
  return (
    <Container className="py-16">
      <Suspense
        fallback={<p className="text-sm text-muted-foreground">Loading…</p>}
      >
        <ConfirmationInner />
      </Suspense>
    </Container>
  );
}
