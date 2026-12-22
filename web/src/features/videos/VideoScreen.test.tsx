import { screen, waitFor, within } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { fakeServer, refusal } from "@/test/fake-server";
import { readQr } from "@/test/read-qr";
import { renderPage } from "@/test/render-page";
// A test may compose the two features, as the route does.
import { LinkDetails } from "../links/LinkDetails";
import { LinkForm } from "../links/LinkForm";
import { VIDEO_ID, videoDocument } from "./test-video";
import { VideoScreen } from "./VideoScreen";

const romance = {
  kind: "document",
  name: "Romance",
  icon: "book",
  href: "https://ejemplo.org/la-loba-parda",
  description: "El romance.",
};
const songs = {
  kind: "link",
  name: "Canciones",
  icon: "https://ejemplo.org/icono.png",
  href: "https://ejemplo.org/la-loba",
  description: null,
};

/** The video, as a server that keeps what is written to it. */
function server(videoLinks: unknown[] = [romance, songs], refuse?: ReturnType<typeof refusal>) {
  let links = videoLinks;
  return fakeServer(({ method, body }) => {
    if (method === "PATCH") {
      if (refuse) return refuse;
      links = (body as { data: { attributes: { videoLinks: unknown[] } } }).data.attributes.videoLinks;
    }
    return { body: videoDocument({ videoLinks: links }) };
  });
}

const open = () =>
  renderPage(
    <VideoScreen
      id={VIDEO_ID}
      onDeleted={vi.fn(async () => {})}
      linkForm={(props) => <LinkForm {...props} />}
      linkDetails={(link) => <LinkDetails link={link} />}
    />,
  );

function written(sent: ReturnType<typeof server>) {
  const body = sent.find((one) => one.method === "PATCH")?.body;
  return (body as { data: { attributes: unknown } } | undefined)?.data.attributes;
}

test("the QR holds the public address of the panel, whatever host this is", async () => {
  server();
  await open();
  const address = "https://api.romanillos.net/siempre-abierto/video/qr/codigo-lavadero";

  expect(readQr(await screen.findByRole("img", { name: "Código QR de «Lavadero»" }))).toBe(address);
  expect(screen.getByRole("link", { name: address })).toHaveAttribute("href", address);
  expect(screen.getByRole("button", { name: "Descargar SVG" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Descargar PNG" })).toBeInTheDocument();
});

test("a video without a code has no QR, and says why", async () => {
  fakeServer(() => ({ body: videoDocument({ qrCode: null }) }));
  await open();

  expect(await screen.findByText(/Este vídeo no tiene código/)).toBeInTheDocument();
  expect(screen.queryByRole("img")).not.toBeInTheDocument();
  expect(screen.queryByRole("button", { name: /Descargar/ })).not.toBeInTheDocument();
});

test("addresses of images are links, never images", async () => {
  server();
  await open();
  await screen.findByRole("heading", { level: 1, name: "Lavadero" });
  expect(document.querySelector("img")).toBeNull();
  expect(screen.getByRole("link", { name: "https://ejemplo.org/icono.png" })).toBeInTheDocument();
});

// The old admin could not edit a link whose address had a dash.
test("a link with dashes in its address is edited, and only that one", async () => {
  const sent = server();
  const { user } = await open();

  await user.click(await screen.findByRole("button", { name: "Editar «Romance»" }));
  await user.clear(screen.getByLabelText("Nombre"));
  await user.type(screen.getByLabelText("Nombre"), "La loba parda");
  await user.click(screen.getByRole("button", { name: "Guardar los cambios" }));

  expect(await screen.findByText("He guardado los cambios en «La loba parda».")).toBeInTheDocument();
  expect(written(sent)).toEqual({
    videoLinks: [
      { ...romance, name: "La loba parda" },
      { ...songs, description: "" },
    ],
  });
});

// The old admin never saved a link's description.
test("a link is added with its description, after the ones there were", async () => {
  const sent = server([romance]);
  const { user } = await open();

  await user.click(await screen.findByRole("button", { name: "Añadir un enlace" }));
  await user.type(screen.getByLabelText("Nombre"), "Coplas");
  await user.type(screen.getByLabelText("Dirección"), "https://ejemplo.org/coplas");
  await user.type(screen.getByLabelText("Tipo"), "video");
  await user.type(screen.getByLabelText("Icono"), "play");
  await user.type(screen.getByLabelText("Descripción"), "Las coplas de mayo.");
  await user.click(screen.getByRole("button", { name: "Guardar el enlace" }));

  expect(await screen.findByRole("heading", { level: 3, name: "Coplas" })).toBeInTheDocument();
  expect(screen.getByText("Las coplas de mayo.")).toBeInTheDocument();
  expect(written(sent)).toMatchObject({
    videoLinks: [romance, { name: "Coplas", description: "Las coplas de mayo." }],
  });
});

test("a changed description of a link is sent", async () => {
  const sent = server();
  const { user } = await open();
  await user.click(await screen.findByRole("button", { name: "Editar «Canciones»" }));
  await user.type(screen.getByLabelText("Descripción"), "Las de siempre.");
  await user.click(screen.getByRole("button", { name: "Guardar los cambios" }));

  expect(await screen.findByText("Las de siempre.")).toBeInTheDocument();
  expect(written(sent)).toMatchObject({
    videoLinks: [romance, { ...songs, description: "Las de siempre." }],
  });
});

test("an address the video already links to is refused", async () => {
  const sent = server();
  const { user } = await open();
  await user.click(await screen.findByRole("button", { name: "Editar «Canciones»" }));
  await user.clear(screen.getByLabelText("Dirección"));
  await user.type(screen.getByLabelText("Dirección"), romance.href);
  await user.click(screen.getByRole("button", { name: "Guardar los cambios" }));

  expect(await screen.findByText("Ese enlace ya está en el vídeo.")).toBeInTheDocument();
  expect(sent.filter((one) => one.method === "PATCH")).toHaveLength(0);
});

test("the server's refusal of one link goes under its field", async () => {
  server([romance, songs], refusal(400, "web-address-invalid", "/data/attributes/videoLinks/1/href"));
  const { user } = await open();
  await user.click(await screen.findByRole("button", { name: "Editar «Canciones»" }));
  await user.type(screen.getByLabelText("Nombre"), "!");
  await user.click(screen.getByRole("button", { name: "Guardar los cambios" }));

  expect(await screen.findByText(/Esa dirección no vale/)).toBeInTheDocument();
  expect(screen.getByLabelText("Dirección")).toHaveAttribute("aria-invalid", "true");
});

test("deleting a link asks first, and leaves the others", async () => {
  const sent = server();
  const { user } = await open();

  await user.click(await screen.findByRole("button", { name: "Borrar «Romance»" }));
  await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Cancelar" }));
  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(sent.filter((one) => one.method === "PATCH")).toHaveLength(0);

  await user.click(screen.getByRole("button", { name: "Borrar «Romance»" }));
  await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Borrar" }));

  expect(await screen.findByText("He borrado «Romance».")).toBeInTheDocument();
  expect(written(sent)).toEqual({ videoLinks: [{ ...songs, description: "" }] });
});

test("deleting the video says that its links and comments go too", async () => {
  const sent = server();
  const { user } = await open();
  await user.click(await screen.findByRole("button", { name: "Borrar" }));
  const dialog = await screen.findByRole("dialog");
  expect(dialog).toHaveTextContent("¿Borrar «Lavadero»?");
  expect(dialog).toHaveTextContent("Se borran también sus enlaces y sus comentarios");
  expect(dialog).toHaveTextContent("Su QR llevará a la portada del blog.");
  expect(sent.filter((one) => one.method === "DELETE")).toHaveLength(0);
});
