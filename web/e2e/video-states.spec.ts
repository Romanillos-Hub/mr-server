/** The states a page of the app can be in, and what its forms refuse, shown on videos. */
import { addVideo } from "./admin-api";
import { expect, signIn, test, unique } from "./fixtures";

const NOT_FOUND = "No encuentro ese vídeo";
const save = "Guardar el vídeo";

async function fillAll(page: import("@playwright/test").Page, title: string) {
  for (const [label, value] of Object.entries({
    Título: title,
    Descripción: "Un palomar de adobe.",
    Imagen: "https://ejemplo.org/palomar.jpg",
    Vídeo: "https://ejemplo.org/palomar.mp4",
    "Enlace de descarga": "https://ejemplo.org/palomar.zip",
    "Entrada del blog": "https://blog.romanillos.net/palomar/",
    Latitud: "41,17",
    Longitud: "-2,55",
  })) {
    await page.getByLabel(label, { exact: true }).fill(value);
  }
}

test("a video that does not exist is not found inside the shell, saying what was not found", async ({
  page,
}) => {
  await signIn(page);
  for (const id of ["vid_2HtQUwPKVvfDfZquL3oTVM", "link_2HtQUwPKVvfDfZquL3oTVM", "not-a-video-id"]) {
    await page.goto(`/app/videos/${id}`);
    await expect(page.getByRole("heading", { level: 1, name: NOT_FOUND }), id).toBeVisible();
    await expect(page.getByRole("navigation", { name: "Navegación" })).toBeVisible();
  }
  await page.goto("/app/videos/vid_2HtQUwPKVvfDfZquL3oTVM/edit");
  await expect(page.getByRole("heading", { level: 1, name: NOT_FOUND })).toBeVisible();
  await page.getByRole("link", { name: "Ver los vídeos" }).click();
  await expect(page).toHaveURL(/\/app\/videos$/);
});

test("the form checks the contract's limits before asking the server", async ({ page }) => {
  await signIn(page, "/app/videos/new");
  let asked = false;
  page.on("request", (request) => {
    if (request.method() === "POST" && request.url().endsWith("/api/videos")) asked = true;
  });
  await page.getByRole("button", { name: save }).click();
  await expect(page.getByText("Escribe un título.")).toBeVisible();
  await expect(page.getByLabel("Título")).toHaveAttribute("aria-invalid", "true");

  await page.getByLabel("Título").fill("x".repeat(121));
  await page.getByRole("button", { name: save }).click();
  await expect(page.getByText("El título puede tener hasta 120 caracteres.")).toBeVisible();
  expect(asked).toBe(false);
});

test("the server's own refusal is shown translated, under its field", async ({ page }) => {
  await signIn(page, "/app/videos/new");
  // Send what the form would never send, to get the real 400 from the API.
  await page.route("**/api/videos", async (route) => {
    if (route.request().method() !== "POST") return route.fallback();
    const body = route.request().postDataJSON();
    body.data.attributes.title = "   ";
    await route.continue({ postData: JSON.stringify(body) });
  });
  await fillAll(page, unique("Válido"));
  await page.getByRole("button", { name: save }).click();

  await expect(page.getByRole("alert")).toHaveText("Escribe un título.");
  await expect(page.getByLabel("Título")).toHaveAttribute("aria-invalid", "true");
});

test("what was just done is said once: a reload does not repeat it", async ({ page }) => {
  await signIn(page, "/app/videos/new");
  const title = unique("Palomar");
  await fillAll(page, title);
  await page.getByRole("button", { name: save }).click();
  const notice = page.getByRole("status").filter({ hasText: "He añadido" });
  await expect(notice).toHaveText(`He añadido «${title}».`);
  // The client chose the id: `vid_` and a shortuuid.
  expect(page.url().split("/").pop()).toMatch(/^vid_[2-9A-HJ-NP-Za-km-z]{22}$/);
  await page.reload();
  await expect(page.getByRole("heading", { level: 1, name: title })).toBeVisible();
  await expect(notice).toHaveCount(0);
});

test.describe("offline", () => {
  test.use({ expectedErrors: [/ERR_CONNECTION_REFUSED/] });

  test("when the list cannot be loaded it says so and offers to retry", async ({ page }) => {
    await signIn(page);
    let down = true;
    await page.route("**/api/videos", (route) =>
      down ? route.abort("connectionrefused") : route.fallback(),
    );
    await page.goto("/app/videos");

    const alert = page.getByRole("alert");
    await expect(alert).toContainText("No he podido cargar los vídeos.", { timeout: 15_000 });
    await expect(alert).toContainText("No he podido conectar.");
    down = false;
    await alert.getByRole("button", { name: "Reintentar" }).click();
    await expect(page.getByRole("heading", { level: 1, name: "Vídeos" })).toBeVisible();
    await expect(alert).toBeHidden();
  });
});

test("while the list loads, a skeleton stands in and a screen reader hears why", async ({ page }) => {
  await signIn(page);
  let release: () => void = () => {};
  const held = new Promise<void>((resolve) => {
    release = resolve;
  });
  await page.route("**/api/videos", async (route) => {
    await held;
    await route.fallback();
  });
  await page.goto("/app/videos");
  await expect(page.getByRole("status")).toHaveText("Cargo los vídeos…");
  await expect(page.locator('[data-slot="skeleton"]').first()).toBeVisible();
  release();
  await expect(page.getByRole("status")).toHaveCount(0);
});

test("long titles and texts do not break the page", async ({ page }) => {
  const title = unique("Palabra".repeat(15));
  const id = await addVideo(page, title, { description: "sinespacios".repeat(200) });
  await signIn(page, `/app/videos/${id}`);
  await expect(page.getByRole("heading", { level: 1, name: title })).toBeVisible();
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(overflow).toBeLessThanOrEqual(0);
});
