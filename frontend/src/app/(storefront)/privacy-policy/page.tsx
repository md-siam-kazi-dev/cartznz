import type { Metadata } from "next";
import type { ReactNode } from "react";

import { Container } from "@/components/shared/container";

export const metadata: Metadata = {
  title: "Privacy Policy",
  description:
    "How Cartznz collects, uses, and protects your personal information.",
};

function Section({
  title,
  children,
}: {
  title: string;
  children: ReactNode;
}) {
  return (
    <section className="mt-10">
      <h2 className="text-lg font-semibold">{title}</h2>
      <div className="mt-3 flex flex-col gap-3 text-sm leading-6 text-muted-foreground">
        {children}
      </div>
    </section>
  );
}

function Points({ items }: { items: string[] }) {
  return (
    <ul className="list-disc pl-5">
      {items.map((item) => (
        <li key={item}>{item}</li>
      ))}
    </ul>
  );
}

export default function PrivacyPolicyPage() {
  return (
    <Container className="py-10 sm:py-14">
      <div className="max-w-3xl">
        <h1 className="text-3xl font-semibold">Privacy Policy</h1>
        <p className="mt-2 text-sm text-muted-foreground">
          Last updated: December 5, 2026
        </p>
        <p className="mt-6 text-sm leading-6 text-muted-foreground">
          Cartznz (&ldquo;we&rdquo;, &ldquo;us&rdquo;) runs the online store
          at www.cartznz.com. This policy explains what personal information
          we collect when you shop with us, why we collect it, and the
          choices you have. By using the store you agree to this policy.
        </p>

        <Section title="Information we collect">
          <p>
            <strong className="text-foreground">Account information.</strong>{" "}
            When you create an account we collect your name, email address,
            and optionally a phone number. Passwords are stored only as a
            secure hash — we never store your password in readable form. If
            you sign in with Google, we receive your name, email address,
            and basic profile information from Google; we never receive your
            Google password.
          </p>
          <p>
            <strong className="text-foreground">Order information.</strong>{" "}
            When you place an order we collect the delivery name and
            address, the items you buy, and your order history so we can
            fulfil the order and provide support.
          </p>
          <p>
            <strong className="text-foreground">Payment information.</strong>{" "}
            Payments are processed by Stripe. Your card details go directly
            to Stripe and never touch our servers; we store only the payment
            status and the reference Stripe returns to us.
          </p>
          <p>
            <strong className="text-foreground">
              Technical information.
            </strong>{" "}
            We receive standard technical data such as your IP address,
            browser type, and the pages you visit, which we use to run and
            secure the store.
          </p>
        </Section>

        <Section title="Cookies">
          <p>
            We use only the cookies the store needs to work: secure,
            HttpOnly cookies that keep you signed in and protect your
            session. Your light/dark theme choice is stored in your own
            browser. We do not use advertising or cross-site tracking
            cookies.
          </p>
        </Section>

        <Section title="How we use your information">
          <Points
            items={[
              "To run your account and provide the store's features.",
              "To process payments, fulfil orders, arrange delivery, and handle refunds.",
              "To answer your questions and provide customer support.",
              "To protect the store against fraud and abuse, and to meet our legal obligations.",
            ]}
          />
        </Section>

        <Section title="Who we share it with">
          <p>We share personal information only where the store needs it:</p>
          <Points
            items={[
              "Stripe, to process your payment and any refund.",
              "The fulfilment and delivery partners who pack and ship your order — they receive only the name, address, and items needed for delivery.",
              "The hosting and database providers that operate our infrastructure.",
            ]}
          />
          <p>We never sell your personal information.</p>
        </Section>

        <Section title="International processing">
          <p>
            Cartznz sells worldwide. Our infrastructure providers operate in
            the United States and other countries, so your information may
            be processed outside your own country, subject to this policy.
          </p>
        </Section>

        <Section title="How long we keep it">
          <p>
            We keep account and order information while your account is
            active and for as long as afterwards as we need it for legal,
            accounting, and support purposes. You can ask us to delete your
            account information at any time (see Your rights).
          </p>
        </Section>

        <Section title="Your rights">
          <p>
            You can view and update most of your information from your
            account pages. You may also email us to ask for a copy of your
            information, to correct it, or to delete your account and its
            personal information. We will respond within a reasonable time
            and no later than 30 days.
          </p>
        </Section>

        <Section title="Security">
          <p>
            Passwords are hashed with Argon2, sign-in sessions travel in
            secure HttpOnly cookies, and traffic to the store is encrypted
            in transit. No system is completely secure, but we work to
            protect your information with safeguards appropriate to an
            online store.
          </p>
        </Section>

        <Section title="Children">
          <p>
            The store is not directed at children, and we do not knowingly
            collect personal information from children under 13.
          </p>
        </Section>

        <Section title="Changes to this policy">
          <p>
            If we change this policy we will post the updated version on
            this page and update the date above. Significant changes will be
            announced on the store.
          </p>
        </Section>

        <Section title="Contact us">
          <p>
            Questions about this policy or your information: email us at{" "}
            <a
              href="mailto:itzsksiam@gmail.com"
              className="font-medium text-foreground underline underline-offset-4"
            >
              itzsksiam@gmail.com
            </a>
            .
          </p>
        </Section>
      </div>
    </Container>
  );
}
