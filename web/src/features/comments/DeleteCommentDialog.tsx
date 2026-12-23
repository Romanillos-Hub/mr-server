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
import { useDeleteComment } from "./queries";

export function DeleteCommentDialog({
  id,
  name,
  onDeleted,
}: {
  id: string;
  name: string;
  onDeleted: () => void;
}) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const remove = useDeleteComment(id);

  const onOpenChange = (next: boolean) => {
    if (next) remove.reset();
    // Closing after a refusal: what was refused may not be there any more.
    else if (remove.isError) void remove.refresh();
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
    await remove.refresh();
    onDeleted();
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogTrigger render={<Button variant="outline" aria-label={t("comments.delete.one", { name })} />}>
        <TrashIcon aria-hidden="true" />
        {t("comments.delete.action")}
      </DialogTrigger>
      <DialogContent closeLabel={t("common.close")}>
        <DialogHeader>
          <DialogTitle className="break-words">{t("comments.delete.title", { name })}</DialogTitle>
          <DialogDescription>{t("comments.delete.body")}</DialogDescription>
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
            {deleting ? t("common.deleting") : t("comments.delete.yes")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
