import Link from "next/link";
import { formatNumber, formatPercent } from "@/lib/format/thai";

export type BarRow = { id: string; label: string; value: number; href: string };

/** Ranked horizontal bars in one hue. Every row links to the people it counts. */
export function BarList({ rows, total, caption }: { rows: BarRow[]; total: number; caption: string }) {
  const max = rows.reduce((highest, row) => Math.max(highest, row.value), 1);
  return (
    <>
      <ul className="space-y-1">
        {rows.map((row) => (
          <li key={row.id}>
            <Link
              href={row.href}
              aria-label={`${row.label} ${formatNumber(row.value)} คน คิดเป็น ${formatPercent(row.value / total)}`}
              className="group relative grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1 rounded-lg px-2 py-1.5 hover:bg-slate-50 sm:grid-cols-[min(45%,17rem)_minmax(0,1fr)_2.5rem]"
            >
              <span className="text-sm text-slate-700 group-hover:text-slate-900">{row.label}</span>
              <span className="order-last col-span-2 h-3 sm:order-none sm:col-span-1">
                <span
                  className="block h-full rounded-r bg-chart group-hover:brightness-110"
                  style={{ width: `${(row.value / max) * 100}%` }}
                />
              </span>
              <span className="text-right text-sm font-medium tabular-nums">{formatNumber(row.value)}</span>
              <span className="pointer-events-none absolute right-12 bottom-full z-10 hidden rounded-md bg-slate-900 px-2.5 py-1 text-sm whitespace-nowrap text-white group-hover:block group-focus-visible:block">
                <strong className="font-semibold">{formatPercent(row.value / total)}</strong> ของผู้ปฏิบัติงาน
              </span>
            </Link>
          </li>
        ))}
      </ul>
      <details className="mt-4 text-sm">
        <summary className="w-fit cursor-pointer rounded text-blue-700 hover:underline">ดูเป็นตาราง</summary>
        <table className="mt-3 w-full">
          <caption className="sr-only">{caption}</caption>
          <thead className="text-left text-slate-600">
            <tr>
              <th scope="col" className="py-1 font-medium">รายการ</th>
              <th scope="col" className="py-1 text-right font-medium">คน</th>
              <th scope="col" className="py-1 text-right font-medium">สัดส่วน</th>
            </tr>
          </thead>
          <tbody className="tabular-nums">
            {rows.map((row) => (
              <tr key={row.id} className="border-t border-slate-100">
                <th scope="row" className="py-1.5 text-left font-normal">{row.label}</th>
                <td className="py-1.5 text-right">{formatNumber(row.value)}</td>
                <td className="py-1.5 pl-4 text-right">{formatPercent(row.value / total)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </details>
    </>
  );
}
