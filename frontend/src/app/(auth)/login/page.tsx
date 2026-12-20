import type { Metadata } from "next";
import { Suspense } from "react";
import { SignInForm } from "@/features/auth/components/sign-in-form";

export const metadata: Metadata = { title: "เข้าสู่ระบบ" };

export default function LoginPage({ searchParams }: PageProps<"/login">) {
  return (
    <main className="flex min-h-dvh items-center justify-center p-4">
      <div className="w-full max-w-sm rounded-xl border border-slate-200 bg-white p-6">
        <h1 className="text-2xl font-semibold text-blue-800">ระบบข้อมูลบุคลากร</h1>
        <p className="mt-1 mb-6 text-slate-600">เข้าสู่ระบบด้วยบัญชีที่ผู้ดูแลระบบออกให้</p>
        <Suspense fallback={<SignInForm next="" />}>
          <SignInWithReturn searchParams={searchParams} />
        </Suspense>
      </div>
    </main>
  );
}

async function SignInWithReturn({ searchParams }: Pick<PageProps<"/login">, "searchParams">) {
  const { next } = await searchParams;
  return <SignInForm next={typeof next === "string" ? next : ""} />;
}
