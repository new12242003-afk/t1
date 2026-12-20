import "server-only";

import { cache } from "react";
import { getHospitalJson } from "@/features/auth/session";
import { getJson } from "@/lib/api/client";

type ApiUnit = {
  id: string;
  parentUnitId: string | null;
  unitTypeId: string;
  typeName: string;
  nameTh: string;
  totalStaff: number;
};
type ApiUnitType = { id: string; nameTh: string; isFilterDimension: boolean };

export type UnitNode = ApiUnit & { children: UnitNode[] };
export type UnitLink = { id: string; nameTh: string };
export type UnitDetail = UnitLink & {
  code: string | null;
  typeName: string;
  /** Root first, the parent last. */
  breadcrumb: UnitLink[];
  head: { staffId: string; fullName: string; positionName: string | null } | null;
  directStaff: number;
  totalStaff: number;
  children: (UnitLink & { totalStaff: number })[];
};
export type UnitDimension = { typeId: string; label: string; value: string; options: UnitLink[] };

const getUnits = cache(() => getHospitalJson<ApiUnit[]>("/org-units/tree"));

export async function getUnitTree(): Promise<UnitNode[]> {
  const nodes = new Map((await getUnits()).map((unit) => [unit.id, { ...unit, children: [] as UnitNode[] }]));
  const roots: UnitNode[] = [];
  for (const node of nodes.values()) {
    // A unit whose parent is inactive, and so not listed, is shown at the top level.
    const siblings = (node.parentUnitId ? nodes.get(node.parentUnitId)?.children : undefined) ?? roots;
    siblings.push(node);
  }
  return roots;
}

export const getUnitDetail = (unitId: string) => getJson<UnitDetail>(`/org-units/${encodeURIComponent(unitId)}`);

/**
 * One dropdown per unit type the hospital marked as a filter dimension. Each list
 * is narrowed by the choice made in the dropdowns before it.
 */
export async function getUnitDimensions(selectedUnitId: string): Promise<UnitDimension[]> {
  const [units, unitTypes] = await Promise.all([getUnits(), getHospitalJson<ApiUnitType[]>("/unit-types")]);
  const unitById = new Map(units.map((unit) => [unit.id, unit]));
  /** The unit itself first, the root last. */
  const pathOf = (unitId: string): ApiUnit[] => {
    const path: ApiUnit[] = [];
    for (let unit = unitById.get(unitId); unit; unit = unit.parentUnitId ? unitById.get(unit.parentUnitId) : undefined) path.push(unit);
    return path;
  };
  const selectedPath = pathOf(selectedUnitId);

  let scopeId = "";
  return unitTypes
    .filter((type) => type.isFilterDimension)
    .map((type) => {
      const currentScope = scopeId;
      const value = selectedPath.find((unit) => unit.unitTypeId === type.id)?.id ?? "";
      if (value) scopeId = value;
      return {
        typeId: type.id,
        label: type.nameTh,
        value,
        options: units
          .filter((unit) => unit.unitTypeId === type.id && (!currentScope || pathOf(unit.id).some((ancestor) => ancestor.id === currentScope)))
          .map(({ id, nameTh }) => ({ id, nameTh })),
      };
    });
}
