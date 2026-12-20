"use client";

import { useActionState } from "react";
import { signIn } from "@/features/auth/actions";
import { FormMessage, SubmitButton, TextField } from "@/components/ui/form";

export function SignInForm({ next }: { next: string }) {
  const [state, action] = useActionState(signIn, { error: "", username: "" });
  return (
    <form action={action} className="space-y-4">
      <input type="hidden" name="next" value={next} />
      <TextField label="ชื่อผู้ใช้" name="username" autoComplete="username" defaultValue={state.username} autoCapitalize="none" spellCheck={false} />
      <TextField label="รหัสผ่าน" name="password" type="password" autoComplete="current-password" />
      {state.error ? <FormMessage tone="error">{state.error}</FormMessage> : null}
      <SubmitButton pendingLabel="กำลังเข้าสู่ระบบ…">เข้าสู่ระบบ</SubmitButton>
    </form>
  );
}
