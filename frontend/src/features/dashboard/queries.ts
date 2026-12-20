import "server-only";

import { getHospitalJson } from "@/features/auth/session";
import { staffHref } from "@/features/staff/search-params";

type ApiCount = { id: string | null; label: string | null; value: number };
type ApiDashboard = {
  total: number;
  active: number;
  inactive: number;
  unitCount: number;
  dimensions: { id: string; nameTh: string }[];
  dimensionId: string | null;
  byDimension: ApiCount[];
  byProfession: ApiCount[];
  byStaffType: ApiCount[];
  topUnits: ApiCount[];
};

export type CountRow = { id: string; label: string; value: number; href: string };
export type Dashboard = Pick<ApiDashboard, "total" | "active" | "inactive" | "unitCount" | "dimensions"> & {
  dimension: { id: string; nameTh: string } | null;
  byDimension: CountRow[];
  /** Active staff who sit above this level, such as the hospital director. */
  outsideDimension: number;
  byProfession: CountRow[];
  byStaffType: CountRow[];
  topUnits: CountRow[];
};

const toRows = (counts: ApiCount[], filter: "unitId" | "professionalTypeId" | "staffTypeId", emptyLabel = "-"): CountRow[] =>
  counts.map(({ id, label, value }) => ({
    id: id ?? "none",
    label: label ?? emptyLabel,
    value,
    href: staffHref({ [filter]: id ?? "none", status: "active" }),
  }));

export async function getDashboard(requestedDimension: string): Promise<Dashboard> {
  const query = requestedDimension ? `?groupByUnitTypeId=${requestedDimension}` : "";
  const { dimensionId, byDimension, byProfession, byStaffType, topUnits, ...data } = await getHospitalJson<ApiDashboard>(`/dashboard${query}`);
  return {
    ...data,
    dimension: data.dimensions.find((item) => item.id === dimensionId) ?? null,
    byDimension: toRows(byDimension, "unitId"),
    outsideDimension: byDimension.reduce((left, row) => left - row.value, data.active),
    byProfession: toRows(byProfession, "professionalTypeId", "ไม่มีใบอนุญาตวิชาชีพ"),
    byStaffType: toRows(byStaffType, "staffTypeId"),
    topUnits: toRows(topUnits, "unitId"),
  };
}
