import { useQuery } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { Skeleton } from "@/ui/skeleton";
import { useEditVideo, videoQuery } from "./queries";
import { VideoForm } from "./VideoForm";
import { VideoLoadFailed } from "./VideoLoadFailed";

export function EditVideoScreen({
  id,
  cancel,
  onEdited,
}: {
  id: string;
  cancel: ReactNode;
  /** Resolves when the edited video is on screen. */
  onEdited: (title: string) => Promise<void>;
}) {
  const { t } = useTranslation();
  const video = useQuery(videoQuery(id));
  const edit = useEditVideo(id);

  if (video.isPending) return <Skeleton className="h-64" />;
  if (video.isError) return <VideoLoadFailed error={video.error} onRetry={() => video.refetch()} />;
  const { title, description, imageUrl, videoUrl, position, downloadUrl, postUrl, qrCode } = video.data;
  return (
    <>
      <h1 className="font-display text-2xl leading-tight font-bold tracking-display break-words">
        {t("videos.editTitle", { title })}
      </h1>
      <VideoForm
        initial={{
          title,
          description,
          imageUrl,
          videoUrl,
          position,
          downloadUrl,
          postUrl,
          qrCode: qrCode ?? "",
        }}
        submitLabel={t("videos.form.save")}
        cancel={cancel}
        onSubmit={async (values, changed) => {
          await edit.mutateAsync(changed);
          await onEdited(values.title);
        }}
      />
    </>
  );
}
