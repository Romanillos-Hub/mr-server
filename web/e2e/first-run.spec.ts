import { addVideos } from "./admin-api";
import { expect, NEXT_VIDEOS, signIn, test } from "./fixtures";

// This file runs alone against a server of its own, whose database starts
// empty: the only place where "there are no videos yet" is true, and where
// filling a page of the list is nobody else's problem.
test.describe.configure({ mode: "serial" });

// scenario: ver-los-comentarios-pendientes / Sin pendientes, se me dice
test("with nothing written yet, videos, links and comments say what will appear", async ({ page }) => {
  await signIn(page);
  await expect(page.getByText("No tienes comentarios por revisar.")).toBeVisible();
  await page.goto("/app/videos");
  await expect(page.getByText("Aún no hay vídeos")).toBeVisible();
  await expect(page.getByRole("main").getByRole("link", { name: "Añadir un vídeo" })).toBeVisible();
  await page.goto("/app/links");
  await expect(page.getByText("Aún no hay enlaces")).toBeVisible();
  await page.goto("/app/comments");
  await expect(page.getByText("Aún no hay comentarios")).toBeVisible();
  await page.getByLabel("Mostrar").selectOption("Pendientes de revisar");
  await expect(page.getByText("No hay nada por revisar")).toBeVisible();
});

test("an empty list says what will appear and offers the first action", async ({ page }) => {
  await signIn(page, "/app/videos");
  await expect(page.getByText("Aún no hay vídeos")).toBeVisible();
  await expect(page.getByText("Cada vídeo cuenta un sitio del pueblo. Añade el primero.")).toBeVisible();

  await page.getByRole("main").getByRole("link", { name: "Añadir un vídeo" }).click();
  for (const [label, value] of Object.entries({
    Título: "El primero",
    Descripción: "Donde se lavaba la ropa.",
    Imagen: "https://ejemplo.org/lavadero.jpg",
    Vídeo: "https://ejemplo.org/lavadero.mp4",
    "Enlace de descarga": "https://ejemplo.org/lavadero.zip",
    "Entrada del blog": "https://blog.romanillos.net/lavadero/",
    Latitud: "41,17",
    Longitud: "-2,55",
  })) {
    await page.getByLabel(label, { exact: true }).fill(value);
  }
  await page.getByRole("button", { name: "Guardar el vídeo" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "El primero" })).toBeVisible();

  await page.goto("/app/videos");
  await expect(page.getByText("Aún no hay vídeos")).toBeHidden();
  await expect(page.getByRole("link", { name: /El primero/ })).toBeVisible();
});

test.describe("a list longer than a page", () => {
  test.use({ expectedErrors: [/ERR_CONNECTION_REFUSED/] });

  test("more videos are loaded on demand, and a failure keeps the ones already here", async ({ page }) => {
    const titles = Array.from({ length: 60 }, (_, n) => `Sitio número ${n + 1}.`);
    await addVideos(page, titles);
    await signIn(page, "/app/videos");
    const rows = page.getByRole("region", { name: "Vídeos" }).getByRole("listitem");
    const more = page.getByRole("button", { name: "Cargar más" });
    await expect(rows).toHaveCount(50);
    await expect(rows.first()).toContainText("El primero");

    // The next page fails: it says so under the rows, which stay.
    await page.route(NEXT_VIDEOS, (route) => route.abort("connectionrefused"));
    await more.click();
    const busy = page.getByRole("button", { name: "Cargando…" });
    await expect(busy).toBeDisabled();
    await expect(busy).toHaveAttribute("aria-busy", "true");
    const alert = page.getByRole("alert");
    await expect(alert).toContainText("No he podido cargar más vídeos.", { timeout: 15_000 });
    await expect(rows).toHaveCount(50);
    await expect(page.getByText("No he podido cargar los vídeos.")).toHaveCount(0);

    await page.unroute(NEXT_VIDEOS);
    await page.getByRole("button", { name: "Reintentar" }).click();
    // The 60, and the one the test above added: each once, oldest first.
    await expect(rows).toHaveCount(61);
    await expect(alert).toHaveCount(0);
    await expect(more).toHaveCount(0);
    const shown = await rows.locator("span.truncate.font-medium").allTextContents();
    expect(shown).toEqual(["El primero", ...titles]);

    const remove = async (title: string) => {
      await rows.filter({ hasText: title }).getByRole("link").click();
      await page.getByRole("button", { name: "Borrar", exact: true }).click();
      await page.getByRole("dialog").getByRole("button", { name: "Borrar", exact: true }).click();
      await expect(page).toHaveURL(/\/app\/videos$/);
    };
    // After a command every page on screen is asked again: nothing is lost or repeated.
    await remove("Sitio número 1.");
    await expect(rows).toHaveCount(60);
    await expect(rows.filter({ hasText: "Sitio número 1." })).toHaveCount(0);

    // If that fails, what was on screen stays, with the failure above it.
    await page.route("**/api/videos", (route) => route.abort("connectionrefused"));
    await remove("Sitio número 2.");
    await expect(alert).toContainText("No he podido cargar los vídeos.", { timeout: 15_000 });
    await expect(rows).toHaveCount(60);
    await page.unroute("**/api/videos");
    await alert.getByRole("button", { name: "Reintentar" }).click();
    await expect(rows).toHaveCount(59);
    await expect(alert).toHaveCount(0);
  });
});
