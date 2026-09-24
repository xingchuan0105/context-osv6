import { NextRequest, NextResponse } from "next/server";

import { AUTH_SESSION_COOKIE_NAME } from "./lib/auth/server-session";
import { localeForPath, resolveMiddlewareAction } from "./lib/middleware-routing";

// next-intl 的 requestLocale 读取该请求头，优先于 locale cookie（见 i18n/request.ts）。
const NEXT_INTL_LOCALE_HEADER = "X-NEXT-INTL-LOCALE";

export function middleware(request: NextRequest) {
  const action = resolveMiddlewareAction(
    request.nextUrl.pathname,
    Boolean(request.cookies.get(AUTH_SESSION_COOKIE_NAME)),
  );

  if (action.type === "next") {
    const pathLocale = localeForPath(request.nextUrl.pathname);
    if (!pathLocale) {
      return NextResponse.next();
    }
    const headers = new Headers(request.headers);
    headers.set(NEXT_INTL_LOCALE_HEADER, pathLocale);
    return NextResponse.next({ request: { headers } });
  }

  const url = request.nextUrl.clone();
  url.pathname = action.destination;

  return NextResponse.redirect(url);
}

export const config = {
  matcher: ["/((?!api|_next/static|_next/image|favicon.ico).*)"],
};
