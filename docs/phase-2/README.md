# Phase 2: ออกแบบ Schema ขั้นสุดท้าย

> **สถานะ: รอผู้ใช้ตรวจและอนุมัติ** · 2026-12-20 · ยังไม่มี migration หรือโค้ดของระบบ (เริ่มใน Phase 3)

| ผลส่งมอบ | เอกสาร |
|---|---|
| Schema 27 ตาราง, ER Diagram, ความสัมพันธ์ และแผน index | [01-schema.md](01-schema.md) |
| DB role, RLS และตารางเทียบ policy กับ permission | [02-rls-and-privileges.md](02-rls-and-privileges.md) |
| ผลตรวจ V-01 ถึง V-08 | [03-verification-results.md](03-verification-results.md) |
| ชุดทดสอบที่รันซ้ำได้ | [verification/](verification/) |

## คำตอบที่ใช้ออกแบบ

ผู้ใช้อนุมัติ Phase 1 ตามค่าแนะนำของ Q-01, Q-02, Q-03, Q-04, Q-05, Q-07, Q-14, Q-15 และ Q-18 เมื่อ 2026-12-20 ส่วน Q-09 (ที่ตั้งระบบจริง) รอ DPO ระหว่างพัฒนาใช้ฐานข้อมูลในเครื่องกับข้อมูลสมมติเท่านั้น

## เรื่องที่ต้องยืนยันก่อน Phase 3

1. **บทบาท `BREAK_GLASS`** ([02 §4](02-rls-and-privileges.md)): Super Admin เปิดดูเลขบัตรเต็มได้ครั้งละไม่เกิน 1 ชั่วโมงพร้อมเหตุผล
2. **HR Admin รีเซ็ตบัญชีของ HR Admin คนอื่นและ Super Admin ไม่ได้** ต้องให้ Super Admin ทำ
3. **Q-13:** เก็บ Audit Log อย่างน้อย 2 ปี และไฟล์ Import 7 วัน

## เครื่องมือพัฒนา

| เครื่องมือ | สถานะ |
|---|---|
| Docker Desktop, Supabase CLI 3.7.0 (npm, pin ใน `package.json`), Rust 1.100.1 | ติดตั้งแล้ว |
| Visual Studio / C++ Build Tools | **ไม่ใช้** ตามคำสั่งผู้ใช้ Rust target `msvc` จึง link บน Windows ไม่ได้ เสนอให้ build ใน Docker (Linux) ยืนยันตอนเริ่ม Phase 4 |

Supabase CLI เปิด port 54322 บนทุก network interface ด้วยรหัสผ่านเริ่มต้น จึงต้องใช้ข้อมูลสมมติเท่านั้น และรัน `npx supabase stop` เมื่อเลิกใช้
