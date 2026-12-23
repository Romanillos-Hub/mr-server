/** Deleting what is published: a video with all that hangs from it, and a comment. */
import type { Page } from "@playwright/test";
import { addVideo, adminHeaders, approveComment, publicStatus, sendComment } from "./admin-api";
import { expect, signIn, test, unique } from "./fixtures";

const BLOG = "https://blog.romanillos.net";
const LINK = {
  name: "Romance",
  href: "https://ejemplo.org/la-loba-parda",
  kind: "document",
  icon: "book",
  description: "El romance de la loba.",
};

/** A video with a code, a link and two comments, one of them published. */
async function lavadero(page: Page) {
  const title = unique("Lavadero");
  const qrCode = unique("codigo").replace(" ", "-");
  const id = await addVideo(page, title, { qrCode, videoLinks: [LINK] });
  const pending = await sendComment(page, id, unique("Ada"));
  const published = await sendComment(page, id, unique("Eva"));
  await approveComment(page, published);
  return { id, title, qrCode, pending, published };
}

const del = (page: Page) => page.getByRole("button", { name: "Borrar", exact: true });
const confirm = (page: Page) => page.getByRole("dialog").getByRole("button", { name: "Borrar", exact: true });
const leadsTo = async (page: Page, qrCode: string) =>
  (await page.request.get(`/siempre-abierto/video/qr/${qrCode}`, { maxRedirects: 0 })).headers().location;

// scenario: borrar-un-video / Borro un vídeo tras confirmarlo
test("a deleted video takes its links and comments, and its QR leads to the blog", async ({ page }) => {
  const video = await lavadero(page);
  await signIn(page, `/app/videos/${video.id}`);
  await del(page).click();
  await expect(page.getByRole("dialog")).toContainText("Se borran también sus enlaces y sus comentarios");
  await confirm(page).click();
  await expect(page.getByText(`He borrado «${video.title}».`)).toBeVisible();
  await expect(page.getByRole("link", { name: new RegExp(video.title) })).toHaveCount(0);

  expect((await page.request.get(`/api/videos/${video.id}`)).status()).toBe(404);
  const headers = await adminHeaders(page);
  for (const comment of [video.pending, video.published]) {
    expect((await page.request.get(`/api/comments/${comment}`, { headers })).status()).toBe(404);
  }
  expect(await (await page.request.get("/api/links")).text()).not.toContain(LINK.href);
  expect(await leadsTo(page, video.qrCode)).toBe(BLOG);
});

// scenario: borrar-un-video / Si no confirmo, no se borra
test("cancelling leaves the video, its links and its comments", async ({ page }) => {
  const video = await lavadero(page);
  await signIn(page, `/app/videos/${video.id}`);
  await del(page).click();
  await page.getByRole("dialog").getByRole("button", { name: "Cancelar" }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);

  await page.reload();
  await expect(page.getByRole("heading", { level: 1, name: video.title })).toBeVisible();
  await expect(page.getByRole("heading", { level: 3, name: LINK.name })).toBeVisible();
  expect(await publicStatus(page, video.published)).toBe(200);
  const headers = await adminHeaders(page);
  expect((await page.request.get(`/api/comments/${video.pending}`, { headers })).status()).toBe(200);
});

// scenario: borrar-un-video / Borrar dos veces avisa de que ya no existe
test("deleting a video already deleted says it is gone", async ({ page }) => {
  const video = await lavadero(page);
  await signIn(page, `/app/videos/${video.id}`);
  await del(page).click();
  await page.request.delete(`/api/videos/${video.id}`, { headers: await adminHeaders(page) });
  await confirm(page).click();
  await expect(page.getByRole("dialog").getByRole("alert")).toContainText("No encuentro ese vídeo.");
});

const rowOf = (page: Page, name: string) => page.getByRole("listitem").filter({ hasText: name });
const deleteOf = (page: Page, name: string) =>
  page.getByRole("button", { name: `Borrar el comentario de ${name}` });

async function comment(page: Page, { published = false } = {}) {
  const name = unique("Ada");
  const id = await sendComment(page, await addVideo(page, unique("Lavadero")), name);
  if (published) await approveComment(page, id);
  return { id, name };
}

// scenario: borrar-un-comentario / Borro un comentario en cualquier estado
test("a comment is deleted whether pending or published", async ({ page }) => {
  const pending = await comment(page);
  const published = await comment(page, { published: true });
  await signIn(page, "/app/comments");
  for (const { id, name } of [pending, published]) {
    await deleteOf(page, name).click();
    await confirm(page).click();
    await expect(page.getByText(`He borrado el comentario de ${name}.`)).toBeVisible();
    await expect(rowOf(page, name).getByRole("button")).toHaveCount(0);
    const headers = await adminHeaders(page);
    expect((await page.request.get(`/api/comments/${id}`, { headers })).status()).toBe(404);
  }
  await page.reload();
  await expect(page.getByRole("heading", { level: 1, name: "Comentarios" })).toBeVisible();
  for (const { name } of [pending, published]) await expect(rowOf(page, name)).toHaveCount(0);
});

// scenario: borrar-un-comentario / Si no confirmo, no se borra
test("cancelling leaves the comment as it was", async ({ page }) => {
  const { id, name } = await comment(page, { published: true });
  await signIn(page, "/app/comments");
  await deleteOf(page, name).click();
  await page.getByRole("dialog").getByRole("button", { name: "Cancelar" }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await page.reload();
  await expect(rowOf(page, name)).toContainText("Publicado");
  expect(await publicStatus(page, id)).toBe(200);
});

// scenario: borrar-un-comentario / Borrar dos veces avisa de que ya no existe
test("deleting a comment already deleted says it is gone", async ({ page }) => {
  const { id, name } = await comment(page);
  await signIn(page, "/app/comments");
  await deleteOf(page, name).click();
  await page.request.delete(`/api/comments/${id}`, { headers: await adminHeaders(page) });
  await confirm(page).click();
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByRole("alert")).toContainText("No encuentro ese comentario.");
  await dialog.getByRole("button", { name: "Cancelar" }).click();
  await expect(rowOf(page, name)).toHaveCount(0);
});
