// This file runs alone against a server of its own, the only one that limits
// sign-in attempts: the others sign in more often than any person would.
import { expect, login, test } from "./fixtures";

// scenario: entrar-en-la-administracion / Demasiados intentos fallidos me obligan a esperar
test("after many failed attempts the login asks to wait, even with the right password", async ({ page }) => {
  await page.goto("/login");
  const alert = page.getByRole("alert");
  await expect(async () => {
    await login(page, undefined, "not the password at all");
    await expect(alert).toContainText("Demasiados intentos seguidos. Espera", { timeout: 1000 });
  }).toPass();

  await login(page);
  await expect(alert).toContainText("Demasiados intentos seguidos. Espera");
  await expect(page).toHaveURL(/\/login$/);
});
