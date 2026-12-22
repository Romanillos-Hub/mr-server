import { createFileRoute } from "@tanstack/react-router";
import { Landing } from "@/features/landing/LandingRoute";
// The public front door: outside /app, so no session is needed to see it.
export const Route = createFileRoute("/")({ component: Landing });
