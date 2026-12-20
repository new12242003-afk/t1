"use client";

import { useActionState } from "react";
import { changePassword, type PasswordState } from "@/features/auth/actions";
import { FormMessage, SubmitButton, TextField } from "@/components/ui/form";

export function PasswordForm() {
  const [state, action] = useActionState<PasswordState, FormData>(changePassword, { status: "idle", message: "" });
  return (
    <form action={action} className="max-w-sm space-y-4">
      <TextField label="รหัสผ่านปัจจุบัน" name="currentPassword" type="password" autoComplete="current-password" />
      <TextField label="รหัสผ่านใหม่ (อย่างน้อย 12 ตัวอักษร)" name="newPassword" type="password" autoComplete="new-password" minLength={12} maxLength={128} />
      <TextField label="พิมพ์รหัสผ่านใหม่อีกครั้ง" name="confirmPassword" type="password" autoComplete="new-password" minLength={12} maxLength={128} />
      {state.status === "idle" ? null : <FormMessage tone={state.status === "done" ? "success" : "error"}>{state.message}</FormMessage>}
      <SubmitButton pendingLabel="กำลังบันทึก…">เปลี่ยนรหัสผ่าน</SubmitButton>
    </form>
  );
}
