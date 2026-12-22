import { useQuery } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { PencilIcon } from "lucide-react";
import { useTranslation } from "react-i18next";
import { buttonVariants } from "@/ui/button";
import { Card } from "@/ui/card";
import { Skeleton } from "@/ui/skeleton";
import { DeleteLinkDialog } from "./DeleteLinkDialog";
import { LinkDetails } from "./LinkDetails";
import { LinkLoadFailed } from "./LinkLoadFailed";
import { LinkNoticeAlert } from "./LinkNotice";
import { linkQuery } from "./queries";

export function LinkScreen({ id, onDeleted }: { id: string; onDeleted: (name: string) => Promise<void> }) {
  const { t } = useTranslation();
  const link = useQuery(linkQuery(id));

  if (link.isPending) return <Skeleton className="h-64" />;
  if (link.isError) return <LinkLoadFailed error={link.error} onRetry={() => link.refetch()} />;
  return (
    <article className="flex flex-col gap-6">
      <LinkNoticeAlert />
      <header className="flex flex-col gap-3">
        <h1 className="font-display text-2xl leading-tight font-bold tracking-display break-words">
          {link.data.name}
        </h1>
        <div className="flex flex-wrap gap-2">
          <Link to="/app/links/$id/edit" params={{ id }} className={buttonVariants({ variant: "outline" })}>
            <PencilIcon aria-hidden="true" />
            {t("links.edit")}
          </Link>
          <DeleteLinkDialog id={id} name={link.data.name} onDeleted={onDeleted} />
        </div>
      </header>
      <Card>
        <LinkDetails link={link.data} />
      </Card>
    </article>
  );
}
