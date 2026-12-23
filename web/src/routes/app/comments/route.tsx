import { createFileRoute, type ErrorComponentProps, Outlet, useRouter } from "@tanstack/react-router";
import { RouteError } from "@/features/shell/RouteError";

export const Route = createFileRoute("/app/comments")({
  staticData: { crumb: "comments.title" },
  component: Outlet,
  errorComponent: Failed,
});

function Failed({ error, reset }: ErrorComponentProps) {
  const router = useRouter();
  return (
    <RouteError
      size="region"
      error={error}
      home={null}
      onRetry={() => {
        reset();
        void router.invalidate();
      }}
    />
  );
}
