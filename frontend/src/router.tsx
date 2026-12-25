import {
  Outlet,
  createRootRoute,
  createRoute,
  createRouter,
  redirect,
} from "@tanstack/react-router";
import { WorkspaceLayout } from "@/components/WorkspaceLayout";
import { LoginPage } from "@/features/auth/LoginPage";
import { RegisterPage } from "@/features/auth/RegisterPage";
import { DirectoryPage } from "@/features/directory/DirectoryPage";
import { FamilyTreePage } from "@/features/family-tree/FamilyTreePage";
import { PublicSharePage } from "@/features/shares/PublicSharePage";
import { SocialWebPage } from "@/features/social-web/SocialWebPage";

export interface TreeSearchParams {
  rootPersonId?: string;
  selectedPersonId?: string;
}

export interface WebSearchParams {
  selectedPersonId?: string;
  circleIds?: string;
  includeFamily?: boolean;
  minCloseness?: number;
  pathOpen?: boolean;
}

export interface DirectorySearchParams {
  selectedPersonId?: string;
}

function asOptionalString(value: unknown): string | undefined {
  return typeof value === "string" && value.length > 0 ? value : undefined;
}

function asOptionalBoolean(value: unknown): boolean | undefined {
  if (typeof value === "boolean") return value;
  if (value === "true") return true;
  if (value === "false") return false;
  return undefined;
}

function asOptionalNumber(value: unknown): number | undefined {
  if (typeof value === "number" && Number.isFinite(value)) return value;
  if (typeof value === "string" && value.length > 0) {
    const parsed = Number(value);
    if (Number.isFinite(parsed)) return parsed;
  }
  return undefined;
}

const rootRoute = createRootRoute({
  component: () => <Outlet />,
});

const indexRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/",
  beforeLoad: () => {
    throw redirect({ to: "/tree", search: {} });
  },
});

const loginRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/login",
  component: LoginPage,
});

const registerRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/register",
  component: RegisterPage,
});

const treeRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/tree",
  validateSearch: (search: Record<string, unknown>): TreeSearchParams => ({
    rootPersonId: asOptionalString(search.rootPersonId),
    selectedPersonId: asOptionalString(search.selectedPersonId),
  }),
  component: () => (
    <WorkspaceLayout>
      <FamilyTreePage />
    </WorkspaceLayout>
  ),
});

const webRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/web",
  validateSearch: (search: Record<string, unknown>): WebSearchParams => ({
    selectedPersonId: asOptionalString(search.selectedPersonId),
    circleIds: asOptionalString(search.circleIds),
    includeFamily: asOptionalBoolean(search.includeFamily),
    minCloseness: asOptionalNumber(search.minCloseness),
    pathOpen: asOptionalBoolean(search.pathOpen),
  }),
  component: () => (
    <WorkspaceLayout>
      <SocialWebPage />
    </WorkspaceLayout>
  ),
});

const peopleRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/people",
  validateSearch: (
    search: Record<string, unknown>,
  ): DirectorySearchParams => ({
    selectedPersonId: asOptionalString(search.selectedPersonId),
  }),
  component: () => (
    <WorkspaceLayout>
      <DirectoryPage />
    </WorkspaceLayout>
  ),
});

const publicShareRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/share/$token",
  component: PublicSharePage,
});

const routeTree = rootRoute.addChildren([
  indexRoute,
  loginRoute,
  registerRoute,
  treeRoute,
  webRoute,
  peopleRoute,
  publicShareRoute,
]);

export const router = createRouter({ routeTree });

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}
