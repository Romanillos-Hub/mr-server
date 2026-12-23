import { useTranslation } from "react-i18next";
import { isWebAddress } from "@/lib/web-address";
import { ExternalLink } from "@/ui/external-link";

/**
 * What a link says. An icon may be an image's address: it is shown as a link,
 * not as the image, because images of other origins are not allowed.
 */
export function LinkDetails({
  link,
}: {
  link: { kind: string; href: string; icon: string; description?: string | null };
}) {
  const { t } = useTranslation();
  return (
    <dl className="grid gap-x-4 gap-y-2 text-sm sm:grid-cols-[8rem_minmax(0,1fr)]">
      <dt className="text-text-muted">{t("links.form.href")}</dt>
      <dd>
        <ExternalLink href={link.href}>{link.href}</ExternalLink>
      </dd>
      <dt className="text-text-muted">{t("links.form.kind")}</dt>
      <dd className="break-words">{link.kind}</dd>
      <dt className="text-text-muted">{t("links.form.icon")}</dt>
      <dd className="break-all">
        {isWebAddress(link.icon) ? <ExternalLink href={link.icon}>{link.icon}</ExternalLink> : link.icon}
      </dd>
      <dt className="text-text-muted">{t("links.form.description")}</dt>
      <dd className="break-words whitespace-pre-wrap">{link.description || t("links.noDescription")}</dd>
    </dl>
  );
}
