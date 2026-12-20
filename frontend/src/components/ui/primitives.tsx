import type { ReactNode } from "react";
import { AlertIcon, CheckIcon } from "@/components/ui/icons";
import { nameInitial } from "@/lib/format/thai";

export function PageHeader({ title, description }: { title: string; description?: string }) {
  return (
    <header className="mb-6">
      <h1 className="text-2xl font-semibold text-balance">{title}</h1>
      {description ? <p className="mt-1 text-slate-600">{description}</p> : null}
    </header>
  );
}

export function Card({ title, action, children }: { title?: string; action?: ReactNode; children: ReactNode }) {
  return (
    <section className="min-w-0 rounded-xl border border-slate-200 bg-white p-5">
      {title ? (
        <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
          <h2 className="text-lg font-semibold text-balance">{title}</h2>
          {action}
        </div>
      ) : null}
      {children}
    </section>
  );
}

export function StatCard({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-xl border border-slate-200 bg-white p-5">
      <dt className="text-sm text-slate-600">{label}</dt>
      <dd className="mt-1 text-3xl font-semibold">{value}</dd>
    </div>
  );
}

export function Avatar({ fullName }: { fullName: string }) {
  return (
    <span aria-hidden="true" className="flex size-10 shrink-0 items-center justify-center rounded-full bg-blue-100 font-semibold text-blue-800">
      {nameInitial(fullName)}
    </span>
  );
}

const tones = {
  good: "bg-green-50 text-green-800 ring-green-200",
  warning: "bg-amber-50 text-amber-900 ring-amber-300",
  critical: "bg-red-50 text-red-800 ring-red-200",
  neutral: "bg-slate-100 text-slate-700 ring-slate-200",
} as const;

export function Badge({ tone, children }: { tone: keyof typeof tones; children: ReactNode }) {
  return (
    <span className={`inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-sm whitespace-nowrap ring-1 ring-inset [&_svg]:size-3.5 ${tones[tone]}`}>
      {tone === "good" ? <CheckIcon /> : tone === "neutral" ? null : <AlertIcon />}
      {children}
    </span>
  );
}

export function StaffStatusBadge({ status }: { status: "active" | "inactive" }) {
  return status === "active" ? <Badge tone="good">ปฏิบัติงาน</Badge> : <Badge tone="neutral">ปิดใช้งาน</Badge>;
}

export function EmptyState({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="rounded-xl border border-dashed border-slate-300 bg-white px-6 py-12 text-center">
      <p className="text-lg font-semibold">{title}</p>
      <div className="mt-2 text-slate-600">{children}</div>
    </div>
  );
}

export function LoadingBlocks() {
  return (
    <div role="status" className="space-y-4">
      <span className="sr-only">กำลังโหลด…</span>
      <div className="h-24 rounded-xl bg-slate-200/70 motion-safe:animate-pulse" />
      <div className="h-96 rounded-xl bg-slate-200/70 motion-safe:animate-pulse" />
    </div>
  );
}
