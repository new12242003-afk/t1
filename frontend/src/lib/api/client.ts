import "server-only";

import { cookies, headers } from "next/headers";
import { redirect } from "next/navigation";
import { SESSION_COOKIE } from "@/lib/api/session-cookie";

const API_URL = process.env.API_URL ?? "http://127.0.0.1:8080";

/**
 * Header that holds the visitor's address, set by the proxy in front of this server:
 * `cf-connecting-ip` behind Cloudflare. Without a proxy anyone can send such a header,
 * so none is trusted unless this is configured.
 */
const CLIENT_IP_HEADER = process.env.CLIENT_IP_HEADER;

/** Body of an error answer (RFC 9457). Titles and messages are in Thai and safe to show. */
export type Problem = { title: string; code: string; errors?: { field: string; message: string }[] };

/** Calls the Rust API as the signed-in user. The browser never learns the API address or the token. */
export async function callApi(path: string, init: { method?: "GET" | "POST"; body?: string } = {}): Promise<Response> {
  const [cookieStore, requestHeaders] = await Promise.all([cookies(), headers()]);
  const token = cookieStore.get(SESSION_COOKIE)?.value;
  const outgoing = new Headers();
  if (token) outgoing.set("Authorization", `Bearer ${token}`);
  if (init.body !== undefined) outgoing.set("Content-Type", "application/json");
  // For the audit log and the limit on sign-in attempts.
  const clientIp = CLIENT_IP_HEADER ? requestHeaders.get(CLIENT_IP_HEADER) : null;
  if (clientIp) outgoing.set("X-Client-Ip", clientIp);
  const userAgent = requestHeaders.get("user-agent");
  if (userAgent) outgoing.set("User-Agent", userAgent);
  return fetch(`${API_URL}/api/v1${path}`, { ...init, headers: outgoing, cache: "no-store" });
}

/** Reads JSON for a page. Returns null for 404 and sends visitors without a session to the login page. */
export async function getJson<T>(path: string): Promise<T | null> {
  const response = await callApi(path);
  if (response.status === 401) redirect("/login");
  if (response.status === 404) return null;
  if (!response.ok) throw new Error(`API answered ${response.status} for ${path.split("?")[0]}`);
  return (await response.json()) as T;
}

export async function readProblem(response: Response): Promise<Problem> {
  try {
    return (await response.json()) as Problem;
  } catch {
    return { title: "ระบบขัดข้อง กรุณาลองใหม่", code: "internal" };
  }
}
