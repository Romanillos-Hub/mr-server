import { createFileRoute, Link, useNavigate } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { EditVideoScreen } from "@/features/videos/EditVideoScreen";
import { buttonVariants } from "@/ui/button";

export const Route = createFileRoute("/app/videos/$id/edit")({
  staticData: { crumb: "videos.edit" },
  component: EditVideo,
});

function EditVideo() {
  const { t } = useTranslation();
  const { id } = Route.useParams();
  const navigate = useNavigate();
  return (
    <EditVideoScreen
      id={id}
      cancel={
        <Link to="/app/videos/$id" params={{ id }} className={buttonVariants({ variant: "ghost" })}>
          {t("common.cancel")}
        </Link>
      }
      onEdited={(title) =>
        navigate({
          to: "/app/videos/$id",
          params: { id },
          state: (state) => ({ ...state, videoNotice: { kind: "edited", title } }),
        })
      }
    />
  );
}
