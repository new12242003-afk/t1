import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { Suspense } from "react";
import { Card, LoadingBlocks, StatCard } from "@/components/ui/primitives";
import { getUnitDetail } from "@/features/org/queries";
import { staffHref } from "@/features/staff/search-params";
import { formatNumber } from "@/lib/format/thai";

export const metadata: Metadata = { title: "รายละเอียดหน่วยงาน" };

export default function UnitPage({ params }: PageProps<"/org/[unitId]">) {
  return (
    <Suspense fallback={<LoadingBlocks />}>
      <UnitContent params={params} />
    </Suspense>
  );
}

async function UnitContent({ params }: { params: Promise<{ unitId: string }> }) {
  const unit = await getUnitDetail((await params).unitId);
  if (!unit) notFound();

  return (
    <div className="space-y-6">
      <header>
        <nav aria-label="เส้นทางหน่วยงาน">
          <ol className="mb-2 flex flex-wrap gap-x-2 text-sm text-slate-600">
            <li><Link href="/org" className="rounded text-blue-700 hover:underline">หน่วยงาน</Link></li>
            {unit.breadcrumb.map((item) => (
              <li key={item.id} className="before:mr-2 before:content-['/']">
                <Link href={`/org/${item.id}`} className="rounded text-blue-700 hover:underline">{item.nameTh}</Link>
              </li>
            ))}
          </ol>
        </nav>
        <h1 className="text-2xl font-semibold text-balance">{unit.nameTh}</h1>
        <p className="text-slate-600">{unit.typeName} · รหัส <span translate="no">{unit.code ?? "-"}</span></p>
      </header>

      <dl className="grid grid-cols-2 gap-4">
        <StatCard label="สังกัดหน่วยนี้โดยตรง" value={formatNumber(unit.directStaff)} />
        <StatCard label="รวมหน่วยงานย่อย" value={formatNumber(unit.totalStaff)} />
      </dl>

      <Card title="หัวหน้าหน่วยงาน">
        {unit.head ? (
          <p>
            <Link href={`/staff/${unit.head.staffId}`} className="rounded font-medium text-blue-800 hover:underline">{unit.head.fullName}</Link>
            <span className="block text-slate-600">{unit.head.positionName}</span>
          </p>
        ) : (
          <p className="text-slate-600">ยังไม่ได้กำหนดหัวหน้าหน่วยงาน</p>
        )}
      </Card>

      {unit.children.length > 0 ? (
        <Card title="หน่วยงานย่อย">
          <ul className="divide-y divide-slate-100">
            {unit.children.map((child) => (
              <li key={child.id} className="flex items-center justify-between gap-3 py-2.5">
                <Link href={`/org/${child.id}`} className="min-w-0 rounded font-medium text-blue-800 hover:underline">{child.nameTh}</Link>
                <span className="text-sm whitespace-nowrap text-slate-700 tabular-nums">{formatNumber(child.totalStaff)} คน</span>
              </li>
            ))}
          </ul>
        </Card>
      ) : null}

      <Link href={staffHref({ unitId: unit.id, status: "active" })} className="inline-block rounded-lg bg-blue-700 px-4 py-2 font-medium text-white hover:bg-blue-800">
        ดูรายชื่อบุคลากรในหน่วยนี้
      </Link>
    </div>
  );
}
