import Link from "next/link";
import { EmptyState } from "@/components/ui/primitives";

export default function RecordNotFound() {
  return (
    <EmptyState title="ไม่พบรายการนี้">
      ลิงก์อาจไม่ถูกต้อง{" "}
      <Link href="/staff" className="rounded text-blue-700 hover:underline">ดูรายชื่อบุคลากรทั้งหมด</Link>
    </EmptyState>
  );
}
