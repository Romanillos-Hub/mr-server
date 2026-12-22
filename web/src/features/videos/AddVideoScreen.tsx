import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { newId } from "@/lib/prefixed-id";
import { useAddVideo } from "./queries";
import { VideoForm } from "./VideoForm";

export function AddVideoScreen({
  cancel,
  onAdded,
}: {
  cancel: ReactNode;
  /** Resolves when the added video is on screen. */
  onAdded: (id: string, title: string) => Promise<void>;
}) {
  const { t } = useTranslation();
  const add = useAddVideo();
  return (
    <>
      <h1 className="font-display text-2xl leading-tight font-bold tracking-display">{t("videos.new")}</h1>
      <VideoForm
        submitLabel={t("videos.form.add")}
        cancel={cancel}
        onSubmit={async (video) => {
          const id = newId("vid");
          await add.mutateAsync({ id, ...video });
          await onAdded(id, video.title);
        }}
      />
    </>
  );
}
