import { useQuery } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { Skeleton } from "@/ui/skeleton";
import { LinkForm } from "./LinkForm";
import { LinkLoadFailed } from "./LinkLoadFailed";
import { linkQuery, useEditLink } from "./queries";

export function EditLinkScreen({
  id,
  cancel,
  onEdited,
}: {
  id: string;
  cancel: ReactNode;
  /** Resolves when the edited link is on screen. */
  onEdited: (name: string) => Promise<void>;
}) {
  const { t } = useTranslation();
  const link = useQuery(linkQuery(id));
  const edit = useEditLink(id);

  if (link.isPending) return <Skeleton className="h-64" />;
  if (link.isError) return <LinkLoadFailed error={link.error} onRetry={() => link.refetch()} />;
  const { kind, name, icon, href, description } = link.data;
  return (
    <>
      <h1 className="font-display text-2xl leading-tight font-bold tracking-display break-words">
        {t("links.editTitle", { name })}
      </h1>
      <LinkForm
        initial={{ kind, name, icon, href, description: description ?? "" }}
        submitLabel={t("links.form.save")}
        cancel={cancel}
        onSubmit={async (values, changed) => {
          await edit.mutateAsync(changed);
          await onEdited(values.name);
        }}
      />
    </>
  );
}
