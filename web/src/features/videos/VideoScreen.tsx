import { useQuery } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { PencilIcon } from "lucide-react";
import { useTranslation } from "react-i18next";
import { formatDateTime } from "@/lib/format";
import { buttonVariants } from "@/ui/button";
import { Card, CardTitle } from "@/ui/card";
import { ExternalLink } from "@/ui/external-link";
import { Skeleton } from "@/ui/skeleton";
import { DeleteVideoDialog } from "./DeleteVideoDialog";
import { videoQuery } from "./queries";
import { VideoLinks, type VideoLinksProps } from "./VideoLinks";
import { VideoLoadFailed } from "./VideoLoadFailed";
import { VideoNoticeAlert } from "./VideoNotice";
import { VideoQr } from "./VideoQr";

/** One video: what it says, its QR and its links, and what can be done with it. */
export function VideoScreen({
  id,
  onDeleted,
  linkForm,
  linkDetails,
}: {
  id: string;
  onDeleted: (title: string) => Promise<void>;
} & Pick<VideoLinksProps, "linkForm" | "linkDetails">) {
  const { t, i18n } = useTranslation();
  const video = useQuery(videoQuery(id));

  if (video.isPending) return <Skeleton className="h-64" />;
  if (video.isError) return <VideoLoadFailed error={video.error} onRetry={() => video.refetch()} />;
  const { title, description, imageUrl, videoUrl, downloadUrl, postUrl, position, qrCode } = video.data;
  const { videoLinks, createdAt, updatedAt } = video.data;
  const addresses = { imageUrl, videoUrl, downloadUrl, postUrl };
  return (
    <article className="flex flex-col gap-6">
      <VideoNoticeAlert />
      <header className="flex flex-col gap-3">
        <h1 className="font-display text-2xl leading-tight font-bold tracking-display break-words">
          {title}
        </h1>
        <p className="flex flex-wrap gap-x-4 text-sm text-text-muted">
          <span>{t("videos.created", { date: formatDateTime(createdAt, i18n.language) })}</span>
          {updatedAt !== createdAt && (
            <span>{t("videos.updated", { date: formatDateTime(updatedAt, i18n.language) })}</span>
          )}
        </p>
        <div className="flex flex-wrap gap-2">
          <Link to="/app/videos/$id/edit" params={{ id }} className={buttonVariants({ variant: "outline" })}>
            <PencilIcon aria-hidden="true" />
            {t("videos.edit")}
          </Link>
          <DeleteVideoDialog id={id} title={title} hasQr={!!qrCode} onDeleted={onDeleted} />
        </div>
      </header>
      <p className="break-words whitespace-pre-wrap">{description}</p>
      <Card>
        <CardTitle>{t("videos.details")}</CardTitle>
        <dl className="grid gap-x-4 gap-y-2 text-sm sm:grid-cols-[10rem_minmax(0,1fr)]">
          {(["imageUrl", "videoUrl", "downloadUrl", "postUrl"] as const).map((field) => (
            <div key={field} className="contents">
              <dt className="text-text-muted">{t(`videos.form.${field}`)}</dt>
              <dd>
                <ExternalLink href={addresses[field]}>{addresses[field]}</ExternalLink>
              </dd>
            </div>
          ))}
          <dt className="text-text-muted">{t("videos.form.latitude")}</dt>
          <dd>{position.latitude}</dd>
          <dt className="text-text-muted">{t("videos.form.longitude")}</dt>
          <dd>{position.longitude}</dd>
          <dt className="text-text-muted">{t("videos.form.qrCode")}</dt>
          <dd className="break-all">{qrCode ?? t("videos.withoutQr")}</dd>
        </dl>
      </Card>
      <VideoQr title={title} code={qrCode} />
      <VideoLinks videoId={id} links={videoLinks} linkForm={linkForm} linkDetails={linkDetails} />
    </article>
  );
}
