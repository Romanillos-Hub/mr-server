import { zodResolver } from "@hookform/resolvers/zod";
import { type ReactNode, useId } from "react";
import { useForm } from "react-hook-form";
import { useTranslation } from "react-i18next";
import { z } from "zod";
import { isApiError } from "@/api";
import { errorMessage, problemMessage } from "@/i18n";
import { isWebAddress, WEB_ADDRESS } from "@/lib/web-address";
import { Alert, AlertDescription } from "@/ui/alert";
import { Button } from "@/ui/button";
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from "@/ui/field";
import { Input } from "@/ui/input";
import { Textarea } from "@/ui/textarea";
import { DESCRIPTION, ICON, KIND, type LinkValues, NAME } from "./queries";

// Messages are slugs: the same sentences the server's refusal would show.
// An empty field is sent as "", never left out; these catch it before that.
const schema = z.object({
  kind: z.string().trim().min(1, "link-kind-required").max(KIND.max, "link-kind-too-long"),
  name: z.string().trim().min(1, "link-name-required").max(NAME.max, "link-name-too-long"),
  icon: z.string().trim().min(1, "link-icon-required").max(ICON.max, "link-icon-too-long"),
  href: z
    .string()
    .trim()
    .min(1, "web-address-required")
    .max(WEB_ADDRESS.max, "web-address-too-long")
    .refine(isWebAddress, "web-address-invalid"),
  description: z.string().max(DESCRIPTION.max, "link-description-too-long"),
});
const LIMITS = { kind: KIND, name: NAME, icon: ICON, href: WEB_ADDRESS, description: DESCRIPTION };
const isField = (name: string | undefined): name is keyof LinkValues => name !== undefined && name in LIMITS;

export const EMPTY_LINK: LinkValues = { kind: "", name: "", icon: "", href: "", description: "" };

/**
 * A link, general or of a video (a route hands this form to the video's
 * page). `onSubmit` throws the API's error, with `attribute` naming a field
 * of this form, and the form puts each problem under its field.
 */
export function LinkForm({
  initial = EMPTY_LINK,
  submitLabel,
  onSubmit,
  cancel,
}: {
  initial?: LinkValues;
  submitLabel: string;
  /**
   * Resolves when what follows is on screen: the form stays busy until then.
   * `changed` is only what the person touched.
   */
  onSubmit: (link: LinkValues, changed: Partial<LinkValues>) => Promise<void>;
  cancel: ReactNode;
}) {
  const { t } = useTranslation();
  const id = useId();
  const form = useForm<LinkValues>({ resolver: zodResolver(schema), defaultValues: initial });
  const { errors, isSubmitting, dirtyFields } = form.formState;

  const submit = form.handleSubmit(async (values) => {
    const changed = Object.entries(values).filter(([field]) => dirtyFields[field as keyof LinkValues]);
    try {
      await onSubmit(values, Object.fromEntries(changed));
    } catch (error) {
      const problems = isApiError(error) ? error.problems : [];
      for (const problem of problems) {
        if (isField(problem.attribute)) {
          const message = problemMessage(problem, LIMITS[problem.attribute]);
          form.setError(problem.attribute, { type: "server", message });
        }
      }
      if (!problems.some((problem) => isField(problem.attribute)))
        form.setError("root", { message: errorMessage(error) });
    }
  });

  const message = (field: keyof LinkValues) => {
    const error = errors[field];
    if (!error?.message || error.type === "server") return error?.message;
    return problemMessage({ slug: error.message, params: LIMITS[field] });
  };
  const control = (field: keyof LinkValues, help = false) => ({
    id: `${id}-${field}`,
    autoComplete: "off",
    "aria-invalid": !!errors[field],
    "aria-describedby":
      [help && `${id}-${field}-help`, errors[field] && `${id}-${field}-error`].filter(Boolean).join(" ") ||
      undefined,
  });
  const error = (field: keyof LinkValues) => (
    <FieldError id={`${id}-${field}-error`}>{message(field)}</FieldError>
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
          <Field invalid={!!errors.name}>
            <FieldLabel htmlFor={`${id}-name`}>{t("links.form.name")}</FieldLabel>
            <Input {...control("name")} {...form.register("name")} />
            {error("name")}
          </Field>
          <Field invalid={!!errors.href}>
            <FieldLabel htmlFor={`${id}-href`}>{t("links.form.href")}</FieldLabel>
            <Input inputMode="url" {...control("href", true)} {...form.register("href")} />
            <FieldDescription id={`${id}-href-help`}>{t("links.form.hrefHelp")}</FieldDescription>
            {error("href")}
          </Field>
          <Field invalid={!!errors.kind}>
            <FieldLabel htmlFor={`${id}-kind`}>{t("links.form.kind")}</FieldLabel>
            <Input {...control("kind", true)} {...form.register("kind")} />
            <FieldDescription id={`${id}-kind-help`}>{t("links.form.kindHelp")}</FieldDescription>
            {error("kind")}
          </Field>
          <Field invalid={!!errors.icon}>
            <FieldLabel htmlFor={`${id}-icon`}>{t("links.form.icon")}</FieldLabel>
            <Input {...control("icon", true)} {...form.register("icon")} />
            <FieldDescription id={`${id}-icon-help`}>{t("links.form.iconHelp")}</FieldDescription>
            {error("icon")}
          </Field>
          <Field invalid={!!errors.description}>
            <FieldLabel htmlFor={`${id}-description`}>{t("links.form.description")}</FieldLabel>
            <Textarea {...control("description", true)} {...form.register("description")} />
            <FieldDescription id={`${id}-description-help`}>
              {t("links.form.descriptionHelp", DESCRIPTION)}
            </FieldDescription>
            {error("description")}
          </Field>
        </FieldGroup>
      </fieldset>
      <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
        {cancel}
        <Button type="submit" pending={isSubmitting}>
          {isSubmitting ? t("common.saving") : submitLabel}
        </Button>
      </div>
    </form>
  );
}
