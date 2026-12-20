import Link from "next/link";
import { Avatar, EmptyState, StaffStatusBadge } from "@/components/ui/primitives";
import { ExportDialog } from "@/features/staff/components/export-dialog";
import type { StaffListItem, StaffPage } from "@/features/staff/queries";
import { staffHref, type StaffFilters } from "@/features/staff/search-params";
import { formatNumber } from "@/lib/format/thai";

const pagerLink = "rounded-lg border border-slate-300 bg-white px-4 py-2 font-medium text-slate-700 hover:border-slate-400 hover:text-slate-900";

type Props = {
  page: StaffPage;
  filters: StaffFilters;
  cursor: string;
  /** Codes of what the user may do, such as `export.directory`. */
  permissions: string[];
};

export function StaffResults({ page, filters, cursor, permissions }: Props) {
  const canExport = permissions.includes("export.directory") && page.total > 0;
  return (
    <section aria-label="ผลการค้นหา">
      <div className="mb-3 flex flex-wrap items-center justify-between gap-3">
        <p aria-live="polite" className="text-slate-600">
          พบ <strong className="font-semibold text-slate-900">{formatNumber(page.total)}</strong> คน
        </p>
        <div className="flex items-center gap-3">
        {canExport ? <ExportDialog filters={filters} total={page.total} canExportProfessional={permissions.includes("export.professional")} /> : null}
        <nav aria-label="รูปแบบการแสดงผล" className="flex rounded-lg bg-slate-200/70 p-1 text-sm">
          {([["table", "ตาราง"], ["grid", "การ์ด"]] as const).map(([view, label]) => (
            <Link
              key={view}
              href={staffHref({ ...filters, view }, cursor)}
              scroll={false}
              aria-current={filters.view === view ? "true" : undefined}
              className="rounded-md px-3 py-1 text-slate-600 hover:text-slate-900 aria-[current]:bg-white aria-[current]:font-medium aria-[current]:text-blue-800 aria-[current]:shadow-sm"
            >
              {label}
            </Link>
          ))}
        </nav>
        </div>
      </div>
      {page.items.length === 0 ? (
        <EmptyState title="ไม่พบบุคลากรตามเงื่อนไขนี้">ลองตรวจตัวสะกด หรือล้างตัวกรองบางรายการ</EmptyState>
      ) : filters.view === "grid" ? (
        <StaffGrid items={page.items} />
      ) : (
        <StaffTable items={page.items} />
      )}
      {cursor || page.nextCursor ? (
        <nav aria-label="เปลี่ยนหน้า" className="mt-4 flex justify-between gap-3">
          {cursor ? <Link href={staffHref(filters)} className={pagerLink}>กลับหน้าแรก</Link> : <span />}
          {page.nextCursor ? <Link href={staffHref(filters, page.nextCursor)} className={pagerLink}>หน้าถัดไป</Link> : null}
        </nav>
      ) : null}
    </section>
  );
}

function StaffTable({ items }: { items: StaffListItem[] }) {
  return (
    <div className="overflow-hidden rounded-xl border border-slate-200 bg-white">
      <table className="w-full text-left">
        <thead className="border-b border-slate-200 bg-slate-50 text-sm text-slate-600">
          <tr>
            <th scope="col" className="px-4 py-3 font-medium">ชื่อ-นามสกุล</th>
            <th scope="col" className="hidden px-4 py-3 font-medium md:table-cell">ตำแหน่ง</th>
            <th scope="col" className="hidden px-4 py-3 font-medium lg:table-cell">หน่วยงาน</th>
            <th scope="col" className="hidden px-4 py-3 font-medium xl:table-cell">ประเภท</th>
            <th scope="col" className="px-4 py-3 font-medium">สถานะ</th>
          </tr>
        </thead>
        <tbody className="divide-y divide-slate-100">
          {items.map((person) => (
            <tr key={person.id} className="hover:bg-slate-50">
              <th scope="row" className="px-4 py-3 font-normal">
                <span className="flex items-center gap-3">
                  <Avatar fullName={person.fullName} />
                  <span className="min-w-0">
                    <Link href={`/staff/${person.id}`} className="rounded font-medium text-blue-800 hover:underline">{person.fullName}</Link>
                    <span className="block text-sm text-slate-600" translate="no">{person.staffCode}</span>
                    <span className="block text-sm text-slate-600 md:hidden">{person.positionName}</span>
                    <span className="block text-sm text-slate-600 lg:hidden">{person.unitName}</span>
                  </span>
                </span>
              </th>
              <td className="hidden px-4 py-3 md:table-cell">{person.positionName ?? "-"}</td>
              <td className="hidden px-4 py-3 lg:table-cell">{person.unitName ?? "-"}</td>
              <td className="hidden px-4 py-3 xl:table-cell">{person.staffTypeName ?? "-"}</td>
              <td className="px-4 py-3"><StaffStatusBadge status={person.status} /></td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function StaffGrid({ items }: { items: StaffListItem[] }) {
  return (
    <ul className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
      {items.map((person) => (
        <li key={person.id}>
          <Link href={`/staff/${person.id}`} className="flex h-full gap-3 rounded-xl border border-slate-200 bg-white p-4 hover:border-blue-400">
            <Avatar fullName={person.fullName} />
            <span className="min-w-0 space-y-1">
              <span className="block font-medium text-blue-800">{person.fullName}</span>
              <span className="block text-sm">{person.positionName}</span>
              <span className="block text-sm text-slate-600">{person.unitName}</span>
              <StaffStatusBadge status={person.status} />
            </span>
          </Link>
        </li>
      ))}
    </ul>
  );
}
