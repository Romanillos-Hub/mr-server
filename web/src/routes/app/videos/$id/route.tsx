import { createFileRoute, notFound } from "@tanstack/react-router";
import { isApiError } from "@/api";
import { videoQuery } from "@/features/videos/queries";
import { VideoNotFound } from "@/features/videos/VideoNotFound";
import { VideoTitle } from "@/features/videos/VideoTitle";
import { isId } from "@/lib/prefixed-id";

export const Route = createFileRoute("/app/videos/$id")({
  loader: async ({ context: { queryClient }, params: { id } }) => {
    if (!isId("vid", id)) throw notFound();
    try {
      await queryClient.ensureQueryData(videoQuery(id));
    } catch (error) {
      if (isApiError(error) && error.status === 404) throw notFound();
      throw error;
    }
  },
  staticData: { crumb: ({ params }) => <VideoTitle id={params.id ?? ""} /> },
  notFoundComponent: VideoNotFound,
});
