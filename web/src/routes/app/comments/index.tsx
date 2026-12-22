import { createFileRoute, Link, useNavigate } from "@tanstack/react-router";
import { CommentsScreen } from "@/features/comments/CommentsScreen";
import { type CommentState, STATES } from "@/features/comments/queries";

export const Route = createFileRoute("/app/comments/")({
  // /app/comments?state=pending. A value nobody offers is dropped.
  validateSearch: (search: Record<string, unknown>): { state?: CommentState } => {
    const state = STATES.find((one) => one === search.state);
    return state ? { state } : {};
  },
  component: Comments,
});

function Comments() {
  const { state } = Route.useSearch();
  const navigate = useNavigate();
  return (
    <CommentsScreen
      state={state}
      onState={(next) => void navigate({ to: "/app/comments", search: next ? { state: next } : {} })}
      videoLink={(id, title) => (
        <Link
          to="/app/videos/$id"
          params={{ id }}
          className="rounded-sm text-link underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
        >
          {title}
        </Link>
      )}
    />
  );
}
