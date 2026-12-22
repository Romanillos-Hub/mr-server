import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { buttonVariants } from "@/ui/button";
import { PageMessage } from "@/ui/page-message";

export function LinkNotFound() {
  const { t } = useTranslation();
  return (
    <PageMessage
      size="region"
      title={t("links.notFound.title")}
      action={
        <Link to="/app/links" className={buttonVariants()}>
          {t("links.notFound.back")}
        </Link>
      }
    >
      {t("links.notFound.body")}
    </PageMessage>
  );
}
