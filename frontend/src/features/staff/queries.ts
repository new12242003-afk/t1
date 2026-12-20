import "server-only";

import { getHospitalJson } from "@/features/auth/session";
import type { StaffFilters } from "@/features/staff/search-params";
import { getJson } from "@/lib/api/client";

/** Position, unit and type are empty once a person has left. */
export type StaffListItem = {
  id: string;
  staffCode: string;
  fullName: string;
  positionName: string | null;
  unitId: string | null;
  unitName: string | null;
  staffTypeName: string | null;
  professionName: string | null;
  status: "active" | "inactive";
};
export type StaffPage = { items: StaffListItem[]; total: number; nextCursor: string | null };
export type Option = { id: string; nameTh: string };
export type LicenseState = "valid" | "expiring" | "expired" | "suspended" | "revoked";
export type EducationLevel = "below_bachelor" | "diploma" | "bachelor" | "graduate_diploma" | "master" | "doctorate" | "other";
export type StaffProfile = StaffListItem & {
  contacts: { contactType: "work_phone" | "extension" | "work_mobile" | "work_email" | "other"; value: string }[];
  /** Null when this user may not read work history. */
  professional: {
    employedSince: string | null;
    assignments: {
      id: string;
      unitId: string;
      unitName: string;
      positionName: string | null;
      unitRole: "member" | "head" | "acting_head" | "deputy_head";
      startDate: string;
      endDate: string | null;
    }[];
    education: { id: string; educationLevel: EducationLevel; degreeName: string | null; institution: string; graduationYear: number | null }[];
    licenses: { id: string; licenseNumber: string; issuingBody: string; expiryDate: string | null; state: LicenseState }[];
    trainings: { id: string; courseName: string; startDate: string; hours: number | null }[];
  } | null;
};

/** Divides evenly into the two- and three-column card layouts. */
const PAGE_SIZE = 24;

export async function listStaff(filters: StaffFilters, cursor: string): Promise<StaffPage> {
  const params = new URLSearchParams({ limit: String(PAGE_SIZE) });
  const { q, unitId, staffTypeId, professionalTypeId, status } = filters;
  for (const [key, value] of Object.entries({ q, unitId, staffTypeId, professionalTypeId, status, cursor })) {
    if (value) params.set(key, value);
  }
  const { data, page } = await getHospitalJson<{ data: StaffListItem[]; page: { total: number; nextCursor: string | null } }>(`/staff?${params}`);
  return { items: data, ...page };
}

export async function getStaffFilterOptions(): Promise<{ staffTypes: Option[]; professionalTypes: Option[] }> {
  const [staffTypes, professionalTypes] = await Promise.all([
    getHospitalJson<Option[]>("/staff-types"),
    getHospitalJson<Option[]>("/professional-types"),
  ]);
  return { staffTypes, professionalTypes: [...professionalTypes, { id: "none", nameTh: "ไม่มีใบอนุญาตวิชาชีพ" }] };
}

export const getStaffProfile = (staffId: string) => getJson<StaffProfile>(`/staff/${encodeURIComponent(staffId)}`);
