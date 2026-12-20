import type { NextRequest } from "next/server";
import { callApi, readProblem } from "@/lib/api/client";

const MAX_BODY = 16_384;

/** Passes the request on with the session attached, and streams the file back. */
export async function POST(request: NextRequest): Promise<Response> {
  // Server Actions make this check themselves; route handlers have to do it.
  const origin = request.headers.get("origin");
  if (!origin || !URL.canParse(origin) || new URL(origin).host !== request.headers.get("host")) {
    return Response.json({ title: "คำขอไม่ถูกต้อง", code: "bad_origin" }, { status: 403 });
  }
  const body = await request.text();
  if (body.length > MAX_BODY) return Response.json({ title: "คำขอไม่ถูกต้อง", code: "too_large" }, { status: 413 });

  try {
    const me = await callApi("/auth/me");
    if (!me.ok) return Response.json(await readProblem(me), { status: me.status });
    const { hospitals } = (await me.json()) as { hospitals: { id: string }[] };
    if (!hospitals[0]) return Response.json({ title: "บัญชีนี้ไม่มีสิทธิ์ทำรายการนี้", code: "forbidden" }, { status: 403 });

    const file = await callApi(`/hospitals/${hospitals[0].id}/exports`, { method: "POST", body });
    if (!file.ok) return Response.json(await readProblem(file), { status: file.status });
    const headers = new Headers({ "Cache-Control": "no-store", "X-Content-Type-Options": "nosniff" });
    for (const name of ["Content-Type", "Content-Disposition", "Content-Length"]) {
      const value = file.headers.get(name);
      if (value) headers.set(name, value);
    }
    return new Response(file.body, { headers });
  } catch {
    return Response.json({ title: "เชื่อมต่อระบบไม่ได้ กรุณาลองใหม่", code: "unreachable" }, { status: 503 });
  }
}
