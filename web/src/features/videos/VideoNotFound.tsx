import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { buttonVariants } from "@/ui/button";
import { PageMessage } from "@/ui/page-message";

export function VideoNotFound() {
  const { t } = useTranslation();
  return (
    <PageMessage
      size="region"
      title={t("videos.notFound.title")}
      action={
        <Link to="/app/videos" className={buttonVariants()}>
          {t("videos.notFound.back")}
        </Link>
      }
    >
      {t("videos.notFound.body")}
    </PageMessage>
  );
}
