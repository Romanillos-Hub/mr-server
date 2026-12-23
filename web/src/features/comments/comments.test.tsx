import { screen, waitFor, within } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { fakeServer, refusal, type Sent } from "@/test/fake-server";
import { renderPage } from "@/test/render-page";
import { CommentsScreen } from "./CommentsScreen";
import { PendingComments } from "./PendingComments";

const video = "vid_2HtQUwPKVvfDfZquL3oTVM";
const comment = (name: string, state: "pending" | "approved", text = "Qué bonito") => ({
  type: "comments",
  id: `cmt_${name.padEnd(22, "2")}`,
  attributes: { name, text, state, createdAt: "2026-01-01T10:00:00Z", updatedAt: "2026-01-01T10:00:00Z" },
  relationships: { video: { data: { type: "videos", id: video } } },
});
const list = (data: unknown[], next: string | null = null) => ({
  body: {
    data,
    included: [{ type: "videos", id: video, attributes: { title: "Lavadero" } }],
    links: { next },
  },
});

const open = (state?: "pending" | "approved", onState = vi.fn()) =>
  renderPage(
    <CommentsScreen state={state} onState={onState} videoLink={(_, title) => <span>{title}</span>} />,
  );
const reads = (sent: Sent[]) => sent.filter((one) => one.method === "GET");

test("each comment shows its name, text, video and state, as plain text", async () => {
  const sent = fakeServer(() => list([comment("Ada", "pending", "<img src=x>\nOtra línea")]));
  await open();

  const row = await screen.findByRole("listitem");
  expect(row).toHaveTextContent("Ada");
  expect(row).toHaveTextContent("Lavadero");
  expect(row).toHaveTextContent("Pendiente");
  expect(row).toHaveTextContent("<img src=x>");
  expect(row.querySelector("img")).toBeNull();
  expect(sent[0]?.query.get("include")).toBe("video");
  expect(sent[0]?.query.has("filter[state]")).toBe(false);
});

test("the pending filter asks the server for the pending ones", async () => {
  const sent = fakeServer(() => list([]));
  const onState = vi.fn();
  const { user } = await open("pending", onState);

  expect(await screen.findByText("No hay nada por revisar")).toBeInTheDocument();
  expect(sent[0]?.query.get("filter[state]")).toBe("pending");
  await user.click(screen.getByRole("button", { name: "Quitar el filtro" }));
  expect(onState).toHaveBeenCalledWith(undefined);
});

test.each([
  ["pending", "Publicar el comentario de Ada", "approve", "He publicado el comentario de Ada."],
  ["approved", "Retirar el comentario de Ada", "unapprove", "He retirado el comentario de Ada."],
] as const)("a %s comment: %s", async (state, button, action, done) => {
  const sent = fakeServer(({ method }) =>
    method === "POST" ? { body: { data: comment("Ada", state) } } : list([comment("Ada", state)]),
  );
  const { user } = await open();

  await user.click(await screen.findByRole("button", { name: button }));

  expect(await screen.findByRole("status")).toHaveTextContent(done);
  expect(sent.find((one) => one.method === "POST")?.path).toMatch(
    new RegExp(`/comments/cmt_Ada\\d+/${action}$`),
  );
  expect(reads(sent).length).toBe(2);
});

test("publishing a comment that was deleted says so, and reads the list again", async () => {
  let gone = false;
  fakeServer(({ method }) => {
    if (method === "POST") {
      gone = true;
      return refusal(404, "comment-not-found");
    }
    return list(gone ? [] : [comment("Ada", "pending")]);
  });
  const { user } = await open();

  await user.click(await screen.findByRole("button", { name: "Publicar el comentario de Ada" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("No encuentro ese comentario.");
  await waitFor(() => expect(screen.queryByRole("listitem")).not.toBeInTheDocument());
});

test("deleting asks first", async () => {
  let gone = false;
  const sent = fakeServer(({ method }) => {
    if (method === "DELETE") {
      gone = true;
      return { status: 204 };
    }
    return list(gone ? [] : [comment("Ada", "approved")]);
  });
  const { user } = await open();
  const ask = () => user.click(screen.getByRole("button", { name: "Borrar el comentario de Ada" }));

  await screen.findByRole("listitem");
  await ask();
  await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Cancelar" }));
  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(sent.filter((one) => one.method === "DELETE")).toHaveLength(0);

  await ask();
  await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Borrar" }));
  expect(await screen.findByRole("status")).toHaveTextContent("He borrado el comentario de Ada.");
});

test("deleting one that is already gone says so in the dialog", async () => {
  fakeServer(({ method }) =>
    method === "DELETE" ? refusal(404, "comment-not-found") : list([comment("Ada", "approved")]),
  );
  const { user } = await open();
  await user.click(await screen.findByRole("button", { name: "Borrar el comentario de Ada" }));
  const dialog = await screen.findByRole("dialog");
  await user.click(within(dialog).getByRole("button", { name: "Borrar" }));
  expect(await within(dialog).findByRole("alert")).toHaveTextContent("No encuentro ese comentario.");
});

test.each([
  [0, null, "No tienes comentarios por revisar."],
  [1, null, "Tienes 1 comentario por revisar."],
  [3, null, "Tienes 3 comentarios por revisar."],
  [2, "/api/comments?page%5Bafter%5D=abc", "Tienes más de 2 comentarios por revisar."],
])("the home counts %i pending (next: %s)", async (count, next, sentence) => {
  const sent = fakeServer(() =>
    list(
      Array.from({ length: count }, (_, n) => comment(`N${n}`, "pending")),
      next,
    ),
  );
  await renderPage(<PendingComments action={null} />);
  expect(await screen.findByText(sentence)).toBeInTheDocument();
  expect(sent[0]?.query.get("page[size]")).toBe("200");
  expect(sent[0]?.query.get("filter[state]")).toBe("pending");
});
