import { useTranslation } from "react-i18next";
import { isApiError } from "@/api";
import { errorMessage } from "@/i18n";
import { Alert, AlertDescription, AlertTitle } from "@/ui/alert";
import { Button } from "@/ui/button";
import { LinkNotFound } from "./LinkNotFound";

/** A link that could not be loaded: not found in the shell, or a failure with retry. */
export function LinkLoadFailed({ error, onRetry }: { error: unknown; onRetry: () => void }) {
  const { t } = useTranslation();
  if (isApiError(error) && error.status === 404) return <LinkNotFound />;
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
