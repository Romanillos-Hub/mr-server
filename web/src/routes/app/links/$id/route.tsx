import { createFileRoute, notFound } from "@tanstack/react-router";
import { isApiError } from "@/api";
import { LinkNotFound } from "@/features/links/LinkNotFound";
import { LinkTitle } from "@/features/links/LinkTitle";
import { linkQuery } from "@/features/links/queries";
import { isId } from "@/lib/prefixed-id";

export const Route = createFileRoute("/app/links/$id")({
  loader: async ({ context: { queryClient }, params: { id } }) => {
    if (!isId("link", id)) throw notFound();
    try {
      await queryClient.ensureQueryData(linkQuery(id));
    } catch (error) {
      if (isApiError(error) && error.status === 404) throw notFound();
      throw error;
    }
  },
  staticData: { crumb: ({ params }) => <LinkTitle id={params.id ?? ""} /> },
  notFoundComponent: LinkNotFound,
});
