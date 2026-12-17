import { notFound } from "next/navigation";

import { isLang, type Lang } from "@/lib/i18n";

/** A route paraméterből biztonságos nyelvet csinál; ismeretlen nyelv esetén 404. */
export function requireLang(value: string): Lang {
  if (isLang(value)) return value;
  notFound();
}
