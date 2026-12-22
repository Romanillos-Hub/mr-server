import type { Page } from "@playwright/test";
import { newId } from "../src/lib/prefixed-id";
import { addVideo, adminHeaders, becomeMember, sendComment } from "./admin-api";
import {
  ADMIN,
  expect,
  login,
  NEXT_NOTES,
  openUserMenu,
  planActivity,
  registerOrganization,
  shortFirstPage,
  signIn,
  test,
  writeNote,
} from "./fixtures";

// Screenshots of every page and state, to look at, not to compare:
// `just web-screens` (or `SCREENS_DIR=/some/dir pnpm e2e screens`).
// Skipped in a normal run. One file per page, scheme and device:
// <page>-<light|dark>-<desktop|phone>.png
const dir = process.env.SCREENS_DIR;

const devices = [
  ["desktop", { width: 1280, height: 800 }],
  ["phone", { width: 390, height: 844 }],
] as const;

for (const scheme of ["light", "dark"] as const) {
  for (const [device, viewport] of devices) {
    test.describe(`${scheme} ${device}`, () => {
      test.skip(!dir, "set SCREENS_DIR to take screenshots");
      // Reduced motion: dialogs and menus are captured open, not mid-animation.
      test.use({ colorScheme: scheme, viewport, reducedMotion: "reduce" });

      const shot = async (page: Page, name: string) => {
        await page.evaluate(() => document.fonts.ready);
        await page.screenshot({ path: `${dir}/${name}-${scheme}-${device}.png`, fullPage: true });
      };

      test("signed out: front page and login", async ({ page }) => {
        // The app's "/": its own front page in an app-only project, the
        // login (through /app) when the project has a public site.
        await page.goto("/");
        await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
        await shot(page, "app-root");

        await page.goto("/login");
        await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
        await shot(page, "login");

        await login(page, "nadie@example.org", "not the password");
        await expect(page.getByRole("alert")).toBeVisible();
        await shot(page, "login-error");

        await page.goto("/no-existe");
        await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
        await shot(page, "not-found");
      });

      test("signed in: home, notes and their states", async ({ page }) => {
        await signIn(page);
        await shot(page, "home");

        await openUserMenu(page);
        await shot(page, "user-menu");
        await page.keyboard.press("Escape");

        await page.goto("/app/notes/new");
        await page.getByRole("button", { name: "Guardar la nota" }).click();
        await expect(page.getByLabel("Título")).toHaveAttribute("aria-invalid", "true");
        await shot(page, "note-new-invalid");

        await writeNote(
          page,
          "Ideas para el huerto",
          "Tomates en marzo.\nRegar al atardecer.\n\nPreguntar a Rosa por las semillas de calabaza.",
        );
        await shot(page, "note-saved");

        await page.getByRole("link", { name: "Editar" }).click();
        await expect(page.getByRole("button", { name: "Guardar los cambios" })).toBeVisible();
        await shot(page, "note-edit");

        await page.goBack();
        await page.getByRole("button", { name: "Borrar" }).click();
        const dialog = page.getByRole("dialog");
        await expect(dialog).toBeVisible();
        await shot(page, "note-delete");
        await dialog.getByRole("button", { name: "Cancelar" }).click();

        await page.goto("/app/notes");
        await expect(page.getByRole("link", { name: /Ideas para el huerto/ }).first()).toBeVisible();
        await shot(page, "notes");

        for (const title of ["Llamar a Rosa", "La compra"]) await writeNote(page, title, "Sin prisa.");
        await shortFirstPage(page, 2);
        await page.goto("/app/notes");
        await expect(page.getByRole("button", { name: "Cargar más" })).toBeVisible();
        await shot(page, "notes-more");
        await page.route(NEXT_NOTES, (route) => route.fulfill({ status: 404 }));
        await page.getByRole("button", { name: "Cargar más" }).click();
        await expect(page.getByRole("alert")).toBeVisible();
        await shot(page, "notes-more-failed");

        await page.goto("/app/notes/00000000-0000-7000-8000-000000000000");
        await expect(page.getByRole("heading", { level: 1, name: "No encuentro esa nota" })).toBeVisible();
        await shot(page, "note-not-found");

        await page.goto("/app/no-existe");
        await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
        await shot(page, "app-not-found");
      });

      test("signed in: videos, links and comments", async ({ page }) => {
        const video = await addVideo(page, "Lavadero", {
          qrCode: `lavadero-${scheme}-${device}`,
          videoLinks: [
            {
              kind: "document",
              name: "La loba parda",
              icon: "https://ejemplo.org/iconos/un-icono-con-una-direccion-muy-larga.png",
              href: "https://ejemplo.org/romances/la-loba-parda-en-su-version-de-romanillos",
              description: "El romance, como se cantaba aquí.",
            },
          ],
        });
        const bare = await addVideo(page, "Palomar");
        await sendComment(page, video, "Ada", "Mi abuela lavaba aquí.\nQué recuerdos.");
        await sendComment(page, video, "Nombre-muy-largo-sin-espacios-de-cincuenta-letras", "a".repeat(120));
        await signIn(page);
        await expect(page.getByText(/por revisar\./)).toBeVisible();
        await shot(page, "admin-home");
        await page.goto("/app/videos");
        await expect(page.getByRole("listitem").first()).toBeVisible();
        await shot(page, "videos");
        await page.goto(`/app/videos/${video}`);
        await expect(page.getByRole("img", { name: /Código QR/ })).toBeVisible();
        await shot(page, "video");
        await page.getByRole("button", { name: "Borrar", exact: true }).click();
        await expect(page.getByRole("dialog")).toBeVisible();
        await shot(page, "video-delete");
        await page.keyboard.press("Escape");
        await page.getByRole("button", { name: "Editar «La loba parda»" }).click();
        await shot(page, "video-link-edit");
        await page.goto(`/app/videos/${bare}`);
        await expect(page.getByText(/no tiene código/)).toBeVisible();
        await shot(page, "video-without-qr");
        await page.goto("/app/videos/new");
        await page.getByRole("button", { name: "Guardar el vídeo" }).click();
        await expect(page.getByText("Escribe la latitud.")).toBeVisible();
        await shot(page, "video-new-invalid");
        await page.goto(`/app/videos/${video}/edit`);
        await page.getByLabel("Código QR").fill("otro-codigo");
        await page.getByRole("button", { name: "Guardar los cambios" }).click();
        await expect(page.getByRole("dialog")).toBeVisible();
        await shot(page, "video-new-code");
        await page.goto("/app/links/new");
        await page.getByLabel("Nombre").fill("Breve historia");
        await page.getByLabel("Dirección").fill("https://blog.romanillos.net/breve-historia/");
        await page.getByLabel("Tipo").fill("document");
        await page.getByLabel("Icono").fill("book");
        await shot(page, "link-new");
        await page.getByRole("button", { name: "Guardar el enlace" }).click();
        await expect(page.getByRole("heading", { level: 1, name: "Breve historia" })).toBeVisible();
        await shot(page, "link");
        await page.goto("/app/links");
        await expect(page.getByRole("listitem").first()).toBeVisible();
        await shot(page, "links");
        await page.goto("/app/comments");
        await expect(page.getByRole("listitem").first()).toBeVisible();
        await shot(page, "comments");
        await page
          .getByRole("button", { name: /Borrar el comentario de Ada/ })
          .first()
          .click();
        await expect(page.getByRole("dialog")).toBeVisible();
        await shot(page, "comment-delete");
      });

      test.describe("failures on purpose", () => {
        test.use({ expectedErrors: [/status of 500/] });

        test("signed in: the administration's other states", async ({ page }) => {
          const video = await addVideo(page, "Fuente vieja", { qrCode: `fuente-${scheme}-${device}` });
          const name = `Gil ${scheme} ${device}`;
          const comment = await sendComment(page, video, name, "Qué agua tan fría.");
          await signIn(page);
          const list = /\/api\/(videos|links|comments)(\?.*)?$/;
          const nothing = { data: [], links: { next: null } };
          for (const place of ["videos", "links", "comments"]) {
            await page.route(list, () => {}); // never answers: the page stays loading
            await page.goto(`/app/${place}`);
            await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
            await page.waitForTimeout(500);
            await shot(page, `${place}-loading`);
            await page.unrouteAll({ behavior: "ignoreErrors" });
            await page.route(list, (route) => route.fulfill({ status: 500 }));
            await page.goto(`/app/${place}`);
            await expect(page.getByRole("alert")).toBeVisible({ timeout: 15_000 });
            await shot(page, `${place}-failed`);
            await page.unrouteAll({ behavior: "ignoreErrors" });
            await page.route(list, (route) =>
              route.fulfill({ contentType: "application/vnd.api+json", body: JSON.stringify(nothing) }),
            );
            await page.goto(`/app/${place}`);
            await expect(page.getByText(/Aún no hay/)).toBeVisible();
            await shot(page, `${place}-empty`);
            if (place === "comments") {
              await page.getByLabel("Mostrar").selectOption("Pendientes de revisar");
              await expect(page.getByText("No hay nada por revisar")).toBeVisible();
              await shot(page, "comments-none-pending");
              await page.getByLabel("Mostrar").selectOption("Publicados");
              await expect(page.getByText("No hay comentarios publicados")).toBeVisible();
              await shot(page, "comments-none-published");
            }
            await page.unrouteAll({ behavior: "ignoreErrors" });
          }

          await page.goto(`/app/videos/${newId("vid")}`);
          await expect(page.getByRole("heading", { level: 1, name: "No encuentro ese vídeo" })).toBeVisible();
          await shot(page, "video-not-found");
          await page.goto(`/app/links/${newId("link")}`);
          await expect(
            page.getByRole("heading", { level: 1, name: "No encuentro ese enlace" }),
          ).toBeVisible();
          await shot(page, "link-not-found");

          await page.goto(`/app/videos/${video}/edit`);
          await expect(page.getByLabel("Título")).toHaveValue("Fuente vieja");
          await shot(page, "video-edit");
          await page.goto(`/app/videos/${video}`);
          await page.getByRole("button", { name: "Añadir un enlace" }).click();
          await page.getByRole("button", { name: "Guardar el enlace" }).click();
          await expect(page.getByText("Escribe un nombre.")).toBeVisible();
          await shot(page, "video-link-new-invalid");

          await page.goto("/app/comments?state=pending");
          const row = page.getByRole("listitem").filter({ hasText: name });
          await expect(row).toBeVisible();
          await page.request.delete(`/api/comments/${comment}`, { headers: await adminHeaders(page) });
          await row.getByRole("button", { name: /Borrar el comentario/ }).click();
          await page.getByRole("dialog").getByRole("button", { name: "Borrar", exact: true }).click();
          await expect(page.getByRole("dialog").getByRole("alert")).toBeVisible();
          await shot(page, "comment-delete-gone");

          await becomeMember(page);
          await page.goto("/app/videos");
          await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
          await shot(page, "not-allowed");
        });
      });

      test("signed in: organizations, activities and sign-ups", async ({ page }) => {
        await signIn(page);
        const id = await registerOrganization(page, "Vecinas de Romanillos");
        const path = `/app/organizations/${id}`;
        await expect(page.getByText("No hay actividades")).toBeVisible();
        await shot(page, "organization-empty");
        await page.getByRole("link", { name: "Preparar una actividad" }).click();
        await page.getByRole("button", { name: "Guardar el borrador" }).click();
        await expect(page.getByLabel("Título")).toHaveAttribute("aria-invalid", "true");
        await shot(page, "activity-new-invalid");
        await page.goto(path);
        await planActivity(page, "Taller de huerto", { startsAt: "2099-04-10T18:00", leader: ADMIN.email });
        await shot(page, "activity-draft");
        await page.goto(path);
        await planActivity(page, "Excursión a la laguna", { places: 12, leader: ADMIN.email });
        await page.getByRole("button", { name: "Publicar" }).click();
        await page.getByRole("button", { name: "Apuntarme" }).click();
        await expect(page.getByText("Tienes plaza.")).toBeVisible();
        await shot(page, "activity-signed-up");
        await page.goto("/app/sign-ups");
        const mine = page.getByRole("link", { name: /Excursión a la laguna/ }).first();
        await expect(mine).toBeVisible();
        await shot(page, "sign-ups");
        await page.goto(path);
        await expect(page.getByRole("region", { name: "Actividades" }).getByRole("listitem")).toHaveCount(2);
        await shot(page, "organization");
        await page.getByRole("link", { name: /Excursión a la laguna/ }).click();
        await page.getByRole("button", { name: "Cancelar la actividad" }).click();
        const dialog = page.getByRole("dialog");
        await dialog.getByLabel("Motivo").fill("Hay aviso de tormenta.");
        await shot(page, "activity-cancel");
        await dialog.getByRole("button", { name: "Cancelar la actividad" }).click();
        await expect(page.getByRole("alert")).toBeVisible();
        await shot(page, "activity-cancelled");
        await page.goto(`${path}/members`);
        await expect(page.getByRole("region", { name: "Miembros" }).getByRole("listitem")).toHaveCount(1);
        await shot(page, "members");
        await page.goto("/app/organizations");
        await expect(page.getByRole("link", { name: /Vecinas de Romanillos/ }).first()).toBeVisible();
        await shot(page, "organizations");
      });
    });
  }
}
