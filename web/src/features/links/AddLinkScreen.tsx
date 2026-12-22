import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { newId } from "@/lib/prefixed-id";
import { LinkForm } from "./LinkForm";
import { useAddLink } from "./queries";

export function AddLinkScreen({
  cancel,
  onAdded,
}: {
  cancel: ReactNode;
  /** Resolves when the added link is on screen. */
  onAdded: (id: string, name: string) => Promise<void>;
}) {
  const { t } = useTranslation();
  const add = useAddLink();
  return (
    <>
      <h1 className="font-display text-2xl leading-tight font-bold tracking-display">{t("links.new")}</h1>
      <LinkForm
        submitLabel={t("links.form.add")}
        cancel={cancel}
        onSubmit={async (link) => {
          const id = newId("link");
          await add.mutateAsync({ id, ...link });
          await onAdded(id, link.name);
        }}
      />
    </>
  );
}
