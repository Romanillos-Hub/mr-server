/**
 * A fake network for component tests: the real client, session and error
 * mapping run; only `fetch` is replaced (hub-frontend, testing.md).
 */
import { vi } from "vitest";

export interface Sent {
  method: string;
  path: string;
  query: URLSearchParams;
  body: unknown;
}

type Answer = { status?: number; body?: unknown };

export function fakeServer(answer: (request: Sent) => Answer) {
  const sent: Sent[] = [];
  vi.spyOn(globalThis, "fetch").mockImplementation(async (input, init) => {
    const request = new Request(input, init);
    const url = new URL(request.url);
    const text = await request.text();
    const one = {
      method: request.method,
      path: url.pathname,
      query: url.searchParams,
      body: text ? JSON.parse(text) : undefined,
    };
    sent.push(one);
    const { status = 200, body } = answer(one);
    return new Response(body === undefined ? null : JSON.stringify(body), {
      status,
      headers: { "content-type": "application/vnd.api+json" },
    });
  });
  return sent;
}

/** An error document with one problem. */
export function refusal(status: number, code: string, pointer?: string, meta?: Record<string, unknown>) {
  return {
    status,
    body: {
      errors: [
        {
          status: String(status),
          code,
          title: "developer text",
          ...(pointer && { source: { pointer } }),
          ...(meta && { meta }),
        },
      ],
    },
  };
}
