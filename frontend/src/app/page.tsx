import { Container } from "@/components/shared/container";
import { Footer } from "@/components/storefront/footer";
import { Header } from "@/components/storefront/header";
import { Button } from "@/components/ui/button";

export default function Home() {
  return (
    <>
      <Header />
      <main className="flex flex-1 flex-col">
        <Container className="flex flex-1 flex-col items-start justify-center gap-6 py-24">
          <p className="text-sm font-medium uppercase tracking-widest text-muted-foreground">
            Global store · USD · Stripe
          </p>
          <h1 className="max-w-2xl text-4xl font-bold leading-tight tracking-tight sm:text-5xl">
            Discover products worth shopping for.
          </h1>
          <p className="max-w-xl text-lg text-muted-foreground">
            Our store is under construction. We are setting up the catalog —
            check back soon for the opening.
          </p>
          <Button size="lg" disabled>
            Shop now — opening soon
          </Button>
        </Container>
      </main>
      <Footer />
    </>
  );
}
