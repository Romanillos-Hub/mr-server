import { createFileRoute, Link, useNavigate } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { AddVideoScreen } from "@/features/videos/AddVideoScreen";
import { buttonVariants } from "@/ui/button";

export const Route = createFileRoute("/app/videos/new")({
  staticData: { crumb: "videos.new" },
  component: AddVideo,
});

function AddVideo() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  return (
    <AddVideoScreen
      cancel={
        <Link to="/app/videos" className={buttonVariants({ variant: "ghost" })}>
          {t("common.cancel")}
        </Link>
      }
      onAdded={(id, title) =>
        navigate({
          to: "/app/videos/$id",
          params: { id },
          state: (state) => ({ ...state, videoNotice: { kind: "added", title } }),
        })
      }
    />
  );
}
