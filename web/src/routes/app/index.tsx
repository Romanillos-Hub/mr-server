import { createFileRoute, Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { PendingComments } from "@/features/comments/PendingComments";
import { HomeScreen } from "@/features/shell/HomeScreen";
import { buttonVariants } from "@/ui/button";

export const Route = createFileRoute("/app/")({ component: Home });

function Home() {
  return (
    <HomeScreen>
      <PendingComments action={<ReviewLink />} />
    </HomeScreen>
  );
}

function ReviewLink() {
  const { t } = useTranslation();
  return (
    <Link to="/app/comments" search={{ state: "pending" }} className={buttonVariants()}>
      {t("comments.pending.review")}
    </Link>
  );
}
