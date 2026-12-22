import { createFileRoute } from "@tanstack/react-router";
import { VideosScreen } from "@/features/videos/VideosScreen";

export const Route = createFileRoute("/app/videos/")({ component: VideosScreen });
