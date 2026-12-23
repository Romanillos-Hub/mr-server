import { readFile } from "node:fs/promises";
import type { Page } from "@playwright/test";
import { readQrPath } from "../src/test/read-qr";
import { addVideo, adminHeaders, approveComment, publicStatus, sendComment } from "./admin-api";
import { expect, signIn, test, unique } from "./fixtures";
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
  // Until it has finished closing, there are two "Borrar" buttons.
  await expect(dialog).toHaveCount(0);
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

// scenario: ver-el-qr-de-un-video / El QR de la página lleva a la dirección pública del vídeo
// scenario: ver-el-qr-de-un-video / La dirección se puede leer y abrir para probarla
// scenario: ver-el-qr-de-un-video / Descargo el QR para imprimirlo
test("the QR shown and both downloads hold the panel's public address", async ({ page }) => {
  const qrCode = code();
  const title = unique("Lavadero");
  const id = await addVideo(page, title, { qrCode });
  await signIn(page, `/app/videos/${id}`);
  const address = PANEL + qrCode;

  const drawn = page.getByRole("img", { name: `Código QR de «${title}»` });
  await expect(drawn).toBeVisible();
  expect(readQrImage(await drawn.screenshot())).toBe(address);
  await page.emulateMedia({ colorScheme: "dark" });
  expect(readQrImage(await drawn.screenshot())).toBe(address);
  await page.emulateMedia({ colorScheme: null });
  const written = page.getByRole("link", { name: address });
  await expect(written).toHaveAttribute("href", address);
  // Opening it asks for that address. It is the real server's: answered here, not visited.
  await page.context().route(address, (route) => route.fulfill({ body: "blog", contentType: "text/plain" }));
  const [opened] = await Promise.all([page.waitForEvent("popup"), written.click()]);
  await expect(opened).toHaveURL(address);
  await opened.close();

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

// scenario: ver-el-qr-de-un-video / Un vídeo sin código no muestra QR y explica por qué
// scenario: ver-el-qr-de-un-video / Cambiar el código avisa de que los paneles impresos dejarán de valer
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

// scenario: publicar-o-retirar-un-comentario / Publico un comentario pendiente
// scenario: publicar-o-retirar-un-comentario / Retiro un comentario publicado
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
  // Anybody sees it among the video's.
  const listed = await page.request.get(`/api/comments?filter%5Bvideo%5D=${video}`);
  expect(await listed.text()).toContain(comment);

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

// scenario: publicar-o-retirar-un-comentario / No puedo publicar un comentario borrado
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

// scenario: ver-los-comentarios-pendientes / Llego a todos los pendientes aunque sean muchos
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
  // Other tests' comments are pending too, and older ones come first: keep loading until both are there.
  const more = page.getByRole("button", { name: "Cargar más" });
  for (const name of names) {
    await expect(async () => {
      if (await more.isVisible()) await more.click();
      await expect(rows.filter({ hasText: name })).toHaveCount(1, { timeout: 500 });
    }).toPass({ timeout: 30_000 });
  }
});

// scenario: ver-los-comentarios-pendientes / Veo todos los comentarios con su estado
// scenario: ver-los-comentarios-pendientes / Filtro los pendientes
test("all comments show who, what, which video and the state; the filter leaves the pending, oldest first", async ({
  page,
}) => {
  const [one, other] = [unique("Lavadero"), unique("Fuente")];
  const first = unique("Ada");
  const second = unique("Eva");
  const published = unique("Gil");
  const oneId = await addVideo(page, one);
  const otherId = await addVideo(page, other);
  await sendComment(page, oneId, first, "El primero.");
  await approveComment(page, await sendComment(page, otherId, published, "El publicado."));
  await sendComment(page, otherId, second, "El segundo.");
  await signIn(page, "/app/comments");

  const row = (name: string) => page.getByRole("listitem").filter({ hasText: name });
  for (const [name, text, video, state] of [
    [first, "El primero.", one, "Pendiente"],
    [published, "El publicado.", other, "Publicado"],
    [second, "El segundo.", other, "Pendiente"],
  ] as const) {
    for (const part of [name, text, video, state]) await expect(row(name)).toContainText(part);
  }

  await page.getByLabel("Mostrar").selectOption("Pendientes de revisar");
  await expect(row(published)).toHaveCount(0);
  await expect(row(second)).toHaveCount(1);
  const rows = page.getByRole("region", { name: "Comentarios" }).getByRole("listitem");
  await expect(rows.filter({ hasText: "Publicado" })).toHaveCount(0);
  const names = await rows.getByRole("heading").allTextContents();
  expect(names.indexOf(first)).toBeLessThan(names.indexOf(second));
});

// scenario: publicar-o-retirar-un-comentario / Repetir la acción no cambia nada
test("publishing or hiding what was already done elsewhere is no error", async ({ page }) => {
  const video = await addVideo(page, unique("Lavadero"));
  const name = unique("Ada");
  const comment = await sendComment(page, video, name);
  await signIn(page, "/app/comments");
  const row = page.getByRole("listitem").filter({ hasText: name });
  await expect(row).toContainText("Pendiente");

  await approveComment(page, comment);
  await row.getByRole("button", { name: `Publicar el comentario de ${name}` }).click();
  await expect(page.getByText(`He publicado el comentario de ${name}.`)).toBeVisible();
  await expect(row).toContainText("Publicado");

  await approveComment(page, comment, "unapprove");
  await row.getByRole("button", { name: `Retirar el comentario de ${name}` }).click();
  await expect(page.getByText(`He retirado el comentario de ${name}.`)).toBeVisible();
  await expect(row).toContainText("Pendiente");
  await expect(page.getByRole("alert")).toHaveCount(0);
});
