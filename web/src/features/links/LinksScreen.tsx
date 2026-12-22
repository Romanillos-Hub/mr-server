import { useInfiniteQuery } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { PlusIcon } from "lucide-react";
import { useTranslation } from "react-i18next";
import { errorMessage } from "@/i18n";
import { useListTexts } from "@/i18n/list-texts";
import { buttonVariants } from "@/ui/button";
import { PagedList } from "@/ui/paged-list";
import { LinkNoticeAlert } from "./LinkNotice";
import { linksQuery } from "./queries";

/** The general links of the village. */
export function LinksScreen() {
  const { t } = useTranslation();
  const texts = useListTexts("links");
  const links = useInfiniteQuery(linksQuery);
  const add = (
    <Link to="/app/links/new" className={buttonVariants()}>
      <PlusIcon aria-hidden="true" />
      {t("links.new")}
    </Link>
  );
  return (
    <>
      <div className="flex flex-wrap items-center justify-between gap-4">
        <h1 className="font-display text-2xl leading-tight font-bold tracking-display">{t("links.title")}</h1>
        {(links.data?.length ?? 0) > 0 && add}
      </div>
      <LinkNoticeAlert />
      <PagedList
        label={t("links.title")}
        query={links}
        error={errorMessage(links.error)}
        texts={texts}
        empty={
          <>
            <div>
              <p className="font-medium">{t("links.empty.title")}</p>
              <p className="text-sm text-text-muted">{t("links.empty.body")}</p>
            </div>
            {add}
          </>
        }
      >
        {(link) => (
          <li key={link.id}>
            <Link
              to="/app/links/$id"
              params={{ id: link.id }}
              className="flex min-w-0 flex-col gap-1 rounded-lg border bg-surface px-4 py-3 transition-colors duration-fast hover:border-border-strong focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
            >
              <span className="truncate font-medium">{link.name}</span>
              <span className="truncate text-sm text-text-muted">{link.href}</span>
              {link.description && (
                <span className="line-clamp-2 text-sm break-words text-text-muted">{link.description}</span>
              )}
            </Link>
          </li>
        )}
      </PagedList>
    </>
  );
}
