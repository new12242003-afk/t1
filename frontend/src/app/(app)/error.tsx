"use client";

export default function ErrorPage({ reset }: { error: Error & { digest?: string }; reset: () => void }) {
  return (
    <div role="alert" className="rounded-xl border border-red-200 bg-white p-6">
      <h1 className="text-lg font-semibold">แสดงหน้านี้ไม่ได้</h1>
      <p className="mt-1 text-slate-600">ลองใหม่อีกครั้ง ถ้ายังไม่ได้ให้แจ้งผู้ดูแลระบบ</p>
      <button type="button" onClick={reset} className="mt-4 rounded-lg bg-blue-700 px-4 py-2 font-medium text-white hover:bg-blue-800">
        ลองใหม่
      </button>
    </div>
  );
}
