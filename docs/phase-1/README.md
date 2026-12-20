# Phase 1: วิเคราะห์และออกแบบระบบ

> **สถานะ: ร่างรอผู้ใช้ตรวจและตอบคำถาม** · 2026-12-20
> Phase นี้ทำเฉพาะการออกแบบ ยังไม่ได้เขียนโค้ดของระบบตามข้อกำหนด v2 §8
> ข้อกำหนดฉบับหลักคือ [`../PROJECT_SPEC.md`](../PROJECT_SPEC.md) (v2) และฉบับเสริมคือ [`../PROJECT_SPEC_v1.md`](../PROJECT_SPEC_v1.md)

## เอกสารที่ส่งมอบ

| # | รายการตามข้อกำหนด v2 §8 | เอกสาร |
|---|---|---|
| — | วิเคราะห์ความต้องการ, เทียบ v1 กับ v2, การตัดสินเมื่อ Skill ขัดแย้ง, สมมติฐาน, คำถาม และรายการที่ต้องตรวจ | [00-analysis-and-assumptions.md](00-analysis-and-assumptions.md) |
| 1 | System Architecture | [01-system-architecture.md](01-system-architecture.md) |
| 2 | Database ER Diagram | [02-database-design.md §3](02-database-design.md) |
| 3 | Database Schema พร้อม Field และ Data Type | [02-database-design.md §4](02-database-design.md) |
| 4 | ความสัมพันธ์ระหว่างตาราง | [02-database-design.md §5](02-database-design.md) |
| 5 | Organization Hierarchy Design | [03-organization-hierarchy.md](03-organization-hierarchy.md) |
| 6 | RBAC Permission Matrix | [04-rbac-permission-matrix.md](04-rbac-permission-matrix.md) |
| 7 | API Endpoint Design | [05-api-endpoints.md](05-api-endpoints.md) |
| 8 | Project Folder Structure | [06-folder-structure.md](06-folder-structure.md) |
| 9 | Security Design | [07-security-design.md](07-security-design.md) |
| 10 | Development Roadmap | [08-development-roadmap.md](08-development-roadmap.md) |

## การตัดสินใจหลัก

1. **Browser คุยกับ Next.js เท่านั้น** Next.js เป็น BFF และไม่มี secret ส่วน Rust API อยู่บนเครือข่ายภายใน จึงไม่มี Public API
2. **Rust เป็นผู้ตัดสินด้านความปลอดภัย** ตรวจ session, permission และขอบเขตหน่วยงานทุก request ข้อมูลนอกขอบเขตตอบ 404
3. **ฐานข้อมูลป้องกันซ้ำอีกชั้น:** login role ไม่มีสิทธิ์ใดๆ จนกว่าจะ `SET LOCAL ROLE` (fail-closed), เปิด RLS และ FORCE ทุกตาราง และไม่ expose schema ผ่าน Supabase Data API
4. **Login จัดการใน Rust** (แนะนำใน Q-01): Argon2id, session ฝั่ง server ที่ยกเลิกได้ทันที และ TOTP MFA สำหรับผู้ดูแล
5. **ระดับหน่วยงานไม่ตายตัว:** `unit_types` แยกต่อโรงพยาบาล ใช้ `parent_unit_id` เป็นข้อมูลจริง และมี closure table ให้หา subtree และตรวจสิทธิ์ได้เร็ว
6. **ประวัติไม่เสียหาย:** `staff_assignments` อ้างถึงหน่วยด้วย ID ที่ไม่เปลี่ยน หน่วยงานลบไม่ได้ทำได้แค่ปิด และการย้ายหน่วยไม่แตะประวัติบุคลากร
7. **แบ่งข้อมูลเป็น 4 ระดับ (D1–D4):** ข้อมูลส่วนบุคคลแยกตาราง เลขบัตรเข้ารหัสในแอปพร้อม blind index และเงินเดือนแยกตาราง (Q-05)
8. **ค้นหาด้วย pg_trgm** บน `search_text` ที่ normalize แล้ว (ไม่ใช้ FTS เพราะภาษาไทยไม่เว้นวรรคระหว่างคำ) ร่วมกับ keyset pagination และ ICU collation สำหรับเรียงชื่อไทย
9. **PK เป็น UUIDv7** ส่วน log และ staging ใช้ bigint identity และ Audit แบ่ง partition รายเดือนตั้งแต่แรก
10. **Redis เปิดเมื่อจำเป็นเท่านั้น** และ cache เฉพาะข้อมูลที่ไม่ใช่ข้อมูลส่วนบุคคล ส่วน Cloudflare ทำหน้าที่ DNS, CDN และ Security พร้อม Tunnel และ Access

## สิ่งที่ต้องทำต่อ

1. **ตอบคำถามที่ต้องตอบก่อน Phase 2** ใน [00 §5](00-analysis-and-assumptions.md) ข้อที่สำคัญที่สุดคือ Q-01 (วิธี login), Q-04 (RBAC matrix), Q-05 (เงินเดือน) และ Q-09 (ที่ตั้งระบบและ PDPA)
2. อนุญาตให้ `git init` และติดตั้ง Rust toolchain, Docker Desktop และ Supabase CLI
3. อนุมัติ Phase 1 แล้วจึงเริ่ม Phase 2 ซึ่งขั้นแรกคือตรวจรายการ V-01 ถึง V-08 บนฐานข้อมูล dev
