import "server-only";

import { cache } from "react";
import { getJson } from "@/lib/api/client";

type Hospital = { id: string; nameTh: string };
type Me = { displayName: string; mustChangePassword: boolean; permissions: string[]; hospitals: Hospital[] };
export type Session = Omit<Me, "hospitals"> & { hospital: Hospital };

/**
 * The signed-in user. Permissions decide what the page offers; the API checks them again.
 * `cache` shares one read among all components of a request.
 */
export const getSession = cache(async (): Promise<Session> => {
  const me = await getJson<Me>("/auth/me");
  const hospital = me?.hospitals[0];
  if (!me || !hospital) throw new Error("This account has no role in any hospital");
  const { displayName, mustChangePassword, permissions } = me;
  return { displayName, mustChangePassword, permissions, hospital };
});

/** Reads a resource of the user's hospital. */
export async function getHospitalJson<T>(path: string): Promise<T> {
  const { hospital } = await getSession();
  const data = await getJson<T>(`/hospitals/${hospital.id}${path}`);
  if (data === null) throw new Error(`Not found: ${path.split("?")[0]}`);
  return data;
}
