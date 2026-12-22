import { infiniteQueryOptions, queryOptions, useMutation, useQueryClient } from "@tanstack/react-query";
import { commentsApi, data, type Flat, flattenPage, included } from "@/api";
import type { components } from "@/api/comment";

type Schemas = components["schemas"];
export type Comment = Flat<Schemas["CommentResource"]> & {
  /** From `include=video`; missing if it was deleted meanwhile. */
  videoTitle: string | undefined;
};

export const STATES = ["pending", "approved"] as const;
export type CommentState = (typeof STATES)[number];

/** The most one page holds (component/pagination.yaml). */
export const MOST = 200;

const keys = {
  all: ["comments"] as const,
  list: (state: CommentState | undefined) => ["comments", "list", state ?? "any"] as const,
  pending: ["comments", "pending"] as const,
};

/** Comments, oldest first, with their video's title; all of them or in one state. */
export const commentsQuery = (state: CommentState | undefined) =>
  infiniteQueryOptions({
    queryKey: keys.list(state),
    queryFn: async ({ pageParam, signal }) => {
      const document = await data(
        commentsApi.GET("/comments", {
          params: { query: { "filter[state]": state, include: ["video"], "page[after]": pageParam } },
          signal,
        }),
      );
      const page = flattenPage(document);
      const videos = included(document, "videos");
      return {
        ...page,
        items: page.items.map((one): Comment => ({ ...one, videoTitle: videos.get(one.videoId)?.title })),
      };
    },
    initialPageParam: undefined as string | undefined,
    getNextPageParam: (page) => page.next,
    select: ({ pages }) => pages.flatMap((page) => page.items),
  });

/**
 * How many wait for review. The API gives no total, so this counts one page,
 * the longest there is, and says whether there are more.
 */
export const pendingQuery = queryOptions({
  queryKey: keys.pending,
  queryFn: async ({ signal }) => {
    const page = flattenPage(
      await data(
        commentsApi.GET("/comments", {
          params: { query: { "filter[state]": "pending", "page[size]": MOST } },
          signal,
        }),
      ),
    );
    return { count: page.items.length, more: page.next !== undefined };
  },
  // Comments arrive from outside: ask again every time it is shown.
  staleTime: 0,
});

/** Publish a comment or take it back. Resolves once the lists show it. */
export function useReviewComment() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, approve }: { id: string; approve: boolean }) =>
      approve
        ? commentsApi.POST("/comments/{id}/approve", { params: { path: { id } } })
        : commentsApi.POST("/comments/{id}/unapprove", { params: { path: { id } } }),
    // Also after a failure: "it no longer exists" means the list is old.
    onSettled: () => queryClient.invalidateQueries({ queryKey: keys.all }),
  });
}

export function useDeleteComment(id: string) {
  const queryClient = useQueryClient();
  const mutation = useMutation({
    mutationFn: () => commentsApi.DELETE("/comments/{id}", { params: { path: { id } } }),
  });
  /** Read the lists again. Apart, so a refusal stays on screen until it is read. */
  return { ...mutation, refresh: () => queryClient.invalidateQueries({ queryKey: keys.all }) };
}
