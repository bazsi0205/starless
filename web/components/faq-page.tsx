import { FaqList } from "@/components/faq-list";
import { PageHero } from "@/components/page-hero";
import type { Dictionary } from "@/lib/i18n/types";

export function FaqPage({ dict }: { dict: Dictionary }) {
  const copy = dict.faqPage;

  return (
    <main>
      <PageHero eyebrow={copy.eyebrow} title={copy.title} lead={copy.lead} />
      <section className="px-6 py-16 sm:py-20">
        <div className="mx-auto w-full max-w-3xl">
          <FaqList items={dict.faq.items} />
        </div>
      </section>
    </main>
  );
}
