import { useRouterState } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { Alert, AlertDescription } from "@/ui/alert";

export type VideoNotice = { kind: "added" | "edited" | "deleted"; title: string };

/** As the notes' notice: it travels in the history entry's state (`main.tsx`). */
export function VideoNoticeAlert() {
  const { t } = useTranslation();
  const notice = useRouterState({ select: (state) => state.location.state.videoNotice });
  if (!notice) return null;
  return (
    <Alert tone="success" role="status">
      <AlertDescription>{t(`videos.done.${notice.kind}`, { title: notice.title })}</AlertDescription>
    </Alert>
  );
}

export function dropVideoNoticeOnReload() {
  const state = window.history.state as { videoNotice?: unknown } | null;
  if (state?.videoNotice) window.history.replaceState({ ...state, videoNotice: undefined }, "");
}
