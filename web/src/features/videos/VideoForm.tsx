import { zodResolver } from "@hookform/resolvers/zod";
import { type ReactNode, useId, useState } from "react";
import { useForm, useWatch } from "react-hook-form";
import { useTranslation } from "react-i18next";
import { z } from "zod";
import { isApiError, type Problem } from "@/api";
import { errorMessage, problemMessage } from "@/i18n";
import { isWebAddress, WEB_ADDRESS } from "@/lib/web-address";
import { Alert, AlertDescription } from "@/ui/alert";
import { Button } from "@/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/ui/dialog";
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from "@/ui/field";
import { Input } from "@/ui/input";
import { Textarea } from "@/ui/textarea";
import { DESCRIPTION, LATITUDE, LONGITUDE, QR_CODE, TITLE, type VideoInput } from "./queries";

/** A number as it is typed here, with a decimal comma or point. */
function degrees(text: string): number {
  return text === "" ? Number.NaN : Number(text.replace(",", "."));
}

const coordinate = ({ min, max }: { min: number; max: number }, required: string, invalid: string) =>
  z
    .string()
    .trim()
    .min(1, required)
    .refine((text) => degrees(text) >= min && degrees(text) <= max, invalid);

const address = z
  .string()
  .trim()
  .min(1, "web-address-required")
  .max(WEB_ADDRESS.max, "web-address-too-long")
  .refine(isWebAddress, "web-address-invalid");

// Messages are error slugs (the same sentences the server's refusal would
// show), or catalogue keys of this form's own.
const schema = z.object({
  title: z.string().trim().min(1, "video-title-required").max(TITLE.max, "video-title-too-long"),
  description: z
    .string()
    .trim()
    .min(1, "video-description-required")
    .max(DESCRIPTION.max, "video-description-too-long"),
  imageUrl: address,
  videoUrl: address,
  latitude: coordinate(LATITUDE, "videos.form.latitudeRequired", "video-latitude-invalid"),
  longitude: coordinate(LONGITUDE, "videos.form.longitudeRequired", "video-longitude-invalid"),
  downloadUrl: address,
  postUrl: address,
  qrCode: z
    .string()
    .trim()
    .refine((code) => code === "" || QR_CODE.pattern.test(code), "video-qr-code-invalid"),
});
type Values = z.infer<typeof schema>;
type Name = keyof Values;

const LIMITS: Record<Name, Record<string, unknown>> = {
  title: TITLE,
  description: DESCRIPTION,
  imageUrl: WEB_ADDRESS,
  videoUrl: WEB_ADDRESS,
  latitude: LATITUDE,
  longitude: LONGITUDE,
  downloadUrl: WEB_ADDRESS,
  postUrl: WEB_ADDRESS,
  qrCode: { max: QR_CODE.max },
};

/** The field of this form an API problem is about, if any. */
function fieldOf({ attribute, slug }: Problem): Name | undefined {
  if (!attribute) return undefined;
  const name =
    attribute === "position"
      ? slug === "video-longitude-invalid"
        ? "longitude"
        : "latitude"
      : attribute.replace("position.", "");
  return name in LIMITS ? (name as Name) : undefined;
}

/**
 * Adding and editing. A new code on a video that already had one stops every
 * panel printed with it, so it is asked about before anything is sent.
 */
export function VideoForm({
  initial,
  submitLabel,
  onSubmit,
  cancel,
}: {
  initial?: VideoInput;
  submitLabel: string;
  /**
   * Resolves when the page after saving is on screen: the form stays busy
   * until then. `changed` is only what the person touched.
   */
  onSubmit: (video: VideoInput, changed: Partial<VideoInput>) => Promise<void>;
  cancel: ReactNode;
}) {
  const { t } = useTranslation();
  const id = useId();
  const form = useForm<Values>({
    resolver: zodResolver(schema),
    defaultValues: {
      title: initial?.title ?? "",
      description: initial?.description ?? "",
      imageUrl: initial?.imageUrl ?? "",
      videoUrl: initial?.videoUrl ?? "",
      latitude: initial ? String(initial.position.latitude) : "",
      longitude: initial ? String(initial.position.longitude) : "",
      downloadUrl: initial?.downloadUrl ?? "",
      postUrl: initial?.postUrl ?? "",
      qrCode: initial?.qrCode ?? "",
    },
  });
  const { errors, isSubmitting, dirtyFields } = form.formState;
  const [answer, setAnswer] = useState<((confirmed: boolean) => void) | null>(null);
  const printed = initial?.qrCode ?? "";
  const code = useWatch({ control: form.control, name: "qrCode" });
  const replacesCode = printed !== "" && code.trim() !== printed;

  const confirmed = () => new Promise<boolean>((resolve) => setAnswer(() => resolve));
  const reply = (yes: boolean) => {
    answer?.(yes);
    setAnswer(null);
  };

  const submit = form.handleSubmit(async ({ latitude, longitude, ...rest }) => {
    if (printed !== "" && rest.qrCode !== printed && !(await confirmed())) return;
    const video: VideoInput = {
      ...rest,
      position: { latitude: degrees(latitude), longitude: degrees(longitude) },
    };
    const touched = (field: string) =>
      field === "position"
        ? dirtyFields.latitude || dirtyFields.longitude
        : dirtyFields[field as keyof typeof dirtyFields];
    try {
      await onSubmit(video, Object.fromEntries(Object.entries(video).filter(([field]) => touched(field))));
    } catch (error) {
      const problems = isApiError(error) ? error.problems : [];
      for (const problem of problems) {
        const field = fieldOf(problem);
        if (field) form.setError(field, { type: "server", message: problemMessage(problem, LIMITS[field]) });
      }
      if (!problems.some(fieldOf)) form.setError("root", { message: errorMessage(error) });
    }
  });

  const message = (field: Name) => {
    const error = errors[field];
    if (!error?.message || error.type === "server") return error?.message;
    if (error.message.startsWith("videos.")) return t(error.message as "videos.form.latitudeRequired");
    return problemMessage({ slug: error.message, params: LIMITS[field] });
  };
  const control = (field: Name, help = false) => ({
    id: `${id}-${field}`,
    autoComplete: "off",
    "aria-invalid": !!errors[field],
    "aria-describedby":
      [help && `${id}-${field}-help`, errors[field] && `${id}-${field}-error`].filter(Boolean).join(" ") ||
      undefined,
  });
  const error = (field: Name) => <FieldError id={`${id}-${field}-error`}>{message(field)}</FieldError>;
  const addressField = (field: "imageUrl" | "videoUrl" | "downloadUrl" | "postUrl") => (
    <Field invalid={!!errors[field]}>
      <FieldLabel htmlFor={`${id}-${field}`}>{t(`videos.form.${field}`)}</FieldLabel>
      <Input inputMode="url" {...control(field)} {...form.register(field)} />
      {error(field)}
    </Field>
  );

  return (
    <form onSubmit={submit} noValidate className="flex flex-col gap-6">
      {errors.root && (
        <Alert tone="danger">
          <AlertDescription>{errors.root.message}</AlertDescription>
        </Alert>
      )}
      <fieldset disabled={isSubmitting} className="contents">
        <FieldGroup>
          <Field invalid={!!errors.title}>
            <FieldLabel htmlFor={`${id}-title`}>{t("videos.form.title")}</FieldLabel>
            <Input {...control("title", true)} {...form.register("title")} />
            <FieldDescription id={`${id}-title-help`}>{t("videos.form.titleHelp", TITLE)}</FieldDescription>
            {error("title")}
          </Field>
          <Field invalid={!!errors.description}>
            <FieldLabel htmlFor={`${id}-description`}>{t("videos.form.description")}</FieldLabel>
            <Textarea {...control("description")} {...form.register("description")} />
            {error("description")}
          </Field>
          <p className="text-sm text-text-muted">{t("videos.form.addressHelp")}</p>
          {addressField("imageUrl")}
          {addressField("videoUrl")}
          {addressField("downloadUrl")}
          {addressField("postUrl")}
          <div className="grid gap-4 sm:grid-cols-2">
            <Field invalid={!!errors.latitude}>
              <FieldLabel htmlFor={`${id}-latitude`}>{t("videos.form.latitude")}</FieldLabel>
              <Input inputMode="text" {...control("latitude")} {...form.register("latitude")} />
              {error("latitude")}
            </Field>
            <Field invalid={!!errors.longitude}>
              <FieldLabel htmlFor={`${id}-longitude`}>{t("videos.form.longitude")}</FieldLabel>
              <Input inputMode="text" {...control("longitude")} {...form.register("longitude")} />
              {error("longitude")}
            </Field>
          </div>
          <Field invalid={!!errors.qrCode}>
            <FieldLabel htmlFor={`${id}-qrCode`}>{t("videos.form.qrCode")}</FieldLabel>
            <Input spellCheck={false} {...control("qrCode", true)} {...form.register("qrCode")} />
            <FieldDescription id={`${id}-qrCode-help`}>{t("videos.form.qrCodeHelp")}</FieldDescription>
            {error("qrCode")}
          </Field>
          {replacesCode && (
            <Alert tone="warning" role="status">
              <AlertDescription>{t("videos.newCode.warning", { code: printed })}</AlertDescription>
            </Alert>
          )}
        </FieldGroup>
      </fieldset>
      <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
        {cancel}
        {/* While it asks about the code nothing is being saved yet. */}
        <Button type="submit" pending={isSubmitting && answer === null} disabled={isSubmitting}>
          {isSubmitting && answer === null ? t("common.saving") : submitLabel}
        </Button>
      </div>
      <Dialog open={answer !== null} onOpenChange={(open) => !open && reply(false)}>
        <DialogContent closeLabel={t("common.close")}>
          <DialogHeader>
            <DialogTitle>{t("videos.newCode.title")}</DialogTitle>
            <DialogDescription className="break-words">
              {t("videos.newCode.warning", { code: printed })}
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button variant="ghost" onClick={() => reply(false)}>
              {t("common.cancel")}
            </Button>
            <Button variant="danger" onClick={() => reply(true)}>
              {t("videos.newCode.yes")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </form>
  );
}
