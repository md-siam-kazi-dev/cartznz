import { Container } from "@/components/shared/container";

export function Footer() {
  return (
    <footer className="border-t border-border">
      <Container className="flex flex-col gap-2 py-8 text-sm text-muted-foreground sm:flex-row sm:items-center sm:justify-between">
        <span className="font-semibold text-foreground">CARTZNZ</span>
        <span>Global store — prices in USD, payments by Stripe.</span>
        <span>© Cartznz. All rights reserved.</span>
      </Container>
    </footer>
  );
}
