import { TrashIcon } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { errorMessage } from "@/i18n";
import { Alert, AlertDescription } from "@/ui/alert";
import { Button } from "@/ui/button";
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
import { useDeleteVideo } from "./queries";

/** Names the video and everything that is lost with it. */
export function DeleteVideoDialog({
  id,
  title,
  hasQr,
  onDeleted,
}: {
  id: string;
  title: string;
  hasQr: boolean;
  onDeleted: (title: string) => Promise<void>;
}) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const remove = useDeleteVideo(id);

  const onOpenChange = (next: boolean) => {
    if (next) remove.reset();
    setOpen(next);
  };

  const confirm = async () => {
    setDeleting(true);
    try {
      await remove.mutateAsync();
    } catch {
      setDeleting(false);
      return; // shown in the dialog, which stays open
    }
    await onDeleted(title);
    remove.forget();
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogTrigger render={<Button variant="outline" />}>
        <TrashIcon aria-hidden="true" />
        {t("videos.delete.action")}
      </DialogTrigger>
      <DialogContent closeLabel={t("common.close")}>
        <DialogHeader>
          <DialogTitle className="break-words">{t("videos.delete.title", { title })}</DialogTitle>
          <DialogDescription>
            {t("videos.delete.body")} {hasQr && t("videos.delete.qr")}
          </DialogDescription>
        </DialogHeader>
        {remove.isError && (
          <Alert tone="danger">
            <AlertDescription>{errorMessage(remove.error)}</AlertDescription>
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
