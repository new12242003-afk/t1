/** The `__Host-` prefix makes browsers insist on HTTPS (or localhost), this host only, and path `/`. */
export const SESSION_COOKIE = "__Host-session";

export const sessionCookieOptions = { httpOnly: true, secure: true, sameSite: "lax", path: "/" } as const;
