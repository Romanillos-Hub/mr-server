import { readFile } from "node:fs/promises";
import type { Page } from "@playwright/test";
import { readQrPath } from "../src/test/read-qr";
import { addVideo, adminHeaders, publicStatus, sendComment } from "./admin-api";
import { expect, openUserMenu, signIn, test, unique } from "./fixtures";
import { readQrImage } from "./read-qr-image";

const PANEL = "https://api.romanillos.net/siempre-abierto/video/qr/";
const code = () => unique("codigo").replace(" ", "-");

async function fill(page: Page, values: Record<string, string>) {
  for (const [label, value] of Object.entries(values)) {
    await page.getByLabel(label, { exact: true }).fill(value);
  }
}

const heading = (page: Page, name: string) => page.getByRole("heading", { level: 1, name, exact: true });

test("the sidebar lists videos, links and comments first, and the home says what waits", async ({ page }) => {
  const video = await addVideo(page, unique("Portada"));
  await sendComment(page, video, unique("Ada"));
  await signIn(page);

  const places = page.getByRole("navigation", { name: "Navegación" }).getByRole("link");
  await expect(places.nth(1)).toHaveText("Vídeos");
  await expect(places.nth(2)).toHaveText("Enlaces");
  await expect(places.nth(3)).toHaveText("Comentarios");
  await expect(page.getByText(/Tienes .* por revisar\./)).toBeVisible();
  await page.getByRole("link", { name: "Revisar los comentarios" }).click();
  await expect(page).toHaveURL(/\/app\/comments\?state=pending$/);
});

test("a video is added with all its data, edited, and deleted with its comments", async ({ page }) => {
  const title = unique("Palomar");
  const qrCode = code();
  await signIn(page, "/app/videos");
  await page.getByRole("main").getByRole("link", { name: "Añadir un vídeo" }).click();
  await fill(page, {
    Título: title,
    Descripción: "Un palomar de adobe.",
    Imagen: "https://ejemplo.org/palomar.jpg",
    Vídeo: "https://ejemplo.org/palomar.mp4",
    "Enlace de descarga": "https://ejemplo.org/palomar.zip",
    "Entrada del blog": "https://blog.romanillos.net/palomar/",
    Latitud: "41,17",
    Longitud: "-2,55",
    "Código QR": qrCode,
  });
  await page.getByRole("button", { name: "Guardar el vídeo" }).click();

  await expect(heading(page, title)).toBeVisible();
  await expect(page.getByText(`He añadido «${title}».`)).toBeVisible();
  const id = page.url().split("/").pop() as string;
  // Its code leads to its post.
  const followed = await page.request.get(`/siempre-abierto/video/qr/${qrCode}`, { maxRedirects: 0 });
  expect(followed.headers().location).toBe("https://blog.romanillos.net/palomar/");

  await page.getByRole("link", { name: "Editar", exact: true }).click();
  await fill(page, { Descripción: "Un palomar de adobe, restaurado." });
  await page.getByRole("button", { name: "Guardar los cambios" }).click();
  await expect(page.getByText(`He guardado los cambios en «${title}».`)).toBeVisible();
  await page.reload();
  await expect(page.getByText("Un palomar de adobe, restaurado.")).toBeVisible();
  await expect(page.getByRole("img", { name: `Código QR de «${title}»` })).toBeVisible();

  const comment = await sendComment(page, id, unique("Ada"));
  await page.getByRole("button", { name: "Borrar", exact: true }).click();
  const dialog = page.getByRole("dialog");
  await expect(dialog).toContainText(`¿Borrar «${title}»?`);
  await expect(dialog).toContainText("Se borran también sus enlaces y sus comentarios");
  await dialog.getByRole("button", { name: "Cancelar" }).click();
  await expect(heading(page, title)).toBeVisible();

  await page.getByRole("button", { name: "Borrar", exact: true }).click();
  await dialog.getByRole("button", { name: "Borrar", exact: true }).click();
  await expect(page).toHaveURL(/\/app\/videos$/);
  await expect(page.getByText(`He borrado «${title}».`)).toBeVisible();
  await expect(page.getByRole("link", { name: new RegExp(title) })).toHaveCount(0);
  expect((await page.request.get(`/api/videos/${id}`)).status()).toBe(404);
  const headers = await adminHeaders(page);
  expect((await page.request.get(`/api/comments/${comment}`, { headers })).status()).toBe(404);

  await page.goto(`/app/videos/${id}`);
  await expect(heading(page, "No encuentro ese vídeo")).toBeVisible();
});

test("the server's refusals land under their field, and a video that is gone says so", async ({ page }) => {
  const taken = code();
  await addVideo(page, unique("Fuente vieja"), { qrCode: taken });
  const id = await addVideo(page, unique("Lavadero"));
  await signIn(page, `/app/videos/${id}/edit`);

  await fill(page, { "Código QR": taken });
  await page.getByRole("button", { name: "Guardar los cambios" }).click();
  await expect(page.getByText("Ese código ya lo usa otro vídeo.")).toBeVisible();
  await expect(page.getByLabel("Código QR")).toHaveAttribute("aria-invalid", "true");

  await page.request.delete(`/api/videos/${id}`, { headers: await adminHeaders(page) });
  await fill(page, { "Código QR": "", Título: "Otro nombre" });
  await page.getByRole("button", { name: "Guardar los cambios" }).click();
  await expect(page.getByRole("alert")).toContainText("No encuentro ese vídeo.");
});

test("the QR shown and both downloads hold the panel's public address", async ({ page }) => {
  const qrCode = code();
  const title = unique("Lavadero");
  const id = await addVideo(page, title, { qrCode });
  await signIn(page, `/app/videos/${id}`);
  const address = PANEL + qrCode;

  const drawn = page.getByRole("img", { name: `Código QR de «${title}»` });
  await expect(drawn).toBeVisible();
  expect(readQrImage(await drawn.screenshot())).toBe(address);
  await expect(page.getByRole("link", { name: address })).toHaveAttribute("href", address);

  const download = async (button: string) => {
    const [file] = await Promise.all([
      page.waitForEvent("download"),
      page.getByRole("button", { name: button }).click(),
    ]);
    return { name: file.suggestedFilename(), bytes: await readFile(await file.path()) };
  };
  const png = await download("Descargar PNG");
  expect(png.name).toBe(`qr-${qrCode}.png`);
  expect(readQrImage(png.bytes)).toBe(address);

  const svg = await download("Descargar SVG");
  expect(svg.name).toBe(`qr-${qrCode}.svg`);
  const text = svg.bytes.toString("utf8");
  const viewBox = text.match(/viewBox="([^"]+)"/)?.[1] ?? "";
  expect(readQrPath(viewBox, text.match(/ d="([^"]+)"/)?.[1] ?? "")).toBe(address);
});

test("a video without a code has no QR, and changing a code asks first", async ({ page }) => {
  const without = await addVideo(page, unique("Palomar"));
  await signIn(page, `/app/videos/${without}`);
  await expect(page.getByText(/Este vídeo no tiene código/)).toBeVisible();
  await expect(page.getByRole("img")).toHaveCount(0);
  await expect(page.getByRole("button", { name: /Descargar/ })).toHaveCount(0);

  const old = code();
  const next = code();
  const id = await addVideo(page, unique("Lavadero"), { qrCode: old });
  await page.goto(`/app/videos/${id}/edit`);
  await fill(page, { "Código QR": next });
  await page.getByRole("button", { name: "Guardar los cambios" }).click();
  const dialog = page.getByRole("dialog");
  await expect(dialog).toContainText(`Los paneles ya impresos con el código «${old}»`);
  await dialog.getByRole("button", { name: "Cambiar el código" }).click();
  await expect(page.getByRole("link", { name: PANEL + next })).toBeVisible();
  const followed = await page.request.get(`/siempre-abierto/video/qr/${old}`, { maxRedirects: 0 });
  expect(followed.headers().location).toBe("https://blog.romanillos.net");
});

// The old admin never saved a link's description, nor edited one whose address had a dash.
test("a video's links: added with a description, edited with dashes in the address, deleted", async ({
  page,
}) => {
  const id = await addVideo(page, unique("Monumento al pastor"));
  await signIn(page, `/app/videos/${id}`);
  await expect(page.getByText("Este vídeo no tiene enlaces propios.")).toBeVisible();

  const add = async (name: string, href: string, description: string) => {
    await page.getByRole("button", { name: "Añadir un enlace" }).click();
    await fill(page, {
      Nombre: name,
      Dirección: href,
      Tipo: "document",
      Icono: "book",
      Descripción: description,
    });
    await page.getByRole("button", { name: "Guardar el enlace" }).click();
    await expect(page.getByRole("heading", { level: 3, name })).toBeVisible();
  };
  await add("Romance", "https://ejemplo.org/la-loba-parda", "El romance de la loba.");
  await add("Canciones", "https://ejemplo.org/canciones", "");
  await page.reload();
  await expect(page.getByText("El romance de la loba.")).toBeVisible();

  await page.getByRole("button", { name: "Editar «Romance»" }).click();
  await fill(page, { Nombre: "La loba parda" });
  await page.getByRole("button", { name: "Guardar los cambios" }).click();
  await expect(page.getByText("He guardado los cambios en «La loba parda».")).toBeVisible();
  await page.reload();
  await expect(page.getByRole("heading", { level: 3 })).toHaveText(["La loba parda", "Canciones"]);
  await expect(page.getByText("El romance de la loba.")).toBeVisible();

  await page.getByRole("button", { name: "Añadir un enlace" }).click();
  await fill(page, {
    Nombre: "Otra",
    Dirección: "https://ejemplo.org/canciones",
    Tipo: "link",
    Icono: "x",
  });
  await page.getByRole("button", { name: "Guardar el enlace" }).click();
  await expect(page.getByText("Ese enlace ya está en el vídeo.")).toBeVisible();
  await page.getByRole("button", { name: "Cancelar" }).click();

  await page.getByRole("button", { name: "Borrar «La loba parda»" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Borrar", exact: true }).click();
  await expect(page.getByText("He borrado «La loba parda».")).toBeVisible();
  await page.reload();
  await expect(page.getByRole("heading", { level: 3 })).toHaveText(["Canciones"]);
});

test("general links are added, edited and deleted, description and all", async ({ page }) => {
  const name = unique("Peña cultural");
  await signIn(page, "/app/links");
  await page.getByRole("main").getByRole("link", { name: "Añadir un enlace" }).click();
  await page.getByRole("button", { name: "Guardar el enlace" }).click();
  await expect(page.getByText("Escribe un nombre.")).toBeVisible();
  await fill(page, {
    Nombre: name,
    Dirección: "https://ejemplo.org/la-pena",
    Tipo: "link",
    Icono: "https://ejemplo.org/icono.png",
    Descripción: "Lo que hace la peña.",
  });
  await page.getByRole("button", { name: "Guardar el enlace" }).click();

  await expect(heading(page, name)).toBeVisible();
  await page.reload();
  await expect(page.getByText("Lo que hace la peña.")).toBeVisible();
  // An image's address is a link: the policy allows no images from elsewhere.
  await expect(page.getByRole("link", { name: "https://ejemplo.org/icono.png" })).toBeVisible();
  await expect(page.locator("main img")).toHaveCount(0);

  await page.getByRole("link", { name: "Editar", exact: true }).click();
  await fill(page, { Descripción: "Teatro y fiestas." });
  await page.getByRole("button", { name: "Guardar los cambios" }).click();
  await expect(page.getByText(`He guardado los cambios en «${name}».`)).toBeVisible();
  await page.reload();
  await expect(page.getByText("Teatro y fiestas.")).toBeVisible();
  const url = page.url();

  await page.getByRole("button", { name: "Borrar", exact: true }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Borrar", exact: true }).click();
  await expect(page).toHaveURL(/\/app\/links$/);
  await expect(page.getByText(`He borrado «${name}».`)).toBeVisible();
  await page.goto(url);
  await expect(heading(page, "No encuentro ese enlace")).toBeVisible();
});

test("a comment is published, hidden again and deleted", async ({ page }) => {
  const title = unique("Lavadero");
  const video = await addVideo(page, title);
  const name = unique("Ada");
  const comment = await sendComment(page, video, name, '<img src="x" onerror="alert(1)">\nY otra línea.');
  await signIn(page, "/app/comments?state=pending");

  const row = page.getByRole("listitem").filter({ hasText: name });
  await expect(row).toContainText(title);
  await expect(row).toContainText("Pendiente");
  await expect(row).toContainText('<img src="x" onerror="alert(1)">');
  await expect(page.locator("main img")).toHaveCount(0);
  expect(await publicStatus(page, comment)).toBe(404);

  await row.getByRole("button", { name: `Publicar el comentario de ${name}` }).click();
  await expect(page.getByText(`He publicado el comentario de ${name}.`)).toBeVisible();
  await expect(row).toHaveCount(0);
  expect(await publicStatus(page, comment)).toBe(200);

  await page.getByLabel("Mostrar").selectOption("Publicados");
  await expect(page).toHaveURL(/state=approved$/);
  await row.getByRole("button", { name: `Retirar el comentario de ${name}` }).click();
  await expect(page.getByText(`He retirado el comentario de ${name}.`)).toBeVisible();
  await expect(row).toHaveCount(0);
  expect(await publicStatus(page, comment)).toBe(404);

  await page.getByLabel("Mostrar").selectOption("Cualquier estado");
  await expect(page).toHaveURL(/\/app\/comments$/);
  await row.getByRole("button", { name: `Borrar el comentario de ${name}` }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Cancelar" }).click();
  await expect(row).toHaveCount(1);
  await row.getByRole("button", { name: `Borrar el comentario de ${name}` }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Borrar", exact: true }).click();
  await expect(page.getByText(`He borrado el comentario de ${name}.`)).toBeVisible();
  await expect(row).toHaveCount(0);
});

test("publishing a comment deleted meanwhile says it is gone", async ({ page }) => {
  const video = await addVideo(page, unique("Lavadero"));
  const name = unique("Ada");
  const comment = await sendComment(page, video, name);
  await signIn(page, "/app/comments?state=pending");
  const row = page.getByRole("listitem").filter({ hasText: name });
  await expect(row).toHaveCount(1);

  await page.request.delete(`/api/comments/${comment}`, { headers: await adminHeaders(page) });
  await row.getByRole("button", { name: `Publicar el comentario de ${name}` }).click();
  await expect(page.getByRole("alert")).toContainText("No encuentro ese comentario.");
  await expect(row).toHaveCount(0);
});

test("pending comments beyond the first page are reached", async ({ page }) => {
  const video = await addVideo(page, unique("Lavadero"));
  const names = [unique("Ada"), unique("Eva")];
  for (const name of names) await sendComment(page, video, name);
  // The server's first page, made one row long.
  await page.route(/\/api\/comments\?(?!.*page%5Bafter)/, (route) =>
    route.continue({ url: `${route.request().url()}&page%5Bsize%5D=1` }),
  );
  await signIn(page, "/app/comments?state=pending");
  const rows = page.getByRole("region", { name: "Comentarios" }).getByRole("listitem");
  await expect(rows).toHaveCount(1);
  await page.getByRole("button", { name: "Cargar más" }).click();
  for (const name of names) await expect(rows.filter({ hasText: name })).toHaveCount(1);
});

test("an account without the admin role sees 'not allowed', not the administration", async ({ page }) => {
  await signIn(page);
  // There is no way to create such an account over the API. The screen reads
  // the roles from the token without verifying it, so rewrite them there: what
  // is tested is what the screen shows. The server decides on its own, and has
  // its own tests.
  await page.evaluate(() => {
    const tokens = JSON.parse(window.localStorage.getItem("hub.session") as string);
    const [head, payload, signature] = tokens.accessToken.split(".");
    const claims = JSON.parse(atob(payload.replace(/-/g, "+").replace(/_/g, "/")));
    const changed = btoa(JSON.stringify({ ...claims, roles: ["member"] })).replace(/=+$/, "");
    tokens.accessToken = [head, changed, signature].join(".");
    window.localStorage.setItem("hub.session", JSON.stringify(tokens));
  });
  for (const path of ["/app", "/app/videos", "/app/comments?state=pending"]) {
    await page.goto(path);
    await expect(heading(page, "No tienes acceso a esta página")).toBeVisible();
    await expect(page.getByRole("navigation", { name: "Navegación" })).toHaveCount(0);
  }
  await page.getByRole("button", { name: "Salir" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "No tienes acceso a esta página" })).toHaveCount(
    0,
  );
});

test("after signing out, going back asks to sign in again", async ({ page }) => {
  await signIn(page);
  await page
    .getByRole("navigation", { name: "Navegación" })
    .getByRole("link", { name: "Comentarios" })
    .click();
  await expect(heading(page, "Comentarios")).toBeVisible();
  await openUserMenu(page);
  await page.getByRole("menuitem", { name: "Salir" }).click();
  await expect(page.getByRole("button", { name: "Tu cuenta" })).toHaveCount(0);
  await page.goBack();
  await expect(page.getByRole("button", { name: "Entrar" })).toBeVisible();
  await expect(page.getByRole("region", { name: "Comentarios" })).toHaveCount(0);
});
