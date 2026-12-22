import { createFileRoute } from "@tanstack/react-router";
import { LinksScreen } from "@/features/links/LinksScreen";

export const Route = createFileRoute("/app/links/")({ component: LinksScreen });
