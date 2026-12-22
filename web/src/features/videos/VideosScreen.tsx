import { useInfiniteQuery } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { PlusIcon } from "lucide-react";
import { useTranslation } from "react-i18next";
import { errorMessage } from "@/i18n";
import { useListTexts } from "@/i18n/list-texts";
import { Badge } from "@/ui/badge";
import { buttonVariants } from "@/ui/button";
import { PagedList } from "@/ui/paged-list";
import { videosQuery } from "./queries";
import { VideoNoticeAlert } from "./VideoNotice";

export function VideosScreen() {
  const { t } = useTranslation();
  const texts = useListTexts("videos");
  const videos = useInfiniteQuery(videosQuery);
  const add = (
    <Link to="/app/videos/new" className={buttonVariants()}>
      <PlusIcon aria-hidden="true" />
      {t("videos.new")}
    </Link>
  );
  return (
    <>
      <div className="flex flex-wrap items-center justify-between gap-4">
        <h1 className="font-display text-2xl leading-tight font-bold tracking-display">
          {t("videos.title")}
        </h1>
        {(videos.data?.length ?? 0) > 0 && add}
      </div>
      <VideoNoticeAlert />
      <PagedList
        label={t("videos.title")}
        query={videos}
        error={errorMessage(videos.error)}
        texts={texts}
        empty={
          <>
            <div>
              <p className="font-medium">{t("videos.empty.title")}</p>
              <p className="text-sm text-text-muted">{t("videos.empty.body")}</p>
            </div>
            {add}
          </>
        }
      >
        {(video) => (
          <li key={video.id}>
            <Link
              to="/app/videos/$id"
              params={{ id: video.id }}
              className="flex min-w-0 flex-col gap-1 rounded-lg border bg-surface px-4 py-3 transition-colors duration-fast hover:border-border-strong focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
            >
              <span className="flex items-center justify-between gap-3">
                <span className="truncate font-medium">{video.title}</span>
                <Badge tone={video.qrCode ? "info" : "neutral"}>
                  {t(video.qrCode ? "videos.withQr" : "videos.withoutQr")}
                </Badge>
              </span>
              <span className="line-clamp-2 text-sm break-words text-text-muted">{video.description}</span>
            </Link>
          </li>
        )}
      </PagedList>
    </>
  );
}
