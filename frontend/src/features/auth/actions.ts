"use server";

import { cookies } from "next/headers";
import { redirect } from "next/navigation";
import { callApi, readProblem } from "@/lib/api/client";
import { SESSION_COOKIE, sessionCookieOptions } from "@/lib/api/session-cookie";

export type SignInState = { error: string; username: string };
export type PasswordState = { status: "idle" | "done" | "error"; message: string };

const UNREACHABLE = "เชื่อมต่อระบบไม่ได้ กรุณาลองใหม่อีกครั้ง";

const field = (form: FormData, name: string) => {
  const value = form.get(name);
  return typeof value === "string" ? value : "";
};

/** Only paths of this site, so a link to the login page cannot send people elsewhere. */
function safePath(path: string): string {
  const base = "http://site.invalid";
  const url = URL.canParse(path, base) ? new URL(path, base) : null;
  return url?.origin === base && path.startsWith("/") ? `${url.pathname}${url.search}` : "/dashboard";
}

export async function signIn(_previous: SignInState, form: FormData): Promise<SignInState> {
  const username = field(form, "username").trim();
  let response: Response;
  try {
    response = await callApi("/auth/login", {
      method: "POST",
      body: JSON.stringify({ username, password: field(form, "password") }),
    });
  } catch {
    return { error: UNREACHABLE, username };
  }
  if (!response.ok) return { error: (await readProblem(response)).title, username };

  const { token, expiresInSeconds } = (await response.json()) as { token: string; expiresInSeconds: number };
  (await cookies()).set(SESSION_COOKIE, token, { ...sessionCookieOptions, maxAge: expiresInSeconds });
  redirect(safePath(field(form, "next")));
}

export async function signOut(): Promise<void> {
  try {
    await callApi("/auth/logout", { method: "POST" });
  } catch {
    // The cookie goes either way; the session then ends on its own after 30 idle minutes.
  }
  (await cookies()).set(SESSION_COOKIE, "", { ...sessionCookieOptions, maxAge: 0 });
  redirect("/login");
}

export async function changePassword(_previous: PasswordState, form: FormData): Promise<PasswordState> {
  const newPassword = field(form, "newPassword");
  if (newPassword !== field(form, "confirmPassword")) {
    return { status: "error", message: "รหัสผ่านใหม่ทั้งสองช่องไม่ตรงกัน" };
  }
  let response: Response;
  try {
    response = await callApi("/auth/password", {
      method: "POST",
      body: JSON.stringify({ currentPassword: field(form, "currentPassword"), newPassword }),
    });
  } catch {
    return { status: "error", message: UNREACHABLE };
  }
  if (response.status === 401) redirect("/login");
  if (response.ok) return { status: "done", message: "เปลี่ยนรหัสผ่านแล้ว และออกจากระบบในเครื่องอื่นทั้งหมดแล้ว" };
  const problem = await readProblem(response);
  return { status: "error", message: problem.errors?.[0]?.message ?? problem.title };
}
