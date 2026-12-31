import { createContext, useContext, type ReactNode } from "react";
import type { Language } from "../types";
import { en, type Messages } from "./en";
import { zh } from "./zh";

const DICTS: Record<Language, Messages> = { zh, en };

interface I18nValue {
  lang: Language;
  setLang: (lang: Language) => void;
  t: Messages;
}

const I18nContext = createContext<I18nValue>({
  lang: "zh",
  setLang: () => {},
  t: zh,
});

export function I18nProvider({
  lang,
  setLang,
  children,
}: {
  lang: Language;
  setLang: (lang: Language) => void;
  children: ReactNode;
}) {
  const safeLang: Language = lang === "en" ? "en" : "zh";
  return (
    <I18nContext.Provider value={{ lang: safeLang, setLang, t: DICTS[safeLang] }}>
      {children}
    </I18nContext.Provider>
  );
}

export function useI18n() {
  return useContext(I18nContext);
}
