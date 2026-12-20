import type { Metadata } from "next";
import { Suspense } from "react";
import { Card, LoadingBlocks, PageHeader } from "@/components/ui/primitives";
import { UnitTree } from "@/features/org/components/unit-tree";
import { getUnitTree } from "@/features/org/queries";

export const metadata: Metadata = { title: "หน่วยงาน" };

export default function OrgPage() {
  return (
    <>
      <PageHeader title="โครงสร้างหน่วยงาน" description="จำนวนคนนับเฉพาะผู้ที่ปฏิบัติงานอยู่ และรวมหน่วยงานย่อย" />
      <Suspense fallback={<LoadingBlocks />}>
        <Organization />
      </Suspense>
    </>
  );
}

async function Organization() {
  return (
    <Card>
      <UnitTree nodes={await getUnitTree()} openLevels={2} />
    </Card>
  );
}
