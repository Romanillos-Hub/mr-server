import { createFileRoute, useNavigate } from "@tanstack/react-router";
import { LinkScreen } from "@/features/links/LinkScreen";

export const Route = createFileRoute("/app/links/$id/")({ component: OneLink });

function OneLink() {
  const { id } = Route.useParams();
  const navigate = useNavigate();
  return (
    <LinkScreen
      id={id}
      onDeleted={(name) =>
        navigate({
          to: "/app/links",
          state: (state) => ({ ...state, linkNotice: { kind: "deleted", name } }),
        })
      }
    />
  );
}
