import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

/**
 * The first page of the administration: a welcome and what needs attention.
 * The route says what that is.
 */
export function HomeScreen({ children }: { children: ReactNode }) {
  const { t } = useTranslation();
  return (
    <section className="flex flex-col gap-6" aria-labelledby="home-title">
      <div className="flex flex-col gap-2">
        <h1 id="home-title" className="font-display text-2xl leading-tight font-bold tracking-display">
          {t("home.title")}
        </h1>
        <p className="max-w-prose text-text-muted">{t("home.body")}</p>
      </div>
      {children}
    </section>
  );
}
