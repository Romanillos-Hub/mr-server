import { keepPreviousData, useInfiniteQuery } from "@tanstack/react-query";
import { CheckIcon, EyeOffIcon } from "lucide-react";
import { type ReactNode, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { errorMessage } from "@/i18n";
import { useListTexts } from "@/i18n/list-texts";
import { formatDateTime } from "@/lib/format";
import { Alert, AlertDescription } from "@/ui/alert";
import { Badge } from "@/ui/badge";
import { Button } from "@/ui/button";
import { Card } from "@/ui/card";
import { Field, FieldLabel } from "@/ui/field";
import { NativeSelect } from "@/ui/native-select";
import { PagedList } from "@/ui/paged-list";
import { DeleteCommentDialog } from "./DeleteCommentDialog";
import { type Comment, type CommentState, commentsQuery, STATES, useReviewComment } from "./queries";

/**
 * What people wrote about the videos, and its review. The filter is the
 * server's work and lives in the address.
 */
export function CommentsScreen({
  state,
  onState,
  videoLink,
}: {
  state: CommentState | undefined;
  onState: (state: CommentState | undefined) => void;
  /** A link to the video's page, which the route knows. */
  videoLink: (id: string, title: string) => ReactNode;
}) {
  const { t } = useTranslation();
  const id = useId();
  const texts = useListTexts("comments");
  const comments = useInfiniteQuery({ ...commentsQuery(state), placeholderData: keepPreviousData });
  /** What the last command did, or why it did not. Its row may be gone from the list. */
  const [result, setResult] = useState<{ tone: "success" | "danger"; text: string }>();

  return (
    <>
      <h1 className="font-display text-2xl leading-tight font-bold tracking-display">
        {t("comments.title")}
      </h1>
      <Field className="sm:max-w-xs">
        <FieldLabel htmlFor={`${id}-state`}>{t("comments.filter.label")}</FieldLabel>
        <NativeSelect
          id={`${id}-state`}
          value={state ?? ""}
          onChange={(event) => {
            setResult(undefined);
            onState(STATES.find((one) => one === event.target.value));
          }}
        >
          <option value="">{t("comments.filter.any")}</option>
          <option value="pending">{t("comments.filter.pending")}</option>
          <option value="approved">{t("comments.filter.approved")}</option>
        </NativeSelect>
      </Field>
      {result && (
        <Alert tone={result.tone} role={result.tone === "danger" ? "alert" : "status"}>
          <AlertDescription>{result.text}</AlertDescription>
        </Alert>
      )}
      <PagedList
        label={t("comments.title")}
        query={comments}
        error={errorMessage(comments.error)}
        texts={texts}
        empty={
          state ? (
            <>
              <div>
                <p className="font-medium">{t(`comments.none.${state}.title`)}</p>
                <p className="text-sm text-text-muted">{t(`comments.none.${state}.body`)}</p>
              </div>
              <Button variant="outline" onClick={() => onState(undefined)}>
                {t("comments.filter.clear")}
              </Button>
            </>
          ) : (
            <div>
              <p className="font-medium">{t("comments.empty.title")}</p>
              <p className="text-sm text-text-muted">{t("comments.empty.body")}</p>
            </div>
          )
        }
      >
        {(comment) => (
          <CommentRow key={comment.id} comment={comment} onResult={setResult} videoLink={videoLink} />
        )}
      </PagedList>
    </>
  );
}

function CommentRow({
  comment: { id, name, text, state, createdAt, videoId, videoTitle },
  onResult,
  videoLink,
}: {
  comment: Comment;
  onResult: (result: { tone: "success" | "danger"; text: string } | undefined) => void;
  videoLink: (id: string, title: string) => ReactNode;
}) {
  const { t, i18n } = useTranslation();
  const review = useReviewComment();
  const approve = state === "pending";

  const act = async () => {
    onResult(undefined);
    try {
      await review.mutateAsync({ id, approve });
      onResult({
        tone: "success",
        text: t(approve ? "comments.done.approved" : "comments.done.unapproved", { name }),
      });
    } catch (error) {
      onResult({ tone: "danger", text: errorMessage(error) });
    }
  };

  return (
    <li>
      <Card className="gap-2 p-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="font-medium break-all">{name}</h2>
          <Badge tone={state === "pending" ? "warning" : "success"}>{t(`comments.states.${state}`)}</Badge>
        </div>
        <p className="flex flex-wrap gap-x-3 text-sm text-text-muted">
          <span>{formatDateTime(createdAt, i18n.language)}</span>
          <span className="min-w-0 break-words">
            {videoTitle === undefined ? t("comments.videoGone") : videoLink(videoId, videoTitle)}
          </span>
        </p>
        {/* Plain text, whatever it looks like: React escapes it. */}
        <p className="break-words whitespace-pre-wrap [overflow-wrap:anywhere]">{text}</p>
        <div className="flex flex-wrap justify-end gap-2">
          <Button
            variant={approve ? "primary" : "outline"}
            pending={review.isPending}
            onClick={act}
            aria-label={t(approve ? "comments.approveOne" : "comments.unapproveOne", { name })}
          >
            {!review.isPending &&
              (approve ? <CheckIcon aria-hidden="true" /> : <EyeOffIcon aria-hidden="true" />)}
            {review.isPending ? t("common.saving") : t(approve ? "comments.approve" : "comments.unapprove")}
          </Button>
          <DeleteCommentDialog
            id={id}
            name={name}
            onDeleted={() => onResult({ tone: "success", text: t("comments.done.deleted", { name }) })}
          />
        </div>
      </Card>
    </li>
  );
}
