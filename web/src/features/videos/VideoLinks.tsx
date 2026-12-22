import { PencilIcon, PlusIcon, TrashIcon } from "lucide-react";
import { type ReactNode, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { ApiError, isApiError, type Problem } from "@/api";
import { errorMessage } from "@/i18n";
import { Alert, AlertDescription } from "@/ui/alert";
import { Button } from "@/ui/button";
import { Card } from "@/ui/card";
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/ui/dialog";
import { useChangeVideoLinks, type VideoLink } from "./queries";

/** A link as a form holds it: `description` is `""` when there is none. */
type Values = Required<{ [K in keyof VideoLink]: string }>;

export interface VideoLinksProps {
  videoId: string;
  links: (Omit<VideoLink, "description"> & { description: string | null })[];
  /**
   * The form of a link. The links context has it, and a feature does not
   * import another, so the route hands it in.
   */
  linkForm: (props: {
    initial?: Values;
    submitLabel: string;
    onSubmit: (link: Values, changed: Partial<Values>) => Promise<void>;
    cancel: ReactNode;
  }) => ReactNode;
  /** And how a link reads. */
  linkDetails: (link: VideoLinksProps["links"][number]) => ReactNode;
}

/** The same problem the server answers, raised before sending. */
const repeated = () => new ApiError(409, [{ slug: "video-link-repeated", params: {}, attribute: "href" }]);

/** The API's problems with the list, renamed to the fields of the link being written. */
function ofThisLink(error: unknown, index: number): unknown {
  if (!isApiError(error)) return error;
  const prefix = `videoLinks.${index}.`;
  const problems = error.problems.map((problem): Problem => {
    if (problem.slug === "video-link-repeated") return { ...problem, attribute: "href" };
    const { attribute, ...rest } = problem;
    return attribute?.startsWith(prefix) ? { ...rest, attribute: attribute.slice(prefix.length) } : rest;
  });
  return new ApiError(error.status, problems as [Problem, ...Problem[]]);
}

/**
 * The links of one video: a part of the video, so every change sends the
 * whole list. A link is known by its address, which no other in the video
 * has.
 */
export function VideoLinks({ videoId, links, linkForm, linkDetails }: VideoLinksProps) {
  const { t } = useTranslation();
  const heading = useId();
  const change = useChangeVideoLinks(videoId);
  /** `""` for a new one, the address of the one being edited, or nothing. */
  const [editing, setEditing] = useState<string | null>(null);
  const [done, setDone] = useState<string>();

  const open = (href: string) => {
    setDone(undefined);
    setEditing(href);
  };
  const cancel = (
    <Button variant="ghost" onClick={() => setEditing(null)}>
      {t("common.cancel")}
    </Button>
  );

  const add = async (link: Values) => {
    let index = 0;
    try {
      await change.mutateAsync((current) => {
        if (current.some(({ href }) => href === link.href)) throw repeated();
        index = current.length;
        return [...current, link];
      });
    } catch (error) {
      throw ofThisLink(error, index);
    }
    setEditing(null);
    setDone(t("videos.links.done.added", { name: link.name }));
  };

  const edit = async (href: string, link: Values, changed: Partial<Values>) => {
    let index = 0;
    try {
      await change.mutateAsync((current) => {
        index = current.findIndex((one) => one.href === href);
        if (index < 0) throw new ApiError(404, "link-not-found");
        if (current.some((one, at) => at !== index && one.href === link.href)) throw repeated();
        return current.map((one, at) => (at === index ? { ...one, ...changed } : one));
      });
    } catch (error) {
      throw ofThisLink(error, index);
    }
    setEditing(null);
    setDone(t("videos.links.done.edited", { name: link.name }));
  };

  return (
    <section aria-labelledby={heading} className="flex flex-col gap-4">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <h2 id={heading} className="font-display text-xl leading-tight font-bold">
          {t("videos.links.title")}
        </h2>
        {editing !== "" && (
          <Button variant="outline" onClick={() => open("")}>
            <PlusIcon aria-hidden="true" />
            {t("videos.links.new")}
          </Button>
        )}
      </div>
      {done && (
        <Alert tone="success" role="status">
          <AlertDescription>{done}</AlertDescription>
        </Alert>
      )}
      {editing === "" && (
        <Card>
          <h3 className="font-medium">{t("videos.links.new")}</h3>
          {linkForm({ submitLabel: t("videos.links.add"), onSubmit: add, cancel })}
        </Card>
      )}
      {links.length === 0 && <p className="text-text-muted">{t("videos.links.empty")}</p>}
      {links.length > 0 && (
        <ul className="flex flex-col gap-2">
          {links.map((link) => (
            <li key={link.href}>
              <Card className="gap-3 p-4">
                <h3 className="font-medium break-words">{link.name}</h3>
                {editing === link.href ? (
                  linkForm({
                    initial: { ...link, description: link.description ?? "" },
                    submitLabel: t("videos.links.save"),
                    onSubmit: (values, changed) => edit(link.href, values, changed),
                    cancel,
                  })
                ) : (
                  <>
                    {linkDetails(link)}
                    <div className="flex flex-wrap justify-end gap-2">
                      <Button
                        variant="outline"
                        onClick={() => open(link.href)}
                        aria-label={t("videos.links.editOne", { name: link.name })}
                      >
                        <PencilIcon aria-hidden="true" />
                        {t("videos.edit")}
                      </Button>
                      <DeleteVideoLinkDialog
                        name={link.name}
                        onDelete={async () => {
                          setDone(undefined);
                          await change.mutateAsync((current) =>
                            current.filter((one) => one.href !== link.href),
                          );
                          setDone(t("videos.links.done.deleted", { name: link.name }));
                        }}
                      />
                    </div>
                  </>
                )}
              </Card>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

function DeleteVideoLinkDialog({ name, onDelete }: { name: string; onDelete: () => Promise<void> }) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const [failure, setFailure] = useState<unknown>();

  const confirm = async () => {
    setDeleting(true);
    setFailure(undefined);
    try {
      await onDelete();
      setOpen(false);
    } catch (error) {
      setFailure(error);
    } finally {
      setDeleting(false);
    }
  };

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        setFailure(undefined);
        setOpen(next);
      }}
    >
      <DialogTrigger render={<Button variant="outline" aria-label={t("videos.links.deleteOne", { name })} />}>
        <TrashIcon aria-hidden="true" />
        {t("videos.delete.action")}
      </DialogTrigger>
      <DialogContent closeLabel={t("common.close")}>
        <DialogHeader>
          <DialogTitle className="break-words">{t("videos.links.deleteTitle", { name })}</DialogTitle>
          <DialogDescription>{t("videos.links.deleteBody")}</DialogDescription>
        </DialogHeader>
        {failure !== undefined && (
          <Alert tone="danger">
            <AlertDescription>{errorMessage(failure)}</AlertDescription>
          </Alert>
        )}
        <DialogFooter>
          <DialogClose render={<Button variant="ghost" disabled={deleting} />}>
            {t("common.cancel")}
          </DialogClose>
          <Button variant="danger" pending={deleting} onClick={confirm}>
            {deleting ? t("common.deleting") : t("videos.delete.yes")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
