import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { session } from "@/api";
import i18n from "@/i18n";
import { fakeServer } from "@/test/fake-server";
import { routeTree } from "./routeTree.gen";

/** An access token as the app reads it: unsigned here, the server is fake. */
function signedInWith(roles: string[]) {
  const claims = btoa(JSON.stringify({ sub: "user_x", roles }));
  window.localStorage.setItem(
    "hub.session",
    JSON.stringify({
      accessToken: `x.${claims}.x`,
      refreshToken: "r",
      expiresAt: Date.now() + 3_600_000,
      lifetime: 3_600_000,
    }),
  );
  session.syncFromStorage();
}

async function open(path: string) {
  await i18n.changeLanguage("es");
  window.scrollTo = () => {};
  const queryClient = new QueryClient();
  const router = createRouter({
    routeTree,
    context: { queryClient },
    history: createMemoryHistory({ initialEntries: [path] }),
  });
  render(
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
}

test.each(["/app", "/app/videos", "/app/videos/new", "/app/links", "/app/comments?state=pending"])(
  "without the admin role, %s is not allowed, and nothing of it is asked for",
  async (path) => {
    signedInWith(["member"]);
    const sent = fakeServer(() => ({ body: { data: [], links: { next: null } } }));
    await open(path);

    expect(
      await screen.findByRole("heading", { level: 1, name: "No tienes acceso a esta página" }),
    ).toBeInTheDocument();
    expect(screen.queryByRole("navigation")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Salir" })).toBeInTheDocument();
    expect(sent).toHaveLength(0);
  },
);
