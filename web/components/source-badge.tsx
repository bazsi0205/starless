import type { Dictionary } from "@/lib/i18n/types";
import type { NewsSource } from "@/lib/news";

type SourceBadgeProps = {
  dict: Dictionary;
  source: NewsSource;
};

/** Jelvény, amely megmutatja, hogy a hírek a Rust API-ból vagy a helyi tartalomból jöttek. */
export function SourceBadge({ dict, source }: SourceBadgeProps) {
  const fromApi = source === "api";

  return (
    <span
      className={`inline-flex items-center gap-2 rounded-full border px-3 py-1 text-[11px] font-medium ${
        fromApi
          ? "border-emerald-400/25 bg-emerald-400/10 text-emerald-200"
          : "border-amber-400/25 bg-amber-400/10 text-amber-200"
      }`}
      title={dict.news.sourceLabel}
    >
      <span
        className={`h-1.5 w-1.5 rounded-full ${
          fromApi ? "bg-emerald-400" : "bg-amber-300"
        }`}
        aria-hidden="true"
      />
      {dict.news.sourceLabel}:{" "}
      {fromApi ? dict.news.sourceApi : dict.news.sourceLocal}
    </span>
  );
}
