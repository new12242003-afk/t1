import Link from "next/link";
import { Suspense } from "react";
import { AccountPanel, HospitalName, PasswordReminder } from "@/components/layout/account-panel";
import { NavLinks, NavList } from "@/components/layout/nav-links";

export default function AppLayout({ children }: LayoutProps<"/">) {
  return (
    <div className="min-h-dvh md:grid md:grid-cols-[15rem_minmax(0,1fr)]">
      <a href="#main" className="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50 focus:rounded-lg focus:bg-white focus:px-4 focus:py-2">
        ข้ามไปเนื้อหาหลัก
      </a>
      <div className="flex flex-wrap items-center justify-between border-b border-slate-200 bg-white md:sticky md:top-0 md:h-dvh md:flex-col md:flex-nowrap md:items-stretch md:justify-start md:border-r md:border-b-0">
        <Link href="/dashboard" className="block px-5 pt-4 pb-3 md:py-6">
          <span className="block font-semibold text-blue-800">ระบบข้อมูลบุคลากร</span>
          <span className="block min-h-5 text-sm text-slate-600">
            <Suspense fallback={null}><HospitalName /></Suspense>
          </span>
        </Link>
        <nav aria-label="เมนูหลัก" className="order-last w-full overflow-x-auto px-2 pb-3 md:order-none md:px-3">
          <Suspense fallback={<NavList pathname="" />}>
            <NavLinks />
          </Suspense>
        </nav>
        <div className="max-w-1/2 min-w-0 px-3 md:mt-auto md:max-w-none md:border-t md:border-slate-200 md:py-3">
          <Suspense fallback={null}><AccountPanel /></Suspense>
        </div>
      </div>
      <div className="min-w-0">
        <Suspense fallback={null}><PasswordReminder /></Suspense>
        <main id="main" className="mx-auto max-w-6xl p-4 md:p-8">{children}</main>
      </div>
    </div>
  );
}
