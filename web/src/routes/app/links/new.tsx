import { createFileRoute, Link, useNavigate } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { AddLinkScreen } from "@/features/links/AddLinkScreen";
import { buttonVariants } from "@/ui/button";

export const Route = createFileRoute("/app/links/new")({
  staticData: { crumb: "links.new" },
  component: AddLink,
});

function AddLink() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  return (
    <AddLinkScreen
      cancel={
        <Link to="/app/links" className={buttonVariants({ variant: "ghost" })}>
          {t("common.cancel")}
        </Link>
      }
      onAdded={(id, name) =>
        navigate({
          to: "/app/links/$id",
          params: { id },
          state: (state) => ({ ...state, linkNotice: { kind: "added", name } }),
        })
      }
    />
  );
}
