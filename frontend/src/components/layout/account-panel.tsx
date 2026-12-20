import Link from "next/link";
import { signOut } from "@/features/auth/actions";
import { getSession } from "@/features/auth/session";

export async function HospitalName() {
  return (await getSession()).hospital.nameTh;
}

export async function AccountPanel() {
  const { displayName } = await getSession();
  return (
    <div className="flex items-center gap-3 md:flex-col md:items-stretch md:gap-2">
      <Link href="/account" className="min-w-0 truncate rounded-lg px-2 py-1.5 text-sm font-medium text-slate-700 hover:bg-slate-100 hover:text-slate-900">
        {displayName}
      </Link>
      <form action={signOut}>
        <button type="submit" className="w-full rounded-lg px-2 py-1.5 text-left text-sm whitespace-nowrap text-slate-600 hover:bg-slate-100 hover:text-slate-900">ออกจากระบบ</button>
      </form>
    </div>
  );
}

export async function PasswordReminder() {
  const { mustChangePassword } = await getSession();
  if (!mustChangePassword) return null;
  return (
    <p className="border-b border-amber-200 bg-amber-50 px-4 py-2 text-sm text-amber-900 md:px-8">
      รหัสผ่านของบัญชีนี้ยังไม่ปลอดภัยพอ{" "}
      <Link href="/account" className="rounded font-semibold underline">เปลี่ยนรหัสผ่าน</Link> ก่อนใส่ข้อมูลจริง
    </p>
  );
}
