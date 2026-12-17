import { lang as rootParamLang } from "next/root-params";

import { NotFoundContent } from "@/components/not-found-content";
import { getDictionary, isLang } from "@/lib/i18n";

export default async function LangNotFound() {
  const rawLang = await rootParamLang();
  const lang = isLang(rawLang) ? rawLang : "hu";

  return <NotFoundContent lang={lang} dict={getDictionary(lang)} />;
}
