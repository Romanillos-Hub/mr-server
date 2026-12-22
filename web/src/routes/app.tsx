import { createFileRoute, Link, Outlet, redirect, useRouter } from "@tanstack/react-router";
import {
  CalendarCheckIcon,
  FolderIcon,
  HouseIcon,
  LinkIcon,
  MessageSquareIcon,
  NotebookTextIcon,
  UsersRoundIcon,
  VideoIcon,
} from "lucide-react";
import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { isAdmin, session, useSession } from "@/api";
import { AppShell } from "@/features/shell/AppShell";
import { NotAllowed } from "@/features/shell/NotAllowed";
import { buttonVariants } from "@/ui/button";
import { NavList, navLinkVariants } from "@/ui/nav";
import { PageMessage } from "@/ui/page-message";

// Everything under /app needs a session, and is drawn inside the shell.
export const Route = createFileRoute("/app")({
  beforeLoad: ({ location }) => {
    if (session.getState().status !== "authenticated") {
      throw redirect({ to: "/login", search: { next: location.href } });
    }
  },
  staticData: { crumb: "shell.home" },
  component: AppLayout,
  // /app/<anything unknown>: the not-found page, inside the shell.
  notFoundComponent: AppNotFound,
});

function AppLayout() {
  const state = useSession();
  const router = useRouter();
  // The session can end while a page is open: sign-out here or in another
  // tab, or a refresh token the server no longer accepts. Signing out leads
  // to the front page (with a public site: the login, whose brand leads to
  // the site); an expired session to the login, and back here after.
  useEffect(() => {
    if (state.status === "anonymous") {
      if (session.endReason() === "expired") {
        void router.navigate({ to: "/login", search: { next: router.state.location.href } });
      } else {
        void router.navigate({ to: "/" });
      }
    }
  }, [state.status, router]);

  if (state.status === "anonymous") return null;
  // The administration is for the admin role. The API refuses anyway; this
  // spares showing pages that could not work.
  if (!isAdmin(state)) return <NotAllowed onLogout={() => void session.logout()} />;
  return (
    <AppShell nav={<AppNav />}>
      <Outlet />
    </AppShell>
  );
}

// The product's places. The composition root is the only place that knows them.
function AppNav() {
  const { t } = useTranslation();
  return (
    <NavList>
      <li>
        <Link to="/app" activeOptions={{ exact: true }} className={navLinkVariants()}>
          <HouseIcon aria-hidden="true" />
          {t("shell.home")}
        </Link>
      </li>
      <li>
        <Link to="/app/videos" className={navLinkVariants()}>
          <VideoIcon aria-hidden="true" />
          {t("videos.title")}
        </Link>
      </li>
      <li>
        <Link to="/app/links" className={navLinkVariants()}>
          <LinkIcon aria-hidden="true" />
          {t("links.title")}
        </Link>
      </li>
      <li>
        <Link to="/app/comments" className={navLinkVariants()}>
          <MessageSquareIcon aria-hidden="true" />
          {t("comments.title")}
        </Link>
      </li>
      <li>
        <Link to="/app/organizations" className={navLinkVariants()}>
          <UsersRoundIcon aria-hidden="true" />
          {t("organizations.title")}
        </Link>
      </li>
      <li>
        <Link to="/app/sign-ups" className={navLinkVariants()}>
          <CalendarCheckIcon aria-hidden="true" />
          {t("signUps.title")}
        </Link>
      </li>
      <li>
        <Link to="/app/notes" className={navLinkVariants()}>
          <NotebookTextIcon aria-hidden="true" />
          {t("notes.title")}
        </Link>
      </li>
      <li>
        <Link to="/app/files" className={navLinkVariants()}>
          <FolderIcon aria-hidden="true" />
          {t("files.title")}
        </Link>
      </li>
    </NavList>
  );
}

function AppNotFound() {
  const { t } = useTranslation();
  return (
    <PageMessage
      size="region"
      title={t("notFound.title")}
      action={
        <Link to="/app" className={buttonVariants()}>
          {t("common.home")}
        </Link>
      }
    >
      {t("notFound.body")}
    </PageMessage>
  );
}
