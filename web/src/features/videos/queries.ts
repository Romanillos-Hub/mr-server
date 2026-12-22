import { infiniteQueryOptions, queryOptions, useMutation, useQueryClient } from "@tanstack/react-query";
import { data, type Flat, flatten, flattenPage, videosApi } from "@/api";
import type { components } from "@/api/video";

type Schemas = components["schemas"];
export type Video = Flat<Schemas["VideoResource"]>;
export type VideoLink = Schemas["VideoLinkSent"];
/** What the video form writes. The links are written from the video's page. */
export type VideoInput = Omit<Schemas["AddVideoDocument"]["data"]["attributes"], "videoLinks" | "qrCode"> & {
  /** `""` when there is no panel. */
  qrCode: string;
};

/** The limits the API enforces (api/openapi/video.yaml). The server stays the judge. */
export const TITLE = { max: 120 } as const;
export const DESCRIPTION = { max: 10_000 } as const;
export const LATITUDE = { min: -90, max: 90 } as const;
export const LONGITUDE = { min: -180, max: 180 } as const;
export const QR_CODE = { max: 100, pattern: /^[A-Za-z0-9_-]{1,100}$/ } as const;

const keys = {
  list: ["videos", "list"] as const,
  one: (id: string) => ["videos", "one", id] as const,
};

/** Every video, in the order they were added, a page at a time. */
export const videosQuery = infiniteQueryOptions({
  queryKey: keys.list,
  queryFn: async ({ pageParam, signal }) =>
    flattenPage(
      await data(videosApi.GET("/videos", { params: { query: { "page[after]": pageParam } }, signal })),
    ),
  initialPageParam: undefined as string | undefined,
  getNextPageParam: (page) => page.next,
  select: ({ pages }) => pages.flatMap((page) => page.items),
});

async function readVideo(id: string, signal?: AbortSignal): Promise<Video> {
  return flatten(await data(videosApi.GET("/videos/{id}", { params: { path: { id } }, signal })));
}

export const videoQuery = (id: string) =>
  queryOptions({ queryKey: keys.one(id), queryFn: ({ signal }) => readVideo(id, signal) });

async function patchVideo(id: string, attributes: Partial<VideoInput> & { videoLinks?: VideoLink[] }) {
  return flatten(
    await data(
      videosApi.PATCH("/videos/{id}", {
        params: { path: { id } },
        body: { data: { type: "videos", id, attributes } },
      }),
    ),
  );
}

function useSaved() {
  const queryClient = useQueryClient();
  return (video: Video) => {
    queryClient.setQueryData(videoQuery(video.id).queryKey, video);
    return queryClient.invalidateQueries({ queryKey: keys.list });
  };
}

export function useAddVideo() {
  return useMutation({
    mutationFn: async ({ id, ...attributes }: VideoInput & { id: string }) =>
      flatten(await data(videosApi.POST("/videos", { body: { data: { type: "videos", id, attributes } } }))),
    onSuccess: useSaved(),
  });
}

export function useEditVideo(id: string) {
  return useMutation({
    mutationFn: (attributes: Partial<VideoInput>) => patchVideo(id, attributes),
    onSuccess: useSaved(),
  });
}

/**
 * A video's links are written whole. `change` gets the list as the server has
 * it now, not as this tab last saw it, so what was added elsewhere is kept.
 */
export function useChangeVideoLinks(id: string) {
  return useMutation({
    mutationFn: async (change: (links: VideoLink[]) => VideoLink[]) => {
      const { videoLinks } = await readVideo(id);
      // An empty description is sent as "", never left out.
      const links = change(videoLinks).map((link) => ({ ...link, description: link.description ?? "" }));
      return patchVideo(id, { videoLinks: links });
    },
    onSuccess: useSaved(),
  });
}

/** As the notes': the caller `forget`s the video once it has left its page. */
export function useDeleteVideo(id: string) {
  const queryClient = useQueryClient();
  const mutation = useMutation({
    mutationFn: () => videosApi.DELETE("/videos/{id}", { params: { path: { id } } }),
    onSuccess: () => {
      // Its comments went with it (the comments context's keys start so).
      queryClient.removeQueries({ queryKey: ["comments"] });
      return queryClient.invalidateQueries({ queryKey: keys.list });
    },
  });
  return { ...mutation, forget: () => queryClient.removeQueries({ queryKey: keys.one(id) }) };
}
