import { screen, waitFor } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { fakeServer, refusal } from "@/test/fake-server";
import { renderPage } from "@/test/render-page";
import { AddLinkScreen } from "./AddLinkScreen";
import { EditLinkScreen } from "./EditLinkScreen";

const id = "link_2HtQUwPKVvfDfZquL3oTVM";
const link = {
  type: "links",
  id,
  attributes: {
    kind: "document",
    name: "Breve Historia",
    icon: "book",
    href: "https://ejemplo.org/breve-historia",
    description: "Vieja",
    createdAt: "2026-01-01T00:00:00Z",
    updatedAt: "2026-01-01T00:00:00Z",
  },
};

async function fill(user: Awaited<ReturnType<typeof renderPage>>["user"], label: string, value: string) {
  const field = await screen.findByLabelText(label);
  await user.clear(field);
  if (value) await user.type(field, value);
}

// The old admin never saved a link's description.
test("adding a link sends its description", async () => {
  const sent = fakeServer(() => ({ status: 201, body: { data: link } }));
  const onAdded = vi.fn(async () => {});
  const { user } = await renderPage(<AddLinkScreen cancel={null} onAdded={onAdded} />);

  await fill(user, "Nombre", " Peña cultural ");
  await fill(user, "Dirección", "https://ejemplo.org/pena");
  await fill(user, "Tipo", "link");
  await fill(user, "Icono", "people");
  await fill(user, "Descripción", "Lo que hace la peña.");
  await user.click(screen.getByRole("button", { name: "Guardar el enlace" }));

  await waitFor(() => expect(onAdded).toHaveBeenCalled());
  expect(sent[0]?.body).toEqual({
    data: {
      type: "links",
      id: expect.stringMatching(/^link_/),
      attributes: {
        name: "Peña cultural",
        href: "https://ejemplo.org/pena",
        kind: "link",
        icon: "people",
        description: "Lo que hace la peña.",
      },
    },
  });
});

test("editing sends the description, and nothing that was not touched", async () => {
  const sent = fakeServer(() => ({ body: { data: link } }));
  const onEdited = vi.fn(async () => {});
  const { user } = await renderPage(<EditLinkScreen id={id} cancel={null} onEdited={onEdited} />);

  await fill(user, "Descripción", "Nueva");
  await user.click(screen.getByRole("button", { name: "Guardar los cambios" }));

  await waitFor(() => expect(onEdited).toHaveBeenCalled());
  expect(sent.find((one) => one.method === "PATCH")?.body).toEqual({
    data: { type: "links", id, attributes: { description: "Nueva" } },
  });
});

test("missing data is named field by field, and nothing is sent", async () => {
  const sent = fakeServer(() => ({ status: 201, body: { data: link } }));
  const { user } = await renderPage(<AddLinkScreen cancel={null} onAdded={async () => {}} />);

  await user.click(await screen.findByRole("button", { name: "Guardar el enlace" }));

  for (const sentence of [
    "Escribe un nombre.",
    "Escribe la dirección.",
    "Escribe el tipo.",
    "Escribe un icono.",
  ]) {
    expect(await screen.findByText(sentence)).toBeInTheDocument();
  }
  expect(sent).toHaveLength(0);
});

test("an address that is not the web is refused", async () => {
  const sent = fakeServer(() => ({ status: 201, body: { data: link } }));
  const { user } = await renderPage(<AddLinkScreen cancel={null} onAdded={async () => {}} />);

  await fill(user, "Dirección", "javascript:alert(1)");
  await user.click(screen.getByRole("button", { name: "Guardar el enlace" }));

  expect(await screen.findByText(/Esa dirección no vale/)).toBeInTheDocument();
  expect(sent).toHaveLength(0);
});

test("what the server refuses goes under its field, in this app's words", async () => {
  fakeServer(() => refusal(400, "web-address-invalid", "/data/attributes/href"));
  const { user } = await renderPage(<AddLinkScreen cancel={null} onAdded={async () => {}} />);

  await fill(user, "Nombre", "A");
  await fill(user, "Dirección", "https://ejemplo.org");
  await fill(user, "Tipo", "link");
  await fill(user, "Icono", "x");
  await user.click(screen.getByRole("button", { name: "Guardar el enlace" }));

  expect(await screen.findByText(/Esa dirección no vale/)).toBeInTheDocument();
  expect(screen.getByLabelText("Dirección")).toHaveAttribute("aria-invalid", "true");
  expect(screen.queryByText("developer text")).not.toBeInTheDocument();
});

test("a link deleted meanwhile says it is gone", async () => {
  fakeServer(({ method }) =>
    method === "PATCH" ? refusal(404, "link-not-found") : { body: { data: link } },
  );
  const { user } = await renderPage(<EditLinkScreen id={id} cancel={null} onEdited={async () => {}} />);

  await fill(user, "Descripción", "Nueva");
  await user.click(screen.getByRole("button", { name: "Guardar los cambios" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("No encuentro ese enlace.");
});
