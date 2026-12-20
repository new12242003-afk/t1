"use client";

import { useRouter } from "next/navigation";
import { useOptimistic, useState, useTransition, type ReactNode } from "react";
import { SearchIcon } from "@/components/ui/icons";
import { emptyStaffFilters, staffHref, type StaffFilters } from "@/features/staff/search-params";

type Option = { id: string; nameTh: string };
type Dimension = { typeId: string; label: string; value: string; options: Option[] };
type Props = {
  filters: StaffFilters;
  dimensions: Dimension[];
  staffTypes: Option[];
  professionalTypes: Option[];
  /** The result list. It stays on screen, dimmed, while the next one loads. */
  children: ReactNode;
};

const statusOptions: Option[] = [
  { id: "active", nameTh: "ปฏิบัติงาน" },
  { id: "inactive", nameTh: "ปิดใช้งาน" },
];

type FilterSelectProps = {
  name: string;
  label: string;
  value: string;
  options: Option[];
  onChange: (value: string) => void;
};

function FilterSelect({ name, label, value, options, onChange }: FilterSelectProps) {
  return (
    <label className="block min-w-0 text-sm text-slate-600">
      {label}
      <select
        name={name}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className="mt-1 block w-full truncate rounded-lg border border-slate-300 bg-white px-3 py-2 text-base text-slate-900 hover:border-slate-400"
      >
        <option value="">ทั้งหมด</option>
        {options.map((option) => (
          <option key={option.id} value={option.id}>{option.nameTh}</option>
        ))}
      </select>
    </label>
  );
}

export function StaffFilterPanel({ filters, dimensions, staffTypes, professionalTypes, children }: Props) {
  const router = useRouter();
  const [isPending, startTransition] = useTransition();
  const [shown, setShown] = useOptimistic({ filters, unitValues: dimensions.map((dimension) => dimension.value) });
  const [query, setQuery] = useState(filters.q);
  const [appliedQuery, setAppliedQuery] = useState(filters.q);

  // The URL is the source of truth: follow it when Back or a link changes the search.
  if (filters.q !== appliedQuery) {
    setAppliedQuery(filters.q);
    setQuery(filters.q);
  }

  const apply = (change: Partial<StaffFilters>, unitValues = shown.unitValues) => {
    const next = { ...shown.filters, ...change };
    startTransition(() => {
      setShown({ filters: next, unitValues });
      router.push(staffHref(next), { scroll: false });
    });
  };

  const chooseUnit = (index: number, value: string) => {
    // Clearing a level falls back to the level above it, and lower levels reset.
    const unitValues = shown.unitValues.map((current, i) => (i < index ? current : i === index ? value : ""));
    apply({ unitId: unitValues.findLast(Boolean) ?? "" }, unitValues);
  };

  const hasFilters = staffHref({ ...shown.filters, view: "table" }) !== "/staff";

  return (
    <>
      <form
        role="search"
        onSubmit={(event) => {
          event.preventDefault();
          apply({ q: query.trim() });
        }}
        className="mb-6 rounded-xl border border-slate-200 bg-white p-5"
      >
        <label htmlFor="staff-search" className="text-sm text-slate-600">ค้นหาด้วยชื่อ นามสกุล รหัสบุคลากร หรือตำแหน่ง</label>
        <div className="mt-1 flex gap-2">
          <input
            id="staff-search"
            type="search"
            name="q"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            maxLength={100}
            autoComplete="off"
            spellCheck={false}
            placeholder="เช่น น้ำทิพย์ หรือ EX00012…"
            className="min-w-0 flex-1 rounded-lg border border-slate-300 bg-white px-3 py-2 placeholder:text-slate-500 hover:border-slate-400"
          />
          <button type="submit" className="flex items-center gap-2 rounded-lg bg-blue-700 px-4 py-2 font-medium whitespace-nowrap text-white hover:bg-blue-800">
            <SearchIcon />
            ค้นหา
          </button>
        </div>
        <div className="mt-4 grid grid-cols-2 gap-3 lg:grid-cols-3">
          {dimensions.map((dimension, index) => (
            <FilterSelect
              key={dimension.typeId}
              name={`unit-${dimension.typeId}`}
              label={dimension.label}
              value={shown.unitValues[index] ?? ""}
              options={dimension.options}
              onChange={(value) => chooseUnit(index, value)}
            />
          ))}
          <FilterSelect name="staffTypeId" label="ประเภทบุคลากร" value={shown.filters.staffTypeId} options={staffTypes} onChange={(staffTypeId) => apply({ staffTypeId })} />
          <FilterSelect name="professionalTypeId" label="วิชาชีพ" value={shown.filters.professionalTypeId} options={professionalTypes} onChange={(professionalTypeId) => apply({ professionalTypeId })} />
          <FilterSelect name="status" label="สถานะ" value={shown.filters.status} options={statusOptions} onChange={(status) => apply({ status: status as StaffFilters["status"] })} />
        </div>
        {hasFilters ? (
          <button
            type="button"
            onClick={() => {
              setQuery("");
              apply({ ...emptyStaffFilters, view: shown.filters.view }, dimensions.map(() => ""));
            }}
            className="mt-4 rounded text-sm font-medium text-blue-700 hover:underline"
          >
            ล้างตัวกรองทั้งหมด
          </button>
        ) : null}
      </form>
      <div aria-busy={isPending} className={isPending ? "opacity-60" : undefined}>{children}</div>
    </>
  );
}
