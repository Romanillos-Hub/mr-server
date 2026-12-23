/**
 * What the administration's browser tests set up through the API, so each one
 * starts at the screen it is about: videos, and comments (which only the app
 * of the village sends, without an account).
 */
import { expect, type Page } from "@playwright/test";
import { newId } from "../src/lib/prefixed-id";
import { ADMIN } from "./fixtures";

const JSON_API = "application/vnd.api+json";

export async function adminHeaders(page: Page) {
  const grant = await page.request.post("/oauth/token", {
    form: { grant_type: "password", username: ADMIN.email, password: ADMIN.password },
  });
  return { authorization: `Bearer ${(await grant.json()).access_token}`, "content-type": JSON_API };
}

export async function addVideo(
  page: Page,
  title: string,
  attributes: Record<string, unknown> = {},
  headers?: Awaited<ReturnType<typeof adminHeaders>>,
) {
  const id = newId("vid");
  const answer = await page.request.post("/api/videos", {
    headers: headers ?? (await adminHeaders(page)),
    data: {
      data: {
        type: "videos",
        id,
        attributes: {
          title,
          description: "Donde se lavaba la ropa.",
          imageUrl: "https://ejemplo.org/lavadero.jpg",
          videoUrl: "https://ejemplo.org/lavadero.mp4",
          position: { latitude: 41.17, longitude: -2.55 },
          downloadUrl: "https://ejemplo.org/lavadero.zip",
          postUrl: "https://blog.romanillos.net/lavadero/",
          ...attributes,
        },
      },
    },
  });
  expect(answer.status(), await answer.text()).toBe(201);
  return id;
}

/**
 * Many videos in this order, for a list longer than a page. Only on the
 * first-run server: on the shared one they would push the other tests' rows
 * off the first page.
 */
export async function addVideos(page: Page, titles: string[]) {
  const headers = await adminHeaders(page);
  for (const title of titles) await addVideo(page, title, {}, headers);
}

/** Send a comment as anybody does: no token. It arrives pending. */
export async function sendComment(page: Page, video: string, name: string, text = "Qué bonito.") {
  const id = newId("cmt");
  const answer = await page.request.post("/api/comments", {
    headers: { "content-type": JSON_API },
    data: {
      data: {
        type: "comments",
        id,
        attributes: { name, text },
        relationships: { video: { data: { type: "videos", id: video } } },
      },
    },
  });
  expect(answer.status(), await answer.text()).toBe(201);
  return id;
}

export async function approveComment(page: Page, comment: string, action = "approve") {
  const answer = await page.request.post(`/api/comments/${comment}/${action}`, {
    headers: await adminHeaders(page),
  });
  expect(answer.ok(), await answer.text()).toBe(true);
}

/**
 * Make the signed-in session one without the admin role. There is no way to
 * create such an account over the API. The screen reads the roles from the
 * token without verifying it, so they are rewritten there: what this proves is
 * what the screen shows. The server decides on its own, and has its own tests.
 */
export async function becomeMember(page: Page) {
  await page.evaluate(() => {
    const tokens = JSON.parse(window.localStorage.getItem("hub.session") as string);
    const [head, payload, signature] = tokens.accessToken.split(".");
    const claims = JSON.parse(atob(payload.replace(/-/g, "+").replace(/_/g, "/")));
    const changed = btoa(JSON.stringify({ ...claims, roles: ["member"] })).replace(/=+$/, "");
    tokens.accessToken = [head, changed, signature].join(".");
    window.localStorage.setItem("hub.session", JSON.stringify(tokens));
  });
}

/** What somebody without an account is answered when asking for a comment. */
export async function publicStatus(page: Page, comment: string): Promise<number> {
  return (await page.request.get(`/api/comments/${comment}`)).status();
}
