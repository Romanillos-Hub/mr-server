import { useTranslation } from "react-i18next";
import { Button } from "@/ui/button";
import { PageMessage } from "@/ui/page-message";

/**
 * Signed in, but without the role of the administration: a whole page, with
 * no navigation to places that would refuse. Signing out is the way out, to
 * come back with another account.
 */
export function NotAllowed({ onLogout }: { onLogout: () => void }) {
  const { t } = useTranslation();
  return (
    <PageMessage
      title={t("forbidden.title")}
      action={
        <Button variant="outline" onClick={onLogout}>
          {t("session.logout")}
        </Button>
      }
    >
      {t("forbidden.body")}
    </PageMessage>
  );
}
