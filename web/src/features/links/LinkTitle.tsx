import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { linkQuery } from "./queries";

export function LinkTitle({ id }: { id: string }) {
  const { t } = useTranslation();
  const link = useQuery({ ...linkQuery(id), retry: false });
  return <>{link.data?.name ?? t("links.notFound.crumb")}</>;
}
