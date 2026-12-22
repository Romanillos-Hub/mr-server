import { createFileRoute, useNavigate } from "@tanstack/react-router";
import { LinkDetails } from "@/features/links/LinkDetails";
import { LinkForm } from "@/features/links/LinkForm";
import { VideoScreen } from "@/features/videos/VideoScreen";

export const Route = createFileRoute("/app/videos/$id/")({ component: OneVideo });

function OneVideo() {
  const { id } = Route.useParams();
  const navigate = useNavigate();
  return (
    <VideoScreen
      key={id}
      id={id}
      // A video's links read and are written like the general ones.
      linkForm={(props) => <LinkForm {...props} />}
      linkDetails={(link) => <LinkDetails link={link} />}
      onDeleted={(title) =>
        navigate({
          to: "/app/videos",
          state: (state) => ({ ...state, videoNotice: { kind: "deleted", title } }),
        })
      }
    />
  );
}
