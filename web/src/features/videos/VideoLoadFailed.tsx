import { useTranslation } from "react-i18next";
import { isApiError } from "@/api";
import { errorMessage } from "@/i18n";
import { Alert, AlertDescription, AlertTitle } from "@/ui/alert";
import { Button } from "@/ui/button";
import { VideoNotFound } from "./VideoNotFound";

export function VideoLoadFailed({ error, onRetry }: { error: unknown; onRetry: () => void }) {
  const { t } = useTranslation();
  if (isApiError(error) && error.status === 404) return <VideoNotFound />;
  return (
    <Alert tone="danger">
      <AlertTitle>{t("failed.title")}</AlertTitle>
      <AlertDescription className="flex flex-col items-start gap-3">
        {errorMessage(error)}
        <Button variant="outline" size="sm" onClick={onRetry}>
          {t("common.retry")}
        </Button>
      </AlertDescription>
    </Alert>
  );
}
