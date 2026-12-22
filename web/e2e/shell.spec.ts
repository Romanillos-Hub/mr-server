import { addVideo } from "./admin-api";
import { expect, openUserMenu, signIn, test, unique } from "./fixtures";

test("the breadcrumb follows the routes, names the video and links back", async ({ page }) => {
  const title = unique("Ruta");
  const id = await addVideo(page, title);
  await signIn(page, `/app/videos/${id}/edit`);

  const crumbs = page.getByRole("navigation", { name: "Ruta" });
  await expect(crumbs.getByRole("listitem")).toHaveText(["Inicio", "Vídeos", title, "Editar"]);
  await expect(crumbs.getByText("Editar")).toHaveAttribute("aria-current", "page");

  await crumbs.getByRole("link", { name: title }).click();
  await expect(page).toHaveURL(new RegExp(`/app/videos/${id}$`));
  await expect(crumbs.getByRole("listitem")).toHaveText(["Inicio", "Vídeos", title]);

  await crumbs.getByRole("link", { name: "Vídeos" }).click();
  await expect(page).toHaveURL(/\/app\/videos$/);
  await expect(page.getByRole("heading", { level: 1, name: "Vídeos" })).toBeVisible();
});

test("the sidebar lists the product's places, not actions, and marks the current one", async ({ page }) => {
  await signIn(page);
  const nav = page.getByRole("navigation", { name: "Navegación" });
  await nav.getByRole("link", { name: "Vídeos" }).click();
  await expect(page).toHaveURL(/\/app\/videos$/);
  await expect(nav.getByRole("link", { name: "Vídeos" })).toHaveAttribute("data-status", "active");
  await expect(nav.getByRole("link", { name: "Inicio" })).not.toHaveAttribute("data-status", "active");

  // Creating is an action on the list page, not a place: the sidebar has no
  // "add a video", and Videos stays marked on the pages under it.
  await expect(nav.getByRole("link", { name: "Añadir un vídeo" })).toHaveCount(0);
  await page.getByRole("link", { name: "Añadir un vídeo" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Añadir un vídeo" })).toBeVisible();
  await expect(nav.getByRole("link", { name: "Vídeos" })).toHaveAttribute("data-status", "active");
});

test("the user menu says who is signed in", async ({ page }) => {
  await signIn(page);
  await expect(page.getByRole("button", { name: "Tu cuenta" })).toContainText("A");
  await openUserMenu(page);
  const menu = page.getByRole("menu");
  await expect(menu).toContainText("admin@mr-server.test");
  await expect(menu.getByRole("menuitemradio", { name: "Español" })).toHaveAttribute("aria-checked", "true");
  await expect(menu.getByRole("menuitemradio", { name: "Como el sistema" })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await page.keyboard.press("Escape");
  await expect(menu).toBeHidden();
});

test("an unknown page inside the app is not found inside the shell", async ({ page }) => {
  await signIn(page);
  await page.goto("/app/nothing-here");
  await expect(page.getByRole("heading", { level: 1, name: "No encuentro esta página" })).toBeVisible();
  await expect(page.getByRole("navigation", { name: "Navegación" })).toBeVisible();
  await page.getByRole("main").getByRole("link", { name: "Ir al inicio" }).click();
  await expect(page).toHaveURL(/\/app$/);
});

test.describe("on a phone", () => {
  test.use({ viewport: { width: 390, height: 844 } });

  test("the navigation is a sheet that closes after choosing a place", async ({ page }) => {
    await signIn(page);
    await expect(page.getByRole("navigation", { name: "Navegación" })).toBeHidden();

    await page.getByRole("button", { name: "Abrir el menú" }).click();
    const sheet = page.getByRole("dialog", { name: "MiRomanillos" });
    await expect(sheet).toBeVisible();
    await sheet.getByRole("link", { name: "Vídeos" }).click();

    await expect(page).toHaveURL(/\/app\/videos$/);
    await expect(sheet).toBeHidden();
  });

  test("no page scrolls sideways and the controls are big enough to tap", async ({ page }) => {
    await page.goto("/login");
    const overflow = () => page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(await overflow(), "login").toBeLessThanOrEqual(0);

    const title = unique("Un vídeo con un título bastante largo para un teléfono");
    const id = await addVideo(page, title, { description: "x ".repeat(400) });
    await signIn(page, `/app/videos/${id}`);
    await expect(page.getByRole("heading", { level: 1, name: title })).toBeVisible();
    expect(await overflow(), "video").toBeLessThanOrEqual(0);
    await page.goto(`/app/videos/${id}/edit`);
    await expect(page.getByLabel("Título")).toBeVisible();
    expect(await overflow(), "edit").toBeLessThanOrEqual(0);
    await page.goto("/app/videos");
    await expect(page.getByRole("listitem").first()).toBeVisible();
    expect(await overflow(), "list").toBeLessThanOrEqual(0);

    for (const name of ["Abrir el menú", "Tu cuenta"]) {
      const box = await page.getByRole("button", { name }).boundingBox();
      const hit = await page
        .getByRole("button", { name })
        .evaluate((el) => parseFloat(getComputedStyle(el, "::after").height));
      expect(Math.max(box?.height ?? 0, hit), name).toBeGreaterThanOrEqual(44);
    }
  });
});
