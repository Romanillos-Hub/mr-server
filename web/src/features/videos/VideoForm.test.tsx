import { screen, waitFor, within } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { fakeServer, refusal } from "@/test/fake-server";
import { renderPage } from "@/test/render-page";
import { AddVideoScreen } from "./AddVideoScreen";
import { EditVideoScreen } from "./EditVideoScreen";
import { VIDEO_ID, videoDocument } from "./test-video";

type User = Awaited<ReturnType<typeof renderPage>>["user"];

async function fill(user: User, label: string, value: string) {
  const field = await screen.findByLabelText(label);
  await user.clear(field);
  if (value) await user.type(field, value);
}

async function fillAll(user: User, over: Record<string, string> = {}) {
  const values = {
    Título: "Palomar",
    Descripción: "Un palomar.",
    Imagen: "https://ejemplo.org/p.jpg",
    Vídeo: "https://ejemplo.org/p.mp4",
    "Enlace de descarga": "https://ejemplo.org/p.zip",
    "Entrada del blog": "https://blog.romanillos.net/palomar/",
    Latitud: "41,17",
    Longitud: "-2.55",
    ...over,
  };
  for (const [label, value] of Object.entries(values)) await fill(user, label, value);
}

const save = (user: User) => user.click(screen.getByRole("button", { name: "Guardar el vídeo" }));

test("a video without a panel is added with an empty code, and a comma as decimal mark", async () => {
  const sent = fakeServer(() => ({ status: 201, body: videoDocument() }));
  const onAdded = vi.fn(async () => {});
  const { user } = await renderPage(<AddVideoScreen cancel={null} onAdded={onAdded} />);

  await fillAll(user);
  await save(user);

  await waitFor(() => expect(onAdded).toHaveBeenCalled());
  expect(sent[0]?.body).toMatchObject({
    data: { type: "videos", attributes: { qrCode: "", position: { latitude: 41.17, longitude: -2.55 } } },
  });
});

test("every missing value is named, and nothing is sent", async () => {
  const sent = fakeServer(() => ({ status: 201, body: videoDocument() }));
  const { user } = await renderPage(<AddVideoScreen cancel={null} onAdded={async () => {}} />);

  await screen.findByLabelText("Título");
  await save(user);

  expect(await screen.findByText("Escribe un título.")).toBeInTheDocument();
  expect(screen.getByText("Escribe una descripción.")).toBeInTheDocument();
  expect(screen.getAllByText("Escribe la dirección.")).toHaveLength(4);
  expect(screen.getByText("Escribe la latitud.")).toBeInTheDocument();
  expect(screen.getByText("Escribe la longitud.")).toBeInTheDocument();
  expect(sent).toHaveLength(0);
});

test.each([
  ["Latitud", "90,1", "La latitud va de -90 a 90."],
  ["Latitud", "norte", "La latitud va de -90 a 90."],
  ["Longitud", "-180,1", "La longitud va de -180 a 180."],
  ["Entrada del blog", "javascript:alert(1)", /Esa dirección no vale/],
  ["Código QR", "con espacio", /El código puede tener hasta 100/],
])("%s = %s is refused before sending", async (label, value, sentence) => {
  const sent = fakeServer(() => ({ status: 201, body: videoDocument() }));
  const { user } = await renderPage(<AddVideoScreen cancel={null} onAdded={async () => {}} />);

  await fillAll(user, { [label]: value });
  await save(user);

  expect(await screen.findByText(sentence)).toBeInTheDocument();
  expect(sent).toHaveLength(0);
});

test("the limits of the map are on it", async () => {
  const sent = fakeServer(() => ({ status: 201, body: videoDocument() }));
  const { user } = await renderPage(<AddVideoScreen cancel={null} onAdded={async () => {}} />);
  await fillAll(user, { Latitud: "90", Longitud: "-180" });
  await save(user);
  await waitFor(() => expect(sent).toHaveLength(1));
});

test("a code another video uses is said under the code", async () => {
  fakeServer(() => refusal(409, "video-qr-code-taken", "/data/attributes/qrCode"));
  const { user } = await renderPage(<AddVideoScreen cancel={null} onAdded={async () => {}} />);
  await fillAll(user, { "Código QR": "codigo-fuente" });
  await save(user);

  expect(await screen.findByText("Ese código ya lo usa otro vídeo.")).toBeInTheDocument();
  expect(screen.getByLabelText("Código QR")).toHaveAttribute("aria-invalid", "true");
});

test("editing sends only what changed, so the links stay", async () => {
  const sent = fakeServer(() => ({ body: videoDocument() }));
  const onEdited = vi.fn(async () => {});
  const { user } = await renderPage(<EditVideoScreen id={VIDEO_ID} cancel={null} onEdited={onEdited} />);

  await fill(user, "Longitud", "-3");
  await user.click(screen.getByRole("button", { name: "Guardar los cambios" }));

  await waitFor(() => expect(onEdited).toHaveBeenCalled());
  expect(sent.find((one) => one.method === "PATCH")?.body).toEqual({
    data: { type: "videos", id: VIDEO_ID, attributes: { position: { latitude: 41.17, longitude: -3 } } },
  });
  // Nothing about the code changed: no question.
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
});

test.each([
  ["another", "codigo-nuevo"],
  ["none", ""],
])("changing the code to %s warns about the printed panels before saving", async (_, code) => {
  const sent = fakeServer(() => ({ body: videoDocument() }));
  const onEdited = vi.fn(async () => {});
  const { user } = await renderPage(<EditVideoScreen id={VIDEO_ID} cancel={null} onEdited={onEdited} />);
  const submit = () => user.click(screen.getByRole("button", { name: "Guardar los cambios" }));

  await fill(user, "Código QR", code);
  await submit();
  let dialog = await screen.findByRole("dialog");
  expect(dialog).toHaveTextContent(
    "Los paneles ya impresos con el código «codigo-lavadero» dejarán de llevar",
  );

  // Saying no sends nothing.
  await user.click(within(dialog).getByRole("button", { name: "Cancelar" }));
  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(sent.filter((one) => one.method === "PATCH")).toHaveLength(0);

  await submit();
  dialog = await screen.findByRole("dialog");
  await user.click(within(dialog).getByRole("button", { name: "Cambiar el código" }));
  await waitFor(() => expect(onEdited).toHaveBeenCalled());
  expect(sent.find((one) => one.method === "PATCH")?.body).toMatchObject({
    data: { attributes: { qrCode: code } },
  });
});

test("the contract's limits are checked here too", async () => {
  const sent = fakeServer(() => ({ status: 201, body: videoDocument() }));
  const { user } = await renderPage(<AddVideoScreen cancel={null} onAdded={async () => {}} />);
  await fillAll(user);
  const title = screen.getByLabelText("Título");
  await user.clear(title);
  await user.click(title);
  await user.paste("x".repeat(121));
  await save(user);

  expect(await screen.findByText("El título puede tener hasta 120 caracteres.")).toBeInTheDocument();
  expect(sent).toHaveLength(0);
});

test("what is sent is trimmed", async () => {
  const sent = fakeServer(() => ({ status: 201, body: videoDocument() }));
  const { user } = await renderPage(<AddVideoScreen cancel={null} onAdded={async () => {}} />);
  await fillAll(user, { Título: "  Palomar  " });
  await save(user);

  await waitFor(() => expect(sent).toHaveLength(1));
  expect(sent[0]?.body).toMatchObject({ data: { attributes: { title: "Palomar" } } });
});

test("what the server refuses lands on its field, with the server's numbers", async () => {
  fakeServer(() => refusal(400, "video-title-too-long", "/data/attributes/title", { max: 3 }));
  const { user } = await renderPage(<AddVideoScreen cancel={null} onAdded={async () => {}} />);
  await fillAll(user);
  await save(user);

  expect(await screen.findByText("El título puede tener hasta 3 caracteres.")).toBeInTheDocument();
  expect(screen.getByLabelText("Título")).toHaveAttribute("aria-invalid", "true");
});

test("a refusal about no field goes above the form", async () => {
  fakeServer(() => refusal(409, "video-already-exists"));
  const { user } = await renderPage(<AddVideoScreen cancel={null} onAdded={async () => {}} />);
  await fillAll(user);
  await save(user);

  expect(await screen.findByRole("alert")).toHaveTextContent("Ya hay un vídeo");
  expect(screen.getByLabelText("Título")).toHaveAttribute("aria-invalid", "false");
});
