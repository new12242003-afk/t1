import type { Metadata } from "next";
import Link from "next/link";
import { Suspense } from "react";
import { BarList } from "@/components/ui/bar-list";
import { Card, LoadingBlocks, PageHeader, StatCard } from "@/components/ui/primitives";
import { getDashboard } from "@/features/dashboard/queries";
import { readId, type RawSearchParams } from "@/features/staff/search-params";
import { formatNumber } from "@/lib/format/thai";

export const metadata: Metadata = { title: "แดชบอร์ด" };

export default function DashboardPage({ searchParams }: PageProps<"/dashboard">) {
  return (
    <>
      <PageHeader title="แดชบอร์ด" description="กราฟนับเฉพาะผู้ที่ปฏิบัติงานอยู่ กดที่แถวเพื่อดูรายชื่อ" />
      <Suspense fallback={<LoadingBlocks />}>
        <DashboardContent searchParams={searchParams} />
      </Suspense>
    </>
  );
}

async function DashboardContent({ searchParams }: { searchParams: Promise<RawSearchParams> }) {
  const data = await getDashboard(readId(await searchParams, "by"));
  return (
    <div className="space-y-6">
      <dl className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <StatCard label="บุคลากรทั้งหมด" value={formatNumber(data.total)} />
        <StatCard label="ปฏิบัติงานอยู่" value={formatNumber(data.active)} />
        <StatCard label="ปิดใช้งาน" value={formatNumber(data.inactive)} />
        <StatCard label="หน่วยงาน" value={formatNumber(data.unitCount)} />
      </dl>
      {data.dimension ? <Card
        title={`จำนวนตาม${data.dimension.nameTh}`}
        action={
          <nav aria-label="เลือกระดับหน่วยงาน" className="flex rounded-lg bg-slate-100 p-1 text-sm">
            {data.dimensions.map((item) => (
              <Link
                key={item.id}
                href={`/dashboard?by=${item.id}`}
                scroll={false}
                aria-current={item.id === data.dimension?.id ? "true" : undefined}
                className="rounded-md px-3 py-1 text-slate-600 hover:text-slate-900 aria-[current]:bg-white aria-[current]:font-medium aria-[current]:text-blue-800 aria-[current]:shadow-sm"
              >
                {item.nameTh}
              </Link>
            ))}
          </nav>
        }
      >
        <BarList rows={data.byDimension} total={data.active} caption={`จำนวนบุคลากรตาม${data.dimension.nameTh}`} />
        {data.outsideDimension > 0 ? (
          <p className="mt-3 text-sm text-slate-600">
            อีก {formatNumber(data.outsideDimension)} คนไม่ได้สังกัด{data.dimension.nameTh}ใด จึงไม่อยู่ในกราฟนี้
          </p>
        ) : null}
      </Card> : null}
      <div className="grid items-start gap-6 xl:grid-cols-2">
        <Card title="จำนวนตามวิชาชีพ">
          <BarList rows={data.byProfession} total={data.active} caption="จำนวนบุคลากรตามวิชาชีพ" />
        </Card>
        <Card title="จำนวนตามประเภทบุคลากร">
          <BarList rows={data.byStaffType} total={data.active} caption="จำนวนบุคลากรตามประเภทบุคลากร" />
        </Card>
      </div>
      <Card title="หน่วยงานที่มีบุคลากรมากที่สุด 10 อันดับ">
        <BarList rows={data.topUnits} total={data.active} caption="หน่วยงานที่มีบุคลากรมากที่สุด" />
      </Card>
    </div>
  );
}
