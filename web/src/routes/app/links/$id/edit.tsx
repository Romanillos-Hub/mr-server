import { createFileRoute, Link, useNavigate } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { EditLinkScreen } from "@/features/links/EditLinkScreen";
import { buttonVariants } from "@/ui/button";

export const Route = createFileRoute("/app/links/$id/edit")({
  staticData: { crumb: "links.edit" },
  component: EditLink,
});

function EditLink() {
  const { t } = useTranslation();
  const { id } = Route.useParams();
  const navigate = useNavigate();
  return (
    <EditLinkScreen
      id={id}
      cancel={
        <Link to="/app/links/$id" params={{ id }} className={buttonVariants({ variant: "ghost" })}>
          {t("common.cancel")}
        </Link>
      }
      onEdited={(name) =>
        navigate({
          to: "/app/links/$id",
          params: { id },
          state: (state) => ({ ...state, linkNotice: { kind: "edited", name } }),
        })
      }
    />
  );
}
