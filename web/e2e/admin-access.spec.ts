/**
 * Who reaches the administration: signing in and out, and what somebody who
 * does not administer finds where a video is deleted, a comment reviewed or a
 * QR shown.
 */
import type { Page } from "@playwright/test";
import { addVideo, approveComment, becomeMember, publicStatus, sendComment } from "./admin-api";
import { ADMIN, expect, login, openUserMenu, signIn, test, unique } from "./fixtures";

const NOT_ALLOWED = "No tienes acceso a esta página";

const nav = (page: Page) => page.getByRole("navigation", { name: "Navegación" });
const signInButton = (page: Page) => page.getByRole("button", { name: "Entrar" });
const notAllowed = (page: Page) => page.getByRole("heading", { level: 1, name: NOT_ALLOWED });

async function signOut(page: Page) {
  await openUserMenu(page);
  await page.getByRole("menuitem", { name: "Salir" }).click();
  await expect(page.getByRole("button", { name: "Tu cuenta" })).toHaveCount(0);
}

/** A page of the administration asks who is there, and shows nothing of itself. */
async function asksToSignIn(page: Page, path: string) {
  await page.goto(path);
  await expect(page).toHaveURL(/\/login\?next=/);
  await expect(signInButton(page)).toBeVisible();
  await expect(nav(page)).toHaveCount(0);
}

async function refuses(page: Page, path: string) {
  await page.goto(path);
  await expect(notAllowed(page)).toBeVisible();
  await expect(nav(page)).toHaveCount(0);
}

// scenario: entrar-en-la-administracion / Entro con mis datos
test("signing in shows the administration of videos, links and comments", async ({ page }) => {
  await page.goto("/login");
  await login(page);
  for (const name of ["Vídeos", "Enlaces", "Comentarios"]) {
    await expect(nav(page).getByRole("link", { name })).toBeVisible();
  }
});

// scenario: entrar-en-la-administracion / Con datos equivocados no entro
test("a wrong password and an unknown email are answered the same", async ({ page }) => {
  for (const [email, password] of [
    [ADMIN.email, "not the password at all"],
    ["nadie@mr-server.test", ADMIN.password],
  ]) {
    await page.goto("/login");
    await login(page, email, password);
    await expect(page.getByRole("alert")).toHaveText("El correo o la contraseña no coinciden.");
    await expect(page).toHaveURL(/\/login$/);
  }
});

// scenario: entrar-en-la-administracion / Sin entrar no veo la administración
test("without signing in, every page of the administration asks to", async ({ page }) => {
  for (const path of ["/app", "/app/videos", "/app/links", "/app/comments"]) await asksToSignIn(page, path);
});

// scenario: entrar-en-la-administracion / Con una cuenta que no administra no veo la administración
test("an account without the admin role sees 'not allowed', not the administration", async ({ page }) => {
  await signIn(page);
  await becomeMember(page);
  for (const path of ["/app", "/app/videos", "/app/links", "/app/comments"]) await refuses(page, path);
  await page.getByRole("button", { name: "Salir" }).click();
  await expect(notAllowed(page)).toHaveCount(0);
});

// scenario: entrar-en-la-administracion / Nadie puede crearse una cuenta
test("nothing offers or accepts a new account", async ({ page }) => {
  const offers = /regístr|registr|crear.*cuenta|crea tu cuenta|sign ?up/i;
  for (const path of ["/", "/login"]) {
    await page.goto(path);
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
    await expect(page.getByRole("link", { name: offers })).toHaveCount(0);
    await expect(page.getByRole("button", { name: offers })).toHaveCount(0);
  }
  for (const path of ["/register", "/signup"]) {
    await page.goto(path);
    await expect(page.getByRole("heading", { level: 1, name: "No encuentro esta página" })).toBeVisible();
  }
  for (const path of ["/api/users", "/oauth/register"]) {
    const answer = await page.request.post(path, {
      data: { email: "nueva@mr-server.test", password: ADMIN.password },
    });
    expect([404, 405], path).toContain(answer.status());
  }
});

// scenario: salir-de-la-administracion / Al salir se vuelve a pedir la entrada
test("after signing out, the administration asks to sign in again", async ({ page }) => {
  await signIn(page);
  await signOut(page);
  await asksToSignIn(page, "/app/videos");
});

// scenario: salir-de-la-administracion / Después de salir no veo comentarios pendientes
test("after signing out, a pending comment is not to be seen", async ({ page }) => {
  const name = unique("Ada");
  await sendComment(page, await addVideo(page, unique("Lavadero")), name);
  await signIn(page, "/app/comments?state=pending");
  await expect(page.getByRole("listitem").filter({ hasText: name })).toHaveCount(1);
  await signOut(page);
  await expect(page.getByText(name)).toHaveCount(0);
  await asksToSignIn(page, "/app/comments?state=pending");
  await expect(page.getByText(name)).toHaveCount(0);
});

// scenario: salir-de-la-administracion / Volver atrás no me devuelve la sesión
test("after signing out, going back asks to sign in again", async ({ page }) => {
  await signIn(page);
  await nav(page).getByRole("link", { name: "Comentarios" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Comentarios" })).toBeVisible();
  await signOut(page);
  await page.goBack();
  await expect(signInButton(page)).toBeVisible();
  await expect(page.getByRole("region", { name: "Comentarios" })).toHaveCount(0);
});

// scenario: borrar-un-video / Sin administrar no se puede borrar
// scenario: ver-el-qr-de-un-video / Sin administrar no se llega a la página del vídeo en la administración
test("without administering, a video's page is not reached: no QR, nothing to delete", async ({ page }) => {
  const id = await addVideo(page, unique("Lavadero"), { qrCode: unique("codigo").replace(" ", "-") });
  const path = `/app/videos/${id}`;
  const nothingToDo = async () => {
    await expect(page.getByRole("button", { name: /Borrar|Descargar/ })).toHaveCount(0);
    await expect(page.getByRole("img", { name: /Código QR/ })).toHaveCount(0);
    expect((await page.request.get(`/api/videos/${id}`)).status()).toBe(200);
  };

  await asksToSignIn(page, path);
  await nothingToDo();

  await login(page);
  await expect(page.getByRole("button", { name: "Borrar", exact: true })).toBeVisible();
  await becomeMember(page);
  await refuses(page, path);
  await nothingToDo();
});

// scenario: borrar-un-comentario / Sin administrar no se borra
// scenario: publicar-o-retirar-un-comentario / Sin administrar no se publica ni se retira
// scenario: ver-los-comentarios-pendientes / Sin administrar no hay lista de pendientes
test("without administering, no comment can be reviewed or deleted, nor the pending ones seen", async ({
  page,
}) => {
  const video = await addVideo(page, unique("Lavadero"));
  const [waiting, shown] = [unique("Ada"), unique("Eva")];
  const pending = await sendComment(page, video, waiting);
  const approved = await sendComment(page, video, shown);
  await approveComment(page, approved);
  const nothingToDo = async () => {
    await expect(page.getByText(waiting)).toHaveCount(0);
    await expect(page.getByRole("button", { name: /Publicar|Retirar|Borrar/ })).toHaveCount(0);
    expect(await publicStatus(page, pending)).toBe(404);
    expect(await publicStatus(page, approved)).toBe(200);
  };

  await asksToSignIn(page, "/app/comments?state=pending");
  await nothingToDo();

  await login(page);
  await expect(page.getByText(waiting)).toBeVisible();
  await becomeMember(page);
  await refuses(page, "/app/comments?state=pending");
  await nothingToDo();
});
