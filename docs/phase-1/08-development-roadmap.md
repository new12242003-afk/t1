# 08 — Development Roadmap

> Phase 1 · ร่างเพื่อให้ผู้ใช้ตรวจ · 2026-12-20 · ส่งมอบข้อ 10

## 1. กติกา

- **เริ่ม Phase ใหม่ได้ก็ต่อเมื่อผู้ใช้ตรวจและอนุมัติผลของ Phase ก่อนหน้าแล้ว** (v1 §12 ห้ามทำทุก Phase พร้อมกัน)
- **เมื่อจบแต่ละ Phase** ต้องมีผลส่งมอบใน `docs/phase-N/` ผ่านเกณฑ์ที่ตรวจได้ และรายงานตาม CLAUDE.md §9
- **ก่อนลงมือทุก Phase** ต้องอ่าน Skill ที่ระบุให้ครบ (CLAUDE.md §3) และตรวจเวอร์ชันของ library ก่อนใช้
- ไม่มีการประเมินเวลา เพราะยังไม่ทราบขนาดทีม ถ้าต้องการให้แจ้งจำนวนคนและเวลาที่มี

## 2. สิ่งที่ต้องมีก่อนเริ่ม Phase 2

| รายการ | สถานะ |
|---|---|
| คำตอบ Q-01, Q-02, Q-03, Q-04, Q-05, Q-07, Q-09, Q-14, Q-15 และ Q-18 (คำถามที่ระบุว่าต้องตอบก่อน Phase 2 ใน [00 §5](00-analysis-and-assumptions.md)) | รอผู้ใช้ |
| `git init` ที่ `C:\work` | รออนุญาต |
| ติดตั้ง Rust toolchain (rustup), Docker Desktop และ Supabase CLI | ยังไม่มีในเครื่อง ตอนนี้มีแค่ Node 24, npm และ git |
| โปรเจกต์ Supabase สำหรับ dev หรือ Supabase local | รอผู้ใช้ |

## 3. แผนแต่ละ Phase

| Phase | เป้าหมาย | ผลส่งมอบหลัก | Skill ที่ต้องอ่าน | เกณฑ์ผ่าน |
|---|---|---|---|---|
| **2** ออกแบบ Schema ขั้นสุดท้ายและ ER Diagram | ปิดรายการที่ต้องตรวจและปรับ schema ตามคำตอบของผู้ใช้ | ตรวจ V-01 ถึง V-08 บนฐานข้อมูล dev (`show_trgm` ภาษาไทย, ICU collation, `uuidv7`, pooler, role), data dictionary ฉบับสุดท้าย, ตารางเทียบ RLS policy กับ permission, แผน index และ ERD ฉบับสุดท้าย | `supabase`, `supabase-postgres-best-practices` | ผู้ใช้อนุมัติ schema และทุกรายการ V ถูกปิดหรือมีแผนรองรับ |
| **3** Database Migration | สร้างฐานข้อมูลจริงที่สร้างซ้ำได้ | migrations (ตาราง, constraint, index, trigger ของ updated_at, closure, search_text, current_* และ audit), RLS กับ role, permission และ role ในตัว, generator ข้อมูลสมมติ 20k และ 100k คน, pgTAP test และ `docs/phase-3/query-plans.md` | `supabase`, `supabase-postgres-best-practices` | `supabase db reset` จากศูนย์ผ่าน, pgTAP ผ่านทั้งหมดรวม T-11 และ T-12, query หลักใช้ index ที่ตั้งใจ และได้ตามเป้า NFR-01 |
| **4** Rust + Axum API | สร้าง API แกนกลางพร้อมระบบความปลอดภัย | workspace, config, error model, **login, session และ MFA, policy ตรวจสิทธิ์และขอบเขต**, endpoint ของ org, ข้อมูลหลัก, staff, assignments, คุณวุฒิ, dashboard และไฟล์, OpenAPI, CI ฝั่ง backend | `rust-best-practices`, `rust-review` และเอกสาร Axum, Tokio, SQLx ตามเวอร์ชันใน `Cargo.toml` | `cargo fmt`, `clippy -D warnings` และ `test` ผ่าน, test ของ authorization matrix ผ่าน และแก้ทุกข้อจากรายงาน `rust-review` |
| **5** Next.js Frontend | สร้าง UI หลัก | design tokens (Blue/White/Slate, ฟอนต์ไทย), layout ที่มี Sidebar และ Top nav, หน้า login, Dashboard, รายชื่อแบบ Grid และ Table พร้อมค้นหา กรอง และแบ่งหน้า, หน้าโปรไฟล์, ต้นไม้หน่วยงาน, Loading, Empty และ Error state | `react-best-practices`, `composition-patterns`, `web-design-guidelines`, `next-dev-loop` | typecheck, lint และ test ผ่าน, ตรวจ a11y (WCAG 2.2 AA), ใช้ได้ที่จอกว้าง 360 px และยืนยันใน `next dev` ว่าทำงานจริง |
| **6** ระบบ Admin และ Authentication | สร้างหน้าจอผู้ดูแลระบบ | จัดการผู้ใช้และมอบบทบาทพร้อมขอบเขต, form เพิ่มและแก้ไขบุคลากร, การย้ายหน่วยงาน, คุณวุฒิ, เอกสาร, รูป, ข้อมูลหลัก, จัดการโครงสร้างหน่วยงาน, หน้าบัญชีของตัวเอง (MFA, session) และหน้าดู Audit | เหมือน Phase 4–5 | ทุกบทบาททำงานตาม matrix ทั้งฝั่ง UI และ API และ e2e test ของ flow หลักผ่าน |
| **7** Import / Export | นำเข้าและส่งออกข้อมูลตามข้อกำหนด | ไฟล์แม่แบบ, ครบ 10 ขั้นตอนนำเข้า, ตรวจ encoding Windows-874, แปลงปีพ.ศ., ตรวจข้อมูลซ้ำ, รายงานข้อผิดพลาด, Export ที่ตรวจสิทธิ์รายฟิลด์และกัน formula injection | `rust-best-practices`, `supabase-postgres-best-practices` (`data-batch-inserts`, `lock-skip-locked`) | ทดสอบด้วยไฟล์สมมติที่มีข้อผิดพลาดทุกประเภทได้ผลตามคาด, fuzz test ของ importer ไม่ crash และทุก Export ถูกบันทึก audit |
| **8** Search และ Performance | ทำให้ได้ตามเป้า NFR-01 | ปรับ trigram, ICU และ index, วัดด้วย EXPLAIN ANALYZE ที่ 20k และ 100k, เปิด Redis ถ้าวัดแล้วคุ้ม (ใช้เอกสารทางการของ Redis เพราะไม่มี skill), ปรับรูปและ Core Web Vitals | `supabase-postgres-best-practices`, `next-performance`, `next-bundle-optimizer`, `web-perf` | p95 ได้ตามเป้า มีรายงานผลวัดก่อนและหลังปรับ |
| **9** ทดสอบ Security และ Integration | ยืนยันความปลอดภัยก่อนใช้งานจริง | checklist ASVS L2, test ของสิทธิ์และ RLS, `rust-review` ทั้ง codebase, dependency audit, ทดสอบการอัปโหลด, ทดสอบเจาะระบบด้วยมือ และตรวจ PDPA กับ DPO | `rust-review`, `web-design-guidelines` | ไม่มีปัญหาระดับ Critical หรือ High ค้างอยู่ |
| **10** เตรียม Deployment | นำระบบขึ้นใช้งาน | Cloudflare (DNS, TLS Full strict, WAF, rate limit, Tunnel, Access), hosting ตาม Q-09, CI/CD, secret store, backup พร้อมซ้อมกู้คืน, monitoring, runbook และ UAT ด้วยข้อมูลสมมติ | `cloudflare`, `cf-cli`, `cloudflare-one`, `turnstile-spin`, `web-perf` | ผ่าน go-live checklist, ซ้อมกู้คืนสำเร็จ และผู้ใช้อนุมัติ |

### หมายเหตุเรื่องลำดับ Phase

ข้อกำหนดวาง "Admin และ Authentication" ไว้ที่ Phase 6 แต่ v2 §5 กำหนดให้**ทุก API ตรวจ Authentication และ Authorization** ตั้งแต่ endpoint แรก ดังนั้น
- **Phase 4** ทำแกนของ login, session และการตรวจสิทธิ์ เพื่อไม่ให้มี endpoint ที่ไม่ได้ป้องกันอยู่แม้แต่ช่วงเดียว
- **Phase 6** ทำหน้าจอจัดการผู้ใช้และสิทธิ์ ตามลำดับเดิมของข้อกำหนด

## 4. คำถามที่ต้องตอบก่อนเริ่มแต่ละ Phase

| ก่อน Phase | คำถาม |
|---|---|
| 2 | Q-01, Q-02, Q-03, Q-04, Q-05, Q-07, Q-09, Q-14, Q-15, Q-18 |
| 3 | Q-13 |
| 4 | Q-06, Q-10, Q-12 |
| 5 | Q-08 |
| 6 | Q-17 |
| 7 | Q-11, Q-16, Q-20 |
| 10 | Q-19 |

## 5. ความเสี่ยงของแผน

| ความเสี่ยง | การรับมือ |
|---|---|
| คำตอบ Q-01 (วิธี login) หรือ Q-09 (ที่ตั้งระบบ) เปลี่ยนภายหลัง | ทั้งสองข้อกระทบ schema ของ users และ sessions และสถาปัตยกรรม จึงต้องตอบก่อน Phase 2 |
| ผล V-03 พบว่า Thai trigram ใช้งานได้ไม่ดี | มีแผนสำรองตามลำดับใน [02 §6.5](02-database-design.md) และวัดผลตั้งแต่ Phase 3 ไม่รอจนถึง Phase 8 |
| ขอบเขตงานขยายเพิ่ม เช่น ระบบแจ้งเตือนหรือ SSO | บันทึกเป็น ADR แล้วจัดไว้ Phase ถัดไป ไม่แทรกกลาง Phase |
| ยังไม่ได้ติดตั้งเครื่องมือพัฒนา | ติดตั้งให้ครบก่อน Phase 2 (§2) |
