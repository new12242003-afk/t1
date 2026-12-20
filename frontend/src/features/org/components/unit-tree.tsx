import Link from "next/link";
import { ChevronIcon } from "@/components/ui/icons";
import type { UnitNode } from "@/features/org/queries";
import { formatNumber } from "@/lib/format/thai";

export function UnitTree({ nodes, openLevels }: { nodes: UnitNode[]; openLevels: number }) {
  return (
    <ul className="space-y-1">
      {nodes.map((node) => (
        <li key={node.id}>
          {node.children.length > 0 ? (
            <details open={openLevels > 0}>
              <summary className="flex cursor-pointer list-none items-center gap-2 rounded-lg py-1.5 pr-2 hover:bg-slate-50 [&::-webkit-details-marker]:hidden">
                <span className="text-slate-500 transition-transform motion-reduce:transition-none [details[open]>summary>&]:rotate-90">
                  <ChevronIcon />
                </span>
                <UnitRow node={node} />
              </summary>
              <div className="ml-2.5 border-l border-slate-200 pl-4">
                <UnitTree nodes={node.children} openLevels={openLevels - 1} />
              </div>
            </details>
          ) : (
            <div className="flex items-center gap-2 rounded-lg py-1.5 pr-2 pl-7 hover:bg-slate-50">
              <UnitRow node={node} />
            </div>
          )}
        </li>
      ))}
    </ul>
  );
}

function UnitRow({ node }: { node: UnitNode }) {
  return (
    <>
      <span className="min-w-0 flex-1">
        <Link href={`/org/${node.id}`} className="rounded font-medium text-blue-800 hover:underline">{node.nameTh}</Link>
        <span className="ml-2 text-sm text-slate-600">{node.typeName}</span>
      </span>
      <span className="text-sm whitespace-nowrap text-slate-700 tabular-nums">{formatNumber(node.totalStaff)} คน</span>
    </>
  );
}
