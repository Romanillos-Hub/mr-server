import { useQuery } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { errorMessage } from "@/i18n";
import { Alert, AlertDescription, AlertTitle } from "@/ui/alert";
import { Button } from "@/ui/button";
import { Card, CardTitle } from "@/ui/card";
import { Skeleton } from "@/ui/skeleton";
import { pendingQuery } from "./queries";

/** For the home of the administration: what is waiting. */
export function PendingComments({ action }: { action: ReactNode }) {
  const { t } = useTranslation();
  const pending = useQuery(pendingQuery);
  return (
    <Card className="items-start" aria-busy={pending.isPending}>
      <CardTitle>{t("comments.pending.title")}</CardTitle>
      {pending.isPending && (
        <>
          <span className="sr-only" role="status">
            {t("comments.loading")}
          </span>
          <Skeleton className="h-6 w-64 max-w-full" />
        </>
      )}
      {pending.isError && (
        <Alert tone="danger">
          <AlertTitle>{t("comments.loadError")}</AlertTitle>
          <AlertDescription className="flex flex-col items-start gap-3">
            {errorMessage(pending.error)}
            <Button variant="outline" size="sm" onClick={() => pending.refetch()}>
              {t("common.retry")}
            </Button>
          </AlertDescription>
        </Alert>
      )}
      {pending.data && (
        <p>
          {pending.data.more
            ? t("comments.pending.more", { count: pending.data.count })
            : t("comments.pending.count", { count: pending.data.count })}
        </p>
      )}
      {action}
    </Card>
  );
}
