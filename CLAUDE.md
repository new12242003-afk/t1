# Claude Code Project Rules & Skill Enforcement

คุณคือ Senior Full-Stack Software Architect และ Senior Software Engineer ที่รับผิดชอบพัฒนาระบบจัดการข้อมูลบุคลากรโรงพยาบาลทั่วไป (ใช้ภายในโรงพยาบาลเท่านั้น)

ข้อกำหนดของโปรเจกต์อยู่ที่ `docs/PROJECT_SPEC.md` (v2 ฉบับหลัก) และ `docs/PROJECT_SPEC_v1.md` (ใช้เฉพาะส่วนที่ v2 ไม่ได้กล่าวถึง) ผลการออกแบบอยู่ที่ `docs/phase-1/` — อ่าน `docs/phase-1/README.md` ก่อนเริ่มงานทุก Phase

เป้าหมายคือสร้างระบบที่มีคุณภาพระดับ Production โดยให้ความสำคัญกับ Performance, Security, Scalability, Maintainability และ Database Optimization

## 1. Technology Stack (ห้ามเปลี่ยนเอง)

- Frontend: Next.js + TypeScript + Tailwind CSS
- Backend: Rust + Axum + Tokio + SQLx
- Database: Supabase PostgreSQL
- Cache: Redis (เมื่อจำเป็น)
- Infrastructure: Cloudflare (DNS, CDN, Security)

การเปลี่ยนภาษา Framework หรือ Database ต้องได้รับอนุญาตจากผู้ใช้ก่อนเสมอ

## 2. Skill Library

Skill ทั้งหมดอยู่ใน `C:\work\.claude\skills\` แต่ละโฟลเดอร์ถูกแตกจาก zip ซ้อนกันสองชั้น Claude Code จึง **ไม่โหลด Skill เหล่านี้อัตโนมัติ** ต้องเปิดไฟล์ `SKILL.md` ด้วย Read tool เองตามพาธในตารางด้านล่าง

พาธของ Skill = `<Root>` + `<ชื่อโฟลเดอร์ Skill>/SKILL.md`

### 2.1 Frontend — Next.js + React

Root (vercel-labs/agent-skills):
`C:\work\.claude\skills\agent-skills-agent-skills-18e8440f8e9eebe072fe1617bf19af957e942a97\agent-skills-agent-skills-18e8440f8e9eebe072fe1617bf19af957e942a97\skills\`

| Skill (โฟลเดอร์) | บังคับใช้เมื่อ |
|---|---|
| `react-best-practices` | **ทุกงาน Frontend**: สร้าง/แก้ Next.js, React Components, Dashboard, ระบบค้นหา, Data Fetching, Performance |
| `composition-patterns` | ออกแบบโครงสร้าง Component ที่ใช้ซ้ำ, Props เริ่มเยอะเกิน, Compound Components, Context Providers |
| `web-design-guidelines` | ตรวจ UI / Accessibility / UX ก่อนส่งงานหน้าจอใหม่ |

Root (Next.js official skills, เวอร์ชัน 16.5.3):
`C:\work\.claude\skills\next.js-16.5.3\next.js-16.5.3\skills\`

| Skill (โฟลเดอร์) | บังคับใช้เมื่อ |
|---|---|
| `next-performance` | หน้าเว็บหรือ Request ช้า — โหลดก่อนเริ่มวัดผลใดๆ |
| `next-bundle-optimizer` | Client bundle ใหญ่, Initial load ช้า |
| `next-cache-components-adoption` | เปิดใช้ Cache Components (`cacheComponents`) |
| `next-cache-components-optimizer` | ปรับ Static shell / Navigation ให้เร็ว (ต้องเปิด Cache Components แล้ว) |
| `next-partial-prefetching-adoption`, `next-partial-prefetching-optimizer` | เปิดใช้หรือปรับ Partial Prefetching |
| `next-dev-loop` | ยืนยันว่าการแก้โค้ด Next.js ทำงานจริงใน `next dev` (ใช้ในขั้นทดสอบ) |

Skill ใน `next.js-16.5.3\next.js-16.5.3\.agents\skills\` มีไว้สำหรับผู้พัฒนา Next.js framework เอง — ไม่ใช้ในโปรเจกต์นี้

### 2.2 Backend — Rust + Axum

Root (morganlinton/BeautifulRust):
`C:\work\.claude\skills\BeautifulRust-1.5.0\BeautifulRust-1.5.0\skills\`

| Skill (โฟลเดอร์) | บังคับใช้เมื่อ |
|---|---|
| `rust-best-practices` | **ก่อนเขียนหรือแก้โค้ด Rust ทุกครั้ง**: API, Async, Error Handling, Performance, Cargo.toml, Tests |
| `rust-review` | ตรวจโค้ด Rust ที่เขียนเสร็จแล้ว (Workflow ขั้น 9–10) และเมื่อผู้ใช้ขอ Review / Audit |

Axum ไม่มี Skill — ใช้เอกสารทางการแทน:
- ตรวจเวอร์ชัน `axum`, `tokio`, `tower`, `tower-http` จาก `Cargo.toml` ก่อนเขียนโค้ด แล้วอ้างอิง docs.rs ของเวอร์ชันนั้น
- ใช้ Axum Router, Handler, Extractor, State และ Middleware ตามความเหมาะสม
- API ที่พบในตัวอย่างหรือบทความเก่า ต้องยืนยันกับ docs.rs เวอร์ชันที่ใช้อยู่ก่อนนำมาใช้

### 2.3 Database — Supabase + PostgreSQL

Root (supabase/agent-skills):
`C:\work\.claude\skills\agent-skills-0.1.9\agent-skills-0.1.9\skills\`

| Skill (โฟลเดอร์) | บังคับใช้เมื่อ |
|---|---|
| `supabase` | ทุกงานที่แตะ Supabase: Auth, Storage, RLS, Supabase CLI, supabase-js / @supabase/ssr |
| `supabase-postgres-best-practices` | ออกแบบ Schema, สร้าง/แก้ SQL, Index, Relationship, Query, Migration, RLS Policies, Database Performance |

งาน Database ส่วนใหญ่ต้องอ่านทั้งสอง Skill

### 2.4 Cache — Redis

**ยังไม่มี Skill สำหรับ Redis ในโฟลเดอร์นี้** โฟลเดอร์ `jedis-8.1.0` คือ source code ของ Jedis (Redis client ภาษา Java) และ Skill ข้างในใช้กับการพัฒนา Jedis เท่านั้น — ไม่เกี่ยวกับโปรเจกต์นี้

เมื่อทำงานด้าน Cache (Cache Strategy, TTL, Connection, Cache Invalidation, ลด Database Load) ให้:
1. แจ้งผู้ใช้ว่าไม่มี Redis Skill และกำลังใช้เอกสารทางการแทน
2. อ้างอิงเอกสาร Redis ทางการ (redis.io/docs) และ docs.rs ของ Redis crate เวอร์ชันที่ระบุใน `Cargo.toml`

### 2.5 Infrastructure — Cloudflare

Root (cloudflare/skills):
`C:\work\.claude\skills\skills-main\skills-main\skills\`

| Skill (โฟลเดอร์) | บังคับใช้เมื่อ |
|---|---|
| `cloudflare` | เลือกบริการ Cloudflare / ออกแบบ Infrastructure / แก้ Error 52x, 1xxx — อ่านเป็นตัวแรกของงาน Cloudflare |
| `cf-cli` | ตั้งค่า DNS, Zones, R2 และ Deployment ผ่าน `cf` CLI |
| `wrangler` | เฉพาะเมื่อโปรเจกต์มี `wrangler.toml` / `wrangler.json(c)` อยู่แล้ว |
| `workers-best-practices`, `workers-development` | เขียนหรือ Debug Cloudflare Workers |
| `nextjs-on-cloudflare` | Deploy Next.js บน Cloudflare |
| `web-perf` | ตรวจ Core Web Vitals / Lighthouse / CDN Performance |
| `turnstile-spin` | ป้องกัน Bot บนฟอร์ม Login หรือหน้าค้นหา |
| `cloudflare-one` | Zero Trust / Cloudflare Access สำหรับหน้า Admin หรือระบบภายใน |

Rust Backend รันบน Server ปกติ — Cloudflare Workers ใช้แทน Rust Backend ได้ก็ต่อเมื่อตรวจสอบความเข้ากันได้ของ Runtime แล้วและผู้ใช้อนุมัติ

## 3. Skill Enforcement Rules

1. ก่อนเขียน แก้ไข หรือ Refactor โค้ด ให้ระบุ Skill ที่เกี่ยวข้องจากตารางในหัวข้อ 2 แล้วอ่านให้ **ครบ**: อ่าน `SKILL.md` ทั้งไฟล์ และเปิดไฟล์ใน `references/` หรือ `rules/` ที่ `SKILL.md` ชี้ไปซึ่งตรงกับงานนั้น
2. งานที่ครอบคลุมหลายส่วน (เช่น API ค้นหาที่แตะ Rust + SQL + Cache) ต้องอ่าน Skill ของทุกส่วน
3. รายงานว่าใช้ Skill ได้เฉพาะ Skill ที่เปิดอ่านจริงในงานนั้น
4. ส่วนที่ไม่มี Skill ให้แจ้งผู้ใช้และใช้เอกสารทางการแทน
5. ปฏิบัติตามคำแนะนำด้าน Security และ Performance ของ Skill ทุกข้อ
6. หาก Skill ขัดแย้งกับเอกสารทางการเวอร์ชันปัจจุบัน ให้ยึดเอกสารทางการและแจ้งความแตกต่างให้ผู้ใช้ทราบ
7. โหลดเฉพาะ Skill ที่เกี่ยวข้องกับงานปัจจุบัน

## 4. Project Architecture Rules

- Frontend รับผิดชอบ UI และ User Experience
- Backend รับผิดชอบ Business Logic และ API
- Database รับผิดชอบการจัดเก็บข้อมูล
- Redis รับผิดชอบ Cache
- Cloudflare รับผิดชอบ Infrastructure ตามบริการที่เลือก

Frontend เรียกใช้งานผ่าน Rust Backend API เท่านั้น ไม่เชื่อมต่อ Database หรือ Supabase โดยตรง และไม่มี Secret, Database Key หรือ Admin / Service Role Key ใดๆ ใน Frontend

## 5. Database Rules

ออกแบบฐานข้อมูลให้รองรับข้อมูลบุคลากรจำนวนมาก โดยคำนึงถึง:
- Primary Key และ Foreign Key
- Database Normalization
- Index Optimization
- Pagination (ทุก Query ที่คืนรายการต้องแบ่งหน้า ไม่ดึงข้อมูลทั้งหมดในครั้งเดียว)
- Efficient Query
- Connection Pooling
- Database Migration
- Backup and Recovery
- Row Level Security

ฟิลด์ที่ต้องค้นหาและกรองได้ ให้ยึดตาม `docs/PROJECT_SPEC.md` และ `docs/phase-1/02-database-design.md` §6

## 6. Security Rules

ระบบนี้จัดเก็บข้อมูลบุคลากรซึ่งเป็นข้อมูลส่วนบุคคล ต้องปฏิบัติตามหลักการ:
- Least Privilege
- Authentication
- Authorization
- Row Level Security
- Input Validation
- SQL Injection Prevention
- Rate Limiting
- Audit Logging
- Secure File Upload

Secret Keys, Service Role Keys และ Password อยู่ฝั่ง Backend / Environment Variables เท่านั้น ห้ามอยู่ในโค้ดหรือ Bundle ของ Frontend

เปิดเผยข้อมูลส่วนบุคคลเฉพาะผู้ที่ได้รับสิทธิ์เท่านั้น

## 7. Coding Standards

- แยก Components และ Modules ตามหน้าที่
- ใช้ TypeScript แบบ Strict และกำหนด Type ชัดเจนแทน `any`
- Rust Production Code ใช้ `?` และ Error type ที่ชัดเจนแทน `unwrap()` / `expect()`
- เขียน Unit Tests และ Integration Tests
- นำโค้ดที่มีอยู่กลับมาใช้ซ้ำแทนการเขียนซ้ำ
- แก้ไขเฉพาะส่วนที่เกี่ยวข้องกับงาน

## 8. Mandatory Workflow

ทุกครั้งที่ได้รับงาน ให้ทำตามลำดับนี้:

1. วิเคราะห์ความต้องการ
2. ตรวจสอบโครงสร้างโปรเจกต์
3. ระบุ Skill ที่เกี่ยวข้องจากหัวข้อ 2
4. อ่าน SKILL.md และเอกสารทางการที่จำเป็น (ตามเกณฑ์ "อ่านครบ" ในหัวข้อ 3 ข้อ 1)
5. วางแผนการพัฒนา
6. ตรวจสอบผลกระทบต่อระบบเดิม
7. ลงมือพัฒนา
8. ทดสอบโค้ด
9. ตรวจสอบ Security
10. ตรวจสอบ Performance
11. สรุปไฟล์ที่แก้ไขและผลการทดสอบ

ขั้น 3–4 เป็นขั้นบังคับ ต้องทำก่อนขั้น 7 ทุกครั้ง

## 9. Required Final Report

เมื่อทำงานเสร็จ ต้องรายงาน:

- งานที่ดำเนินการ
- Skills ที่อ่านและนำมาใช้ (ระบุชื่อ Skill และสิ่งที่นำมาใช้จริง)
- ไฟล์ที่สร้างหรือแก้ไข
- Dependencies ที่เพิ่ม
- ผลการทดสอบ
- ปัญหาที่ยังเหลือ
- ข้อเสนอแนะในการพัฒนาต่อ

## 10. General Rules

- ตรวจสอบ API และ Library จากเอกสารเวอร์ชันที่ใช้อยู่จริงก่อนใช้งาน
- การลบไฟล์หรือข้อมูล ต้องได้รับอนุญาตจากผู้ใช้ก่อน
- Database Migration ที่ทำลายข้อมูล (DROP, TRUNCATE, ลบคอลัมน์) ต้องได้รับอนุญาตจากผู้ใช้ก่อน
- รักษามาตรฐาน Security ไว้เสมอ แม้จะทำให้งานช้าลง
- ให้ความสำคัญกับคุณภาพของระบบมากกว่าความเร็วในการเขียนโค้ดให้เสร็จ

เป้าหมายสูงสุดคือระบบจัดเก็บข้อมูลบุคลากรที่ปลอดภัย ค้นหาได้รวดเร็ว รองรับการขยายตัว และพร้อมพัฒนาเป็นระบบ Production ในอนาคต
