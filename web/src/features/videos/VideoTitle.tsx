import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { videoQuery } from "./queries";

export function VideoTitle({ id }: { id: string }) {
  const { t } = useTranslation();
  const video = useQuery({ ...videoQuery(id), retry: false });
  return <>{video.data?.title ?? t("videos.notFound.crumb")}</>;
}
