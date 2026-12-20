export type StaffView = "table" | "grid";
export type StaffFilters = {
  q: string;
  unitId: string;
  staffTypeId: string;
  professionalTypeId: string;
  status: "" | "active" | "inactive";
  view: StaffView;
};

export type RawSearchParams = Record<string, string | string[] | undefined>;

export const emptyStaffFilters: StaffFilters = {
  q: "",
  unitId: "",
  staffTypeId: "",
  professionalTypeId: "",
  status: "",
  view: "table",
};

const MAX_TEXT = 100;

export function readParam(raw: RawSearchParams, key: string): string {
  const value = raw[key];
  return ((Array.isArray(value) ? value[0] : value) ?? "").trim().slice(0, MAX_TEXT);
}

const UUID = /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i;

/** An id from the URL, or "" when someone typed something else there. */
export function readId(raw: RawSearchParams, key: string): string {
  const value = readParam(raw, key);
  return UUID.test(value) ? value : "";
}

export function parseStaffFilters(raw: RawSearchParams): StaffFilters {
  const status = readParam(raw, "status");
  return {
    q: readParam(raw, "q"),
    unitId: readId(raw, "unitId"),
    staffTypeId: readId(raw, "staffTypeId"),
    professionalTypeId: readParam(raw, "professionalTypeId") === "none" ? "none" : readId(raw, "professionalTypeId"),
    status: status === "active" || status === "inactive" ? status : "",
    view: readParam(raw, "view") === "grid" ? "grid" : "table",
  };
}

export function staffHref(filters: Partial<StaffFilters>, cursor?: string): string {
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(filters)) {
    if (value && !(key === "view" && value === "table")) params.set(key, value);
  }
  if (cursor) params.set("cursor", cursor);
  const query = params.toString();
  return query ? `/staff?${query}` : "/staff";
}
