import { infiniteQueryOptions, queryOptions, useMutation, useQueryClient } from "@tanstack/react-query";
import { data, type Flat, flatten, flattenPage, linksApi } from "@/api";
import type { components } from "@/api/link";

type Schemas = components["schemas"];
export type Link = Flat<Schemas["LinkResource"]>;

/** What a form of a link holds: every text there, `""` when there is none. */
export interface LinkValues {
  kind: string;
  name: string;
  icon: string;
  href: string;
  description: string;
}

/** The limits the API enforces (api/openapi/component/link_content.yaml). The server stays the judge. */
export const KIND = { max: 50 } as const;
export const NAME = { max: 120 } as const;
export const ICON = { max: 2048 } as const;
export const DESCRIPTION = { max: 500 } as const;

const keys = {
  list: ["links", "list"] as const,
  one: (id: string) => ["links", "one", id] as const,
};

/** The general links, in the order they were added, a page at a time. */
export const linksQuery = infiniteQueryOptions({
  queryKey: keys.list,
  queryFn: async ({ pageParam, signal }) =>
    flattenPage(
      await data(linksApi.GET("/links", { params: { query: { "page[after]": pageParam } }, signal })),
    ),
  initialPageParam: undefined as string | undefined,
  getNextPageParam: (page) => page.next,
  select: ({ pages }) => pages.flatMap((page) => page.items),
});

export const linkQuery = (id: string) =>
  queryOptions({
    queryKey: keys.one(id),
    queryFn: async ({ signal }) =>
      flatten(await data(linksApi.GET("/links/{id}", { params: { path: { id } }, signal }))),
  });

function useSaved() {
  const queryClient = useQueryClient();
  return (link: Link) => {
    queryClient.setQueryData(linkQuery(link.id).queryKey, link);
    return queryClient.invalidateQueries({ queryKey: keys.list });
  };
}

export function useAddLink() {
  return useMutation({
    mutationFn: async ({ id, ...attributes }: LinkValues & { id: string }) =>
      flatten(await data(linksApi.POST("/links", { body: { data: { type: "links", id, attributes } } }))),
    onSuccess: useSaved(),
  });
}

export function useEditLink(id: string) {
  return useMutation({
    mutationFn: async (attributes: Partial<LinkValues>) =>
      flatten(
        await data(
          linksApi.PATCH("/links/{id}", {
            params: { path: { id } },
            body: { data: { type: "links", id, attributes } },
          }),
        ),
      ),
    onSuccess: useSaved(),
  });
}

/** As the videos': the caller `forget`s the link once it has left its page. */
export function useDeleteLink(id: string) {
  const queryClient = useQueryClient();
  const mutation = useMutation({
    mutationFn: () => linksApi.DELETE("/links/{id}", { params: { path: { id } } }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: keys.list }),
  });
  return { ...mutation, forget: () => queryClient.removeQueries({ queryKey: keys.one(id) }) };
}
