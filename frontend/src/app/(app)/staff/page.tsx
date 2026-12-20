import type { Metadata } from "next";
import { Suspense } from "react";
import { LoadingBlocks, PageHeader } from "@/components/ui/primitives";
import { getSession } from "@/features/auth/session";
import { getUnitDimensions } from "@/features/org/queries";
import { StaffFilterPanel } from "@/features/staff/components/staff-filter-panel";
import { StaffResults } from "@/features/staff/components/staff-results";
import { getStaffFilterOptions, listStaff } from "@/features/staff/queries";
import { parseStaffFilters, readId, type RawSearchParams } from "@/features/staff/search-params";

export const metadata: Metadata = { title: "บุคลากร" };

export default function StaffPage({ searchParams }: PageProps<"/staff">) {
  return (
    <>
      <PageHeader title="บุคลากร" />
      <Suspense fallback={<LoadingBlocks />}>
        <StaffDirectory searchParams={searchParams} />
      </Suspense>
    </>
  );
}

async function StaffDirectory({ searchParams }: { searchParams: Promise<RawSearchParams> }) {
  const raw = await searchParams;
  const filters = parseStaffFilters(raw);
  const cursor = readId(raw, "cursor");
  const [session, page, dimensions, options] = await Promise.all([
    getSession(),
    listStaff(filters, cursor),
    getUnitDimensions(filters.unitId),
    getStaffFilterOptions(),
  ]);
  return (
    <StaffFilterPanel filters={filters} dimensions={dimensions} {...options}>
      <StaffResults page={page} filters={filters} cursor={cursor} permissions={session.permissions} />
    </StaffFilterPanel>
  );
}
