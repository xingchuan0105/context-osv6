type MiddlewareRedirect = {
  type: "redirect";
  destination: string;
};

type MiddlewareNext = {
  type: "next";
};

export type MiddlewareAction = MiddlewareRedirect | MiddlewareNext;

function resolveCompatibilityRedirect(pathname: string): string | null {
  if (pathname === "/dashboard/search") {
    return "/dashboard";
  }

  // Agent API doc moved off fragile public/*.md (was 404 on standalone).
  if (
    pathname === "/docs/api-access-for-agents.md" ||
    pathname === "/docs/api-access-for-agents"
  ) {
    return "/help/api-access/agents";
  }

  // Legacy/public share URLs under /workspaces/:id/share → app dashboard share UI.
  if (pathname.startsWith("/workspaces/")) {
    const match = pathname.match(
      /^\/workspaces\/([^/]+)\/share(?:\/(analytics|access-logs))?$/,
    );
    if (match) {
      const [, workspaceId, suffix] = match;
      return suffix
        ? `/dashboard/${workspaceId}/share/${suffix}`
        : `/dashboard/${workspaceId}/share`;
    }
  }

  return null;
}

/** 路径前缀决定的页面语言：/en 面由根 layout 输出 `<html lang="en">`（不依赖 cookie）。 */
export function localeForPath(pathname: string): "en" | null {
  return pathname === "/en" || pathname.startsWith("/en/") ? "en" : null;
}

export function resolveMiddlewareAction(
  pathname: string,
  _hasAuthSessionHint: boolean,
): MiddlewareAction {
  const compatibilityRedirect = resolveCompatibilityRedirect(pathname);

  if (compatibilityRedirect) {
    return { type: "redirect", destination: compatibilityRedirect };
  }

  return { type: "next" };
}
