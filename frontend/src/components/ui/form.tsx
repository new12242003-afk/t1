"use client";

import { useId, type ComponentProps, type ReactNode } from "react";
import { useFormStatus } from "react-dom";

export const inputClass = "w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-slate-900 hover:border-slate-400";
export const primaryButtonClass = "rounded-lg bg-blue-700 px-4 py-2 font-medium text-white hover:bg-blue-800 disabled:bg-slate-400";
export const secondaryButtonClass = "rounded-lg border border-slate-300 bg-white px-4 py-2 font-medium text-slate-700 hover:border-slate-400 hover:text-slate-900";

export function TextField({ label, ...input }: { label: string; name: string } & Omit<ComponentProps<"input">, "id" | "className">) {
  const id = useId();
  return (
    <div>
      <label htmlFor={id} className="mb-1 block font-medium">{label}</label>
      <input id={id} required className={inputClass} {...input} />
    </div>
  );
}

export function SubmitButton({ pendingLabel, children }: { pendingLabel: string; children: ReactNode }) {
  const { pending } = useFormStatus();
  return (
    <button type="submit" disabled={pending} className={`${primaryButtonClass} w-full`}>
      {pending ? pendingLabel : children}
    </button>
  );
}

export function FormMessage({ tone, children }: { tone: "error" | "success"; children: ReactNode }) {
  const color = tone === "error" ? "border-red-200 bg-red-50 text-red-800" : "border-green-200 bg-green-50 text-green-800";
  return <p role={tone === "error" ? "alert" : "status"} className={`rounded-lg border px-3 py-2 ${color}`}>{children}</p>;
}
