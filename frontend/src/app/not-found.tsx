import Link from "next/link";

export default function NotFound() {
  return (
    <main className="mx-auto flex min-h-[60dvh] max-w-md flex-col items-start justify-center gap-4 p-6">
      <h1 className="text-2xl font-semibold">ไม่พบหน้าที่ต้องการ</h1>
      <p className="text-slate-600">ลิงก์อาจไม่ถูกต้อง หรือรายการนี้ไม่มีอยู่แล้ว</p>
      <Link href="/dashboard" className="rounded-lg bg-blue-700 px-4 py-2 font-medium text-white hover:bg-blue-800">
        กลับไปแดชบอร์ด
      </Link>
    </main>
  );
}
