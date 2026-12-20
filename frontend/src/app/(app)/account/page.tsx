import type { Metadata } from "next";
import { Card, PageHeader } from "@/components/ui/primitives";
import { PasswordForm } from "@/features/auth/components/password-form";

export const metadata: Metadata = { title: "บัญชีของฉัน" };

export default function AccountPage() {
  return (
    <>
      <PageHeader title="บัญชีของฉัน" />
      <Card title="เปลี่ยนรหัสผ่าน">
        <PasswordForm />
      </Card>
    </>
  );
}
