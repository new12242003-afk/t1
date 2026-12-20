# 06 — Project Folder Structure

> Phase 1 · ร่างเพื่อให้ผู้ใช้ตรวจ · 2026-12-20 · ส่งมอบข้อ 8
> **ของจริง:** backend มี 4 crate คือ `api`, `domain`, `store` และ `exporter` ส่วนข้อมูลสมมติอยู่ใน `supabase/demo` ดู [phase-3](../phase-3/README.md)
> โครงสร้างด้านล่างเป็นข้อเสนอตอนออกแบบ ไฟล์ทั้งหมดจะถูกสร้างตาม Phase ที่ระบุใน [08](08-development-roadmap.md)

## 1. ระดับบนสุด (Monorepo)

```
C:\work\
├── CLAUDE.md                  # กฎของโปรเจกต์และพาธของ Skill
├── README.md                  # วิธีติดตั้งและรันระบบ (Phase 2)
├── .gitignore                 # .env*, target/, node_modules/, .next/, ไฟล์ข้อมูลทดสอบ
├── .editorconfig
├── docker-compose.yml         # สำหรับ dev: Redis และ (ถ้าต้องการ) api กับ web ส่วน Supabase local ใช้ Supabase CLI
├── docs/
│   ├── PROJECT_SPEC.md        # ข้อกำหนด v2 (ฉบับหลัก)
│   ├── PROJECT_SPEC_v1.md     # ข้อกำหนด v1 (ใช้เฉพาะส่วนที่ v2 ไม่ได้กล่าวถึง)
│   ├── phase-1/               # เอกสารชุดนี้
│   ├── phase-2/ … phase-10/   # ผลส่งมอบของแต่ละ Phase เช่น query-plans.md และ security-review.md
│   └── adr/                   # Architecture Decision Records หนึ่งไฟล์ต่อหนึ่งการตัดสินใจ
├── backend/                   # Rust workspace
├── frontend/                  # Next.js app
├── supabase/                  # migrations, pgTAP tests และ config
└── .github/workflows/         # CI: ตรวจ backend, frontend และ migrations
```

ตอนนี้ `C:\work` ยังไม่เป็น git repository แนะนำให้ `git init` ตอนเริ่ม Phase 2 ต้องได้รับอนุญาตจากคุณก่อน

## 2. Backend: Rust workspace

จัดตาม skill `rust-best-practices` §9:
- ใช้ workspace แบบแบนใน `crates/` แต่ละ crate มีหน้าที่เดียว
- แบ่ง module ตาม use case ไม่ได้แบ่งตามชนิดของโค้ด และตั้งชื่อ module ตาม item หลักที่อยู่ข้างใน
- ไม่ใช้คำต่อท้ายประเภท `Service` หรือ `Manager` และไม่สร้าง prelude ของตัวเอง

```
backend/
├── Cargo.toml                 # [workspace], [workspace.dependencies], [workspace.lints]
├── Cargo.lock                 # commit ไว้ เพราะเป็น binary
├── rust-toolchain.toml        # pin stable toolchain (Phase 4)
├── clippy.toml
├── .sqlx/                     # metadata ของ query แบบ offline จาก cargo sqlx prepare (commit ไว้)
└── crates/
    ├── api/                   # (bin) HTTP server และ background workers
    │   ├── src/
    │   │   ├── main.rs        # อ่าน config, สร้าง pool, เริ่ม server และ worker
    │   │   ├── lib.rs         # pub fn router(state) ใช้ร่วมกันระหว่าง main และ integration test
    │   │   ├── config.rs
    │   │   ├── state.rs       # AppState: pool, cache, storage, crypto keys
    │   │   ├── error.rs       # ApiError → application/problem+json
    │   │   ├── auth.rs        # มีแค่การประกาศ module
    │   │   ├── auth/
    │   │   │   ├── login.rs
    │   │   │   ├── session.rs
    │   │   │   ├── mfa.rs
    │   │   │   └── current_user.rs     # extractor CurrentUser
    │   │   ├── middleware.rs
    │   │   ├── middleware/
    │   │   │   ├── request_id.rs
    │   │   │   └── rate_limit.rs
    │   │   ├── dashboard.rs
    │   │   ├── org_units.rs
    │   │   ├── org_units/{tree.rs, move_unit.rs, deactivate.rs}
    │   │   ├── master_data.rs
    │   │   ├── staff.rs
    │   │   ├── staff/{list.rs, profile.rs, personal_details.rs, assignments.rs,
    │   │   │          qualifications.rs, documents.rs, photo.rs}
    │   │   ├── users.rs
    │   │   ├── roles.rs
    │   │   ├── imports.rs
    │   │   ├── exports.rs
    │   │   ├── audit_logs.rs
    │   │   ├── workers.rs
    │   │   └── workers/{import_worker.rs, retention.rs, audit_partitions.rs}
    │   └── tests/             # integration test: endpoint และ authorization matrix (04 §9)
    ├── domain/                # pure logic ไม่มี I/O และ test ละเอียดที่สุด
    │   └── src/
    │       ├── lib.rs
    │       ├── ids.rs                  # newtype: StaffId, UnitId, HospitalId, …
    │       ├── staff_code.rs
    │       ├── national_id.rs          # ตรวจ checksum หลักที่ 13
    │       ├── person_name.rs
    │       ├── thai_date.rs            # แปลงพ.ศ. ↔ ค.ศ.
    │       ├── permission.rs           # enum Permission ตรงกับตาราง permissions
    │       ├── scope.rs                # System / Hospital / UnitSubtree
    │       └── policy.rs               # authorize(user, permission, target)
    ├── store/                 # เข้าถึงข้อมูล: SQLx, Redis และ object storage
    │   └── src/
    │       ├── lib.rs
    │       ├── db.rs                   # transaction ที่ SET LOCAL ROLE และตั้ง app.user_id (fail-closed)
    │       ├── staff.rs, org_units.rs, master_data.rs, users.rs, imports.rs, audit.rs
    │       ├── cache.rs                # trait + NoCache / InProcess / Redis
    │       ├── object_storage.rs
    │       └── crypto.rs               # AES-GCM และ HMAC สำหรับเลขบัตรและ MFA secret
    ├── importer/              # pure: อ่านและตรวจไฟล์ Import และเป็นเป้าหมาย fuzz
    │   └── src/
    │       ├── lib.rs
    │       ├── encoding.rs             # UTF-8 / UTF-8 BOM / Windows-874
    │       ├── xlsx.rs
    │       ├── csv.rs
    │       ├── normalize.rs            # NFKC, เลขไทย, ช่องว่าง
    │       └── staff_row.rs            # แถวดิบ → แถวที่ผ่านการตรวจหรือรายการข้อผิดพลาด
    └── devtools/              # (bin) ไม่ส่งขึ้น production
        └── src/bin/generate_synthetic_data.rs   # สร้างข้อมูลสมมติเท่านั้น
```

ทิศทางการพึ่งพาระหว่าง crate คือ `api → store → domain` และ `api → importer → domain` ส่วน `domain` ไม่พึ่ง crate อื่นในโปรเจกต์

Dependency ภายนอกทุกตัวต้องขออนุมัติและตรวจเวอร์ชันตอนเริ่ม Phase 4 (CLAUDE.md §10) รายการที่คาดว่าจะใช้ เช่น axum, tokio, tower-http, sqlx, serde, tracing, argon2, uuid (v7), thiserror และ anyhow ส่วน calamine, csv และ encoding_rs ใช้ใน Phase 7

## 3. Frontend: Next.js (App Router)

จัดตาม skill `react-best-practices`:
- ไม่ใช้ barrel file (`index.ts` ที่ re-export) ตามกฎ `bundle-barrel-imports`
- ใช้ Server Components เป็นหลัก ส่วน client component ใช้เฉพาะจุดที่ต้องมีการโต้ตอบ
- ส่งข้อมูลให้ client น้อยที่สุดตามกฎ `server-serialization`

```
frontend/
├── package.json · package-lock.json     # ใช้ npm ซึ่งมีในเครื่องแล้ว, pin เวอร์ชันและ commit lockfile
├── next.config.ts                        # security headers, images, ขีดจำกัดขนาด body ของ server actions
├── tsconfig.json                         # "strict": true
├── postcss.config.mjs                    # Tailwind CSS (ตรวจรูปแบบการตั้งค่าของเวอร์ชันที่ใช้ใน Phase 5)
├── public/
└── src/
    ├── proxy.ts หรือ middleware.ts       # ถ้าไม่มี cookie ให้ redirect ไป /login (เพื่อ UX เท่านั้น)
    │                                     # ชื่อไฟล์ขึ้นกับเวอร์ชัน Next.js ต้องตรวจใน Phase 5
    ├── app/
    │   ├── layout.tsx                    # <html lang="th"> และฟอนต์ไทยผ่าน next/font
    │   ├── globals.css                   # Tailwind และ design tokens โทน Blue / White / Slate
    │   ├── (auth)/login/page.tsx
    │   ├── (auth)/mfa/page.tsx
    │   ├── (app)/layout.tsx              # Sidebar + Top navigation และตรวจ session
    │   ├── (app)/dashboard/page.tsx
    │   ├── (app)/staff/page.tsx          # ?view=grid|table, q, ตัวกรอง และ cursor อยู่ใน URL
    │   ├── (app)/staff/new/page.tsx
    │   ├── (app)/staff/[staffId]/page.tsx
    │   ├── (app)/staff/[staffId]/edit/page.tsx
    │   ├── (app)/org/page.tsx            # ต้นไม้หน่วยงาน
    │   ├── (app)/org/[unitId]/page.tsx
    │   ├── (app)/admin/org-units/…
    │   ├── (app)/admin/master-data/…
    │   ├── (app)/admin/users/…
    │   ├── (app)/admin/imports/page.tsx
    │   ├── (app)/admin/imports/[importId]/page.tsx
    │   ├── (app)/admin/exports/page.tsx
    │   ├── (app)/admin/audit-logs/page.tsx
    │   ├── (app)/account/page.tsx        # เปลี่ยนรหัสผ่าน, MFA และ session ของตัวเอง
    │   └── api/files/[...path]/route.ts  # proxy ไฟล์ไปยัง Rust พร้อมแนบ session
    ├── features/                         # แบ่งตามเรื่อง แต่ละเรื่องมีชุดไฟล์เดียวกัน
    │   ├── staff/
    │   │   ├── components/               # staff-grid.tsx, staff-table.tsx, profile-sections.tsx …
    │   │   ├── actions.ts                # Server Actions
    │   │   ├── queries.ts                # ดึงข้อมูลฝั่ง server (import "server-only")
    │   │   └── schemas.ts                # ตรวจ form
    │   ├── org/
    │   ├── dashboard/
    │   ├── imports/
    │   ├── exports/
    │   ├── users/
    │   └── auth/
    ├── components/
    │   ├── ui/                           # button, input, select, modal, confirm-dialog, data-table,
    │   │                                 # pagination, skeleton, empty-state, error-state, stat-card,
    │   │                                 # profile-card, filter-dropdown, search-bar, badge
    │   └── layout/                       # sidebar, top-nav, page-header
    └── lib/
        ├── api/client.ts                 # import "server-only", fetch ไป Rust พร้อม token และ X-Request-Id
        ├── api/types.ts                  # generate จาก OpenAPI (Phase 4–5)
        ├── auth/session.ts               # อ่านและตั้ง cookie __Host-session
        └── format/thai-date.ts           # แสดงวันที่เป็นพ.ศ.
```

เครื่องมือ test เช่น Vitest และ Playwright และ library ของ UI, กราฟ และ form ต้องขออนุมัติตอนเริ่ม Phase 5 เพราะเป็น dependency ใหม่

## 4. Supabase

```
supabase/
├── config.toml
├── migrations/                # สร้างไฟล์ด้วย `supabase migration new` เท่านั้น (skill supabase)
├── seed.sql                   # ไม่มีข้อมูลบุคลากร ใส่เฉพาะสิ่งจำเป็นขั้นต่ำสำหรับ dev
└── tests/                     # pgTAP: RLS, constraint, closure trigger, audit trigger
```

## 5. CI (`.github/workflows/ci.yml`, Phase 4)

| ส่วน | สิ่งที่ตรวจ |
|---|---|
| backend | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo sqlx prepare --check` และ `cargo deny` หรือ `cargo audit` |
| frontend | lint, typecheck, unit test และ build |
| database | รัน migration ทั้งหมดบนฐานข้อมูลว่าง และ pgTAP test |
