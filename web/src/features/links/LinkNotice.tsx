import { useRouterState } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { Alert, AlertDescription } from "@/ui/alert";

export type LinkNotice = { kind: "added" | "edited" | "deleted"; name: string };

/** As the videos' notice: it travels in the history entry's state (`main.tsx`). */
export function LinkNoticeAlert() {
  const { t } = useTranslation();
  const notice = useRouterState({ select: (state) => state.location.state.linkNotice });
  if (!notice) return null;
  return (
    <Alert tone="success" role="status">
      <AlertDescription>{t(`links.done.${notice.kind}`, { name: notice.name })}</AlertDescription>
    </Alert>
  );
}

export function dropLinkNoticeOnReload() {
  const state = window.history.state as { linkNotice?: unknown } | null;
  if (state?.linkNotice) window.history.replaceState({ ...state, linkNotice: undefined }, "");
}
