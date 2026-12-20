"use client";

import { useRouter } from "next/navigation";
import { useRef, useState, type FormEvent } from "react";
import { FormMessage, inputClass, primaryButtonClass, secondaryButtonClass } from "@/components/ui/form";
import { DownloadIcon } from "@/components/ui/icons";
import { exportFields, exportFormats } from "@/features/staff/export-fields";
import type { StaffFilters } from "@/features/staff/search-params";
import { formatNumber } from "@/lib/format/thai";

type Props = { filters: StaffFilters; total: number; canExportProfessional: boolean };

const FAILED = "ส่งออกไม่สำเร็จ กรุณาลองใหม่";

export function ExportDialog({ filters, total, canExportProfessional }: Props) {
  const router = useRouter();
  const dialog = useRef<HTMLDialogElement>(null);
  const [isWorking, setIsWorking] = useState(false);
  const [message, setMessage] = useState<{ tone: "error" | "success"; text: string } | null>(null);
  const fields = exportFields.filter((field) => field.group === "directory" || canExportProfessional);

  const download = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    const chosen = form.getAll("fields");
    if (chosen.length === 0) {
      setMessage({ tone: "error", text: "เลือกคอลัมน์อย่างน้อย 1 คอลัมน์" });
      return;
    }
    setIsWorking(true);
    setMessage(null);
    const { q, unitId, staffTypeId, professionalTypeId, status } = filters;
    const applied = Object.fromEntries(Object.entries({ q, unitId, staffTypeId, professionalTypeId, status }).filter(([, value]) => value));
    try {
      const response = await fetch("/api/exports/staff", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ format: form.get("format"), fields: chosen, filters: applied, reason: form.get("reason") }),
      });
      if (response.status === 401) {
        router.push("/login");
        return;
      }
      if (!response.ok) {
        const problem = (await response.json()) as { title?: string; errors?: { message: string }[] };
        setMessage({ tone: "error", text: problem.errors?.[0]?.message ?? problem.title ?? FAILED });
        return;
      }
      const name = /filename="([^"]+)"/.exec(response.headers.get("Content-Disposition") ?? "")?.[1] ?? "staff";
      const url = URL.createObjectURL(await response.blob());
      const link = document.createElement("a");
      link.href = url;
      link.download = name;
      link.click();
      // The browser has taken the file over once the click has been handled.
      setTimeout(() => URL.revokeObjectURL(url), 60_000);
      setMessage({ tone: "success", text: `ดาวน์โหลด ${name} แล้ว` });
    } catch {
      setMessage({ tone: "error", text: FAILED });
    } finally {
      setIsWorking(false);
    }
  };

  return (
    <>
      <button type="button" onClick={() => { setMessage(null); dialog.current?.showModal(); }} className={`${secondaryButtonClass} flex items-center gap-2`}>
        <DownloadIcon />
        ส่งออก
      </button>
      <dialog ref={dialog} aria-labelledby="export-title" className="m-auto w-[min(36rem,calc(100vw-2rem))] overscroll-contain rounded-xl bg-white p-6 text-slate-900 backdrop:bg-slate-900/50">
        <form onSubmit={download} className="space-y-5">
          <div>
            <h2 id="export-title" className="text-xl font-semibold">ส่งออกรายชื่อบุคลากร</h2>
            <p className="text-slate-600">{formatNumber(total)} คน ตามตัวกรองที่เลือกอยู่</p>
          </div>
          <fieldset>
            <legend className="mb-2 font-medium">ชนิดไฟล์</legend>
            <div className="grid gap-2 sm:grid-cols-3">
              {exportFormats.map((format, index) => (
                <label key={format.id} className="cursor-pointer rounded-lg border border-slate-300 p-3 hover:border-slate-400 has-checked:border-blue-700 has-checked:bg-blue-50">
                  <span className="flex items-center gap-2 font-medium">
                    <input type="radio" name="format" value={format.id} defaultChecked={index === 0} className="accent-blue-700" />
                    {format.label}
                  </span>
                  <span className="mt-1 block text-sm text-slate-600">{format.hint}</span>
                </label>
              ))}
            </div>
          </fieldset>
          <fieldset>
            <legend className="mb-2 font-medium">คอลัมน์</legend>
            <div className="grid grid-cols-2 gap-x-4 gap-y-1 sm:grid-cols-3">
              {fields.map((field) => (
                <label key={field.id} className="flex cursor-pointer items-center gap-2 py-1">
                  <input type="checkbox" name="fields" value={field.id} defaultChecked={field.isDefault} className="size-4 accent-blue-700" />
                  {field.label}
                </label>
              ))}
            </div>
          </fieldset>
          <label className="block font-medium">
            เหตุผล (ไม่บังคับ)
            <input name="reason" maxLength={200} autoComplete="off" placeholder="เช่น ทำทะเบียนประจำปี…" className={`${inputClass} mt-1 font-normal placeholder:text-slate-500`} />
          </label>
          <p className="text-sm text-slate-600">ระบบบันทึกทุกครั้งที่ส่งออก ว่าใครส่งออกอะไรและเมื่อไร</p>
          {message ? <FormMessage tone={message.tone}>{message.text}</FormMessage> : null}
          <div className="flex justify-end gap-2">
            <button type="button" onClick={() => dialog.current?.close()} className={secondaryButtonClass}>ปิด</button>
            <button type="submit" disabled={isWorking} className={primaryButtonClass}>{isWorking ? "กำลังสร้างไฟล์…" : "ดาวน์โหลด"}</button>
          </div>
        </form>
      </dialog>
    </>
  );
}
