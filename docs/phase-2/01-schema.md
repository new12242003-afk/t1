# Phase 2 — 01: Schema, ER Diagram และแผน Index (ฉบับสุดท้าย)

> ใช้แทน [phase-1/02 §3–§6.1](../phase-1/02-database-design.md) ส่วนที่ไม่ได้กล่าวถึงในไฟล์นี้ (pagination, transaction, soft delete, audit trigger, migration, backup) ยังใช้ตาม Phase 1
> RLS และ DB role อยู่ใน [02-rls-and-privileges.md](02-rls-and-privileges.md) ส่วนผลทดสอบอยู่ใน [03-verification-results.md](03-verification-results.md)

## 1. สิ่งที่เปลี่ยนจาก Phase 1

รหัสทดสอบ (B, C, D, E) อ้างถึง [verification/05-design-prototype.sql](verification/05-design-prototype.sql)

| # | การเปลี่ยน | เหตุผล | ทดสอบ |
|---|---|---|---|
| D-01 | ไม่สร้าง `compensation_records`, permission `staff.compensation.*` และ action `read_compensation` | Q-05 ตอบว่าไม่เก็บเงินเดือน เพิ่มภายหลังได้โดยไม่กระทบตารางอื่น | — |
| D-02 | ตารางลูกที่อ้างข้อมูลหลักมี `hospital_id` และใช้ **composite FK** ทุกจุด | Phase 1 บังคับเรื่อง "โรงพยาบาลเดียวกัน" แค่บางตาราง ตำแหน่งหรือวิชาชีพของอีกโรงพยาบาลจึงหลุดเข้ามาได้ | C3 |
| D-03 | `staff_assignments` อ้าง `employment_records` ด้วย composite FK `(employment_record_id, staff_id)` ส่วน ON DELETE RESTRICT คงเดิม | Phase 1 ผูกช่วงปฏิบัติงานกับการจ้างงานของคนอื่นได้ และทดสอบแล้วว่า RESTRICT ไม่ขวางการลบบุคลากรตามคำขอ PDPA | B1, B2, C4 |
| D-04 | ช่วงเวลาของสังกัดหลักใช้ **exclusion constraint** แทน trigger | บังคับได้ถูกต้องแม้มีสอง transaction พร้อมกัน ซึ่ง trigger ทำไม่ได้ | C1, C2 |
| D-05 | เอกสารหลักฐานต้องเป็นของบุคลากรคนเดียวกัน | Phase 1 ผูกเอกสารของคนอื่นเป็นหลักฐานได้ ทำให้ข้อมูลส่วนบุคคลรั่วข้ามคน | C5–C7 |
| D-06 | ย้ายขอบเขตจาก `roles.scope_kind` ไปที่ `user_roles.scope_kind` และเพิ่ม `roles.allowed_scope_kinds` | ตารางสิทธิ์ให้มอบ HR Staff และ Viewer ได้ทั้งระดับโรงพยาบาลและหน่วยงาน แต่ schema เดิมรองรับได้แบบเดียว | — |
| D-07 | PK ใช้ฟังก์ชัน `app_private.uuid_v7()` เป็นค่าเริ่มต้น | PostgreSQL 17 ของ Supabase ไม่มี `uuidv7()` และไม่มี extension `pg_uuidv7` เมื่ออัปเกรดเป็น PG18 ให้เปลี่ยนไปใช้ฟังก์ชันในตัว | A1–A3 |
| D-08 | ชื่อไทยใช้ collation `"th-x-icu"` ที่มีในตัว ไม่ต้องสร้าง `app.th_icu` | เรียงตามพจนานุกรมถูกต้อง | V-02 |
| D-09 | `search_normalize` เพิ่มกฎจัดลำดับวรรณยุกต์กับนิคหิต และตัดอักขระที่มองไม่เห็นเพิ่ม | NFKC รวม "ำ" ได้ แต่ "น้ำ" ที่พิมพ์คนละลำดับยังถือว่าต่างกัน | D1–D3 |
| D-10 | ไม่เพิ่มคอลัมน์ `search_text_base` | วัดแล้วไม่เร็วขึ้น ([03 §3](03-verification-results.md)) | V-03 |

## 2. ER Diagram

### 2.1 โครงสร้างองค์กร บุคลากร และประวัติ

```mermaid
erDiagram
    hospitals ||--o{ unit_types : "กำหนด"
    hospitals ||--o{ organizational_units : "มี"
    unit_types ||--o{ organizational_units : "ประเภทของ"
    organizational_units |o--o{ organizational_units : "parent_unit_id"
    organizational_units ||--o{ organizational_unit_paths : "ancestor"
    organizational_units ||--o{ organizational_unit_paths : "descendant"
    hospitals ||--o{ staff_types : "กำหนด"
    hospitals ||--o{ professional_types : "กำหนด"
    hospitals ||--o{ positions : "กำหนด"
    hospitals ||--o{ skills : "กำหนด"
    hospitals ||--o{ staff : "สังกัด"
    professional_types |o--o{ professional_types : "กลุ่มสายงาน"
    professional_types |o--o{ positions : "สายงานของตำแหน่ง"
    professional_types |o--o{ staff : "วิชาชีพหลัก"
    staff ||--o| staff_personal_details : "ข้อมูลส่วนบุคคล D3/D4"
    staff ||--o{ staff_contacts : "ช่องทางติดต่องาน"
    staff ||--o{ employment_records : "การจ้างงาน"
    staff_types ||--o{ employment_records : "ประเภทบุคลากร"
    employment_records ||--o{ staff_assignments : "ช่วงปฏิบัติงาน"
    staff ||--o{ staff_assignments : "ประวัติตำแหน่งและหน่วยงาน"
    organizational_units ||--o{ staff_assignments : "หน่วยงาน"
    positions |o--o{ staff_assignments : "ตำแหน่ง"
    staff ||--o{ education_records : "การศึกษา"
    staff ||--o{ professional_licenses : "ใบอนุญาต"
    professional_types |o--o{ professional_licenses : "วิชาชีพ"
    staff ||--o{ training_records : "การอบรม"
    staff ||--o{ staff_skills : "มี"
    skills ||--o{ staff_skills : "ถูกใช้"
    staff ||--o{ staff_documents : "เอกสาร"
    staff_documents |o--o{ education_records : "หลักฐาน"
    staff_documents |o--o{ professional_licenses : "หลักฐาน"
    staff_documents |o--o{ training_records : "หลักฐาน"
```

หมายเหตุ: `staff.current_unit_id`, `current_position_id` และ `current_staff_type_id` เป็นค่าที่ trigger คำนวณจากประวัติ (§3.3) ไม่ได้วาดไว้ในแผนภาพเพื่อให้อ่านง่าย

### 2.2 บัญชีผู้ใช้ สิทธิ์ Audit และ Import

```mermaid
erDiagram
    staff |o--o| users : "บัญชีเข้าสู่ระบบ แยกจากบุคลากร"
    hospitals |o--o{ users : "โรงพยาบาลเริ่มต้น"
    users ||--o{ user_sessions : "session"
    users ||--o{ user_roles : "ได้รับ"
    roles ||--o{ user_roles : "ถูกมอบ"
    hospitals |o--o{ user_roles : "ขอบเขตโรงพยาบาล"
    organizational_units |o--o{ user_roles : "ขอบเขตหน่วยงาน"
    roles ||--o{ role_permissions : "มี"
    permissions ||--o{ role_permissions : "อยู่ใน"
    hospitals ||--o{ import_jobs : "ของ"
    users ||--o{ import_jobs : "อัปโหลดและยืนยัน"
    import_jobs ||--o{ import_job_rows : "แถวข้อมูล"
    staff |o--o{ import_job_rows : "จับคู่กับบุคลากรเดิม"
    audit_logs {
        bigint id PK
        timestamptz occurred_at PK
        uuid actor_user_id "ไม่มี FK"
        text action
        text entity_type
        uuid entity_id
        jsonb changes
    }
```

`audit_logs` ไม่มี FK ไปยังตารางใดเลยโดยตั้งใจ เพื่อให้ log ยังอยู่ครบแม้ข้อมูลต้นทางจะถูกแก้ไขหรือลบไปแล้ว

## 3. Schema: Field และ Data Type

สัญลักษณ์: **PK** primary key · **FK→** foreign key · **UQ** unique · **NN** not null
ทุกตารางที่ไม่ได้ระบุเป็นอย่างอื่นมี `created_at timestamptz NN default now()` และ `updated_at timestamptz NN default now()` ซึ่ง trigger อัปเดตให้ ตารางด้านล่างจะไม่ระบุสองคอลัมน์นี้ซ้ำ ส่วน PK ชนิด uuid ทุกตัวมี `default app_private.uuid_v7()` (D-07)

### 3.1 องค์กร

**`app.hospitals`**

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | UUIDv7 |
| code | text | ✔ | UQ | รหัสสถานพยาบาล |
| name_th | text | ✔ | | |
| name_en | text | | | |
| status | text | ✔ | `'active'` CHECK (active, inactive) | |

**`app.unit_types`**: ประเภทหรือระดับของหน่วยงาน แต่ละโรงพยาบาลกำหนดเอง และไม่มีลำดับชั้นตายตัว

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| hospital_id | uuid | ✔ | FK→hospitals RESTRICT | |
| code | text | ✔ | UQ (hospital_id, code) | ผู้ดูแลตั้งเอง |
| name_th | text | ✔ | | เช่น "กลุ่มภารกิจ" หรือ "หอผู้ป่วย" |
| name_en | text | | | |
| is_filter_dimension | boolean | ✔ | false | ให้แสดงเป็นตัวกรองในหน้ารายชื่อและ Dashboard |
| display_order | smallint | ✔ | 0 | ลำดับของตัวกรอง |
| is_active | boolean | ✔ | true | |

เพิ่ม UQ (id, hospital_id) สำหรับ composite FK

**`app.organizational_units`**

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| hospital_id | uuid | ✔ | FK→hospitals RESTRICT | |
| parent_unit_id | uuid | | FK (parent_unit_id, hospital_id)→organizational_units(id, hospital_id) RESTRICT | ค่า null หมายถึงหน่วยราก และ FK นี้บังคับให้อยู่โรงพยาบาลเดียวกัน |
| unit_type_id | uuid | ✔ | FK (unit_type_id, hospital_id)→unit_types(id, hospital_id) RESTRICT | |
| code | text | | UQ (hospital_id, code) | |
| name_th | text | ✔ | | |
| name_en | text | | | |
| short_name | text | | | |
| sort_order | integer | ✔ | 0 | ลำดับเทียบกับหน่วยพี่น้อง |
| status | text | ✔ | `'active'` CHECK (active, inactive) | ปิดใช้งาน ไม่ลบจริง |
| inactive_since | date | | CHECK: ต้องมีค่าเมื่อ status = inactive เท่านั้น | |
| row_version | integer | ✔ | 1 | |

Constraint เพิ่มเติม:
- `CHECK (parent_unit_id <> id)`
- UQ (id, hospital_id)
- unique index `(hospital_id) WHERE parent_unit_id IS NULL` ให้มีหน่วยรากได้หนึ่งหน่วยต่อโรงพยาบาล
- unique index `(hospital_id, parent_unit_id, name_th) NULLS NOT DISTINCT WHERE status = 'active'` ไม่ให้หน่วยพี่น้องที่ยังใช้งานมีชื่อซ้ำ

**`app.organizational_unit_paths`** (closure table): มีแค่ trigger ที่เขียนตารางนี้ได้ รายละเอียดอยู่ใน [phase-1/03](../phase-1/03-organization-hierarchy.md)

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| hospital_id | uuid | ✔ | FK→hospitals | |
| ancestor_unit_id | uuid | ✔ | FK→organizational_units CASCADE | |
| descendant_unit_id | uuid | ✔ | FK→organizational_units CASCADE | |
| depth | smallint | ✔ | CHECK (depth >= 0) | 0 หมายถึงตัวเอง |

PK (ancestor_unit_id, descendant_unit_id) และ index (descendant_unit_id, depth), (hospital_id) ตารางนี้ไม่มี `updated_at`

### 3.2 ข้อมูลหลัก (Master data ต่อโรงพยาบาล)

**`app.staff_types`** (ประเภทบุคลากร เช่น ข้าราชการ พนักงานราชการ ลูกจ้าง ซึ่งแต่ละโรงพยาบาลกำหนดเอง)

| Field | Type | NN | Default / Constraint |
|---|---|---|---|
| id | uuid | ✔ | PK |
| hospital_id | uuid | ✔ | FK→hospitals RESTRICT |
| code | text | ✔ | UQ (hospital_id, code) |
| name_th | text | ✔ | |
| name_en | text | | |
| sort_order | smallint | ✔ | 0 |
| is_active | boolean | ✔ | true |

เพิ่ม UQ (id, hospital_id) สำหรับ composite FK

**`app.professional_types`** (วิชาชีพและสายงาน: แพทย์ การพยาบาล สหวิชาชีพ และสายสนับสนุน)

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| hospital_id | uuid | ✔ | FK→hospitals RESTRICT | |
| parent_type_id | uuid | | FK (parent_type_id, hospital_id)→professional_types RESTRICT | ใช้จัดกลุ่ม เช่น "สายการพยาบาล" อยู่เหนือ "พยาบาลวิชาชีพ" |
| code | text | ✔ | UQ (hospital_id, code) | |
| name_th | text | ✔ | | |
| name_en | text | | | |
| requires_license | boolean | ✔ | false | ใช้เตือนเมื่อยังไม่มีใบอนุญาต |
| sort_order | smallint | ✔ | 0 | |
| is_active | boolean | ✔ | true | |

เพิ่ม UQ (id, hospital_id) สำหรับ composite FK

**`app.positions`**

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| hospital_id | uuid | ✔ | FK→hospitals RESTRICT | |
| code | text | | UQ (hospital_id, code) | |
| name_th | text | ✔ | | |
| name_en | text | | | |
| position_level | text | | | ระดับตำแหน่ง เช่น ปฏิบัติการ หรือ ชำนาญการ |
| professional_type_id | uuid | | FK (professional_type_id, hospital_id)→professional_types RESTRICT | |
| sort_order | smallint | ✔ | 0 | |
| is_active | boolean | ✔ | true | |

เพิ่ม UQ (hospital_id, name_th, position_level) NULLS NOT DISTINCT และ UQ (id, hospital_id)

**`app.skills`**

| Field | Type | NN | Default / Constraint |
|---|---|---|---|
| id | uuid | ✔ | PK |
| hospital_id | uuid | ✔ | FK→hospitals RESTRICT |
| name_th | text | ✔ | UQ (hospital_id, name_th) |
| name_en | text | | |
| category | text | | |
| is_active | boolean | ✔ | true |

เพิ่ม UQ (id, hospital_id) สำหรับ composite FK

### 3.3 บุคลากร

**`app.staff`**: ข้อมูลระดับ D1 ใช้ทำรายชื่อและค้นหา

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| hospital_id | uuid | ✔ | FK→hospitals RESTRICT | |
| staff_code | text COLLATE "C" | ✔ | UQ (hospital_id, staff_code), CHECK `~ '^[A-Za-z0-9._-]{1,32}$'` | รหัสบุคลากร ใช้ collation C เพื่อให้ค้นแบบขึ้นต้นด้วยใช้ index ได้ |
| name_prefix_th | text | | | คำนำหน้า เช่น นาย นพ. พญ. |
| first_name_th | text | ✔ | CHECK ความยาว 1–100 | COLLATE "th-x-icu" |
| last_name_th | text | ✔ | CHECK ความยาว 1–100 | COLLATE "th-x-icu" |
| name_prefix_en | text | | | |
| first_name_en | text | | | |
| last_name_en | text | | | |
| professional_type_id | uuid | | FK (professional_type_id, hospital_id)→professional_types RESTRICT | วิชาชีพหลัก |
| current_unit_id | uuid | | FK (current_unit_id, hospital_id)→organizational_units RESTRICT | **คำนวณโดย trigger** จาก assignment หลักที่ยังเปิดอยู่ |
| current_position_id | uuid | | FK (current_position_id, hospital_id)→positions RESTRICT | คำนวณโดย trigger |
| current_staff_type_id | uuid | | FK (current_staff_type_id, hospital_id)→staff_types RESTRICT | คำนวณโดย trigger จาก employment record ที่ยังเปิดอยู่ |
| status | text | ✔ | `'active'` CHECK (active, inactive) | ปิดใช้งาน |
| inactive_reason | text | | CHECK (resigned, retired, contract_ended, transferred_out, deceased, other) | |
| inactive_since | date | | CHECK: ต้องมีค่าเมื่อ status = inactive เท่านั้น | |
| photo_storage_key | text | | | key ของไฟล์ใน storage ไม่ใช่ URL |
| search_text | text | ✔ | `''` | **คำนวณโดย trigger** เป็นข้อความที่ normalize แล้ว (§6) |
| row_version | integer | ✔ | 1 | |
| deleted_at | timestamptz | | | soft delete ใช้เฉพาะกับบันทึกที่สร้างผิดพลาด |

UQ (id, hospital_id) สำหรับ composite FK
ใช้ **column-level GRANT** ไม่ให้สิทธิ์ `app_user` แก้ `current_*` และ `search_text` โดยตรง ให้แก้ได้ผ่าน trigger เท่านั้น
เหตุผลที่ยอมเก็บค่าซ้ำ (denormalize): หน้ารายชื่อ ตัวกรอง และ Dashboard ถูกเรียกบ่อยที่สุดในระบบ การเก็บค่าปัจจุบันไว้ใน `staff` ทำให้ query ใช้ index ธรรมดาได้ ข้อมูลจริงยังอยู่ในตารางประวัติ ซึ่ง trigger และ test ช่วยรับประกันว่าค่าทั้งสองตรงกัน

**`app.staff_personal_details`**: ข้อมูลระดับ D3/D4 ความสัมพันธ์ 1:0..1 กับ staff

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| staff_id | uuid | ✔ | PK, FK (staff_id, hospital_id)→staff(id, hospital_id) CASCADE | |
| hospital_id | uuid | ✔ | | ใช้บังคับ unique ภายในโรงพยาบาล |
| national_id_ciphertext | bytea | | | เข้ารหัส AES-256-GCM ในแอป (nonce‖ciphertext‖tag) |
| national_id_hmac | bytea | | UQ (hospital_id, national_id_hmac) | blind index แบบ HMAC-SHA256 ใช้ตรวจข้อมูลซ้ำและค้นแบบตรงตัว |
| national_id_last4 | text | | CHECK `~ '^[0-9]{4}$'` | ใช้แสดงแบบ mask |
| crypto_key_version | smallint | | | ใช้ตอนหมุนเวียนกุญแจ |
| birth_date | date | | CHECK (> '1900-01-01') | |
| address_text | text | | | |
| personal_phone | text | | CHECK รูปแบบเบอร์ | |
| personal_email | text | | | |
| row_version | integer | ✔ | 1 | |

**`app.staff_contacts`**: เก็บเฉพาะช่องทางติดต่องาน (A-07) ผู้ใช้ทุกคนที่ login เห็นได้

| Field | Type | NN | Default / Constraint |
|---|---|---|---|
| id | uuid | ✔ | PK |
| staff_id | uuid | ✔ | FK→staff CASCADE |
| contact_type | text | ✔ | CHECK (work_phone, extension, work_mobile, work_email, other) |
| value | text | ✔ | CHECK ความยาว ≤ 200 |
| label | text | | |
| is_primary | boolean | ✔ | false |
| sort_order | smallint | ✔ | 0 |

มี index (staff_id) และ unique index (staff_id, contact_type) WHERE is_primary

### 3.4 การจ้างงานและประวัติตำแหน่ง/หน่วยงาน

**`app.employment_records`**: ช่วงการจ้างงานกับโรงพยาบาล

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| hospital_id | uuid | ✔ | | ใช้ใน composite FK และ RLS |
| staff_id | uuid | ✔ | FK (staff_id, hospital_id)→staff CASCADE | |
| staff_type_id | uuid | ✔ | FK (staff_type_id, hospital_id)→staff_types RESTRICT | ประเภทบุคลากรในช่วงนั้น |
| start_date | date | ✔ | | |
| end_date | date | | CHECK (end_date >= start_date) | ค่า null หมายถึงยังจ้างอยู่ |
| end_reason | text | | CHECK (resigned, retired, contract_ended, transferred_out, terminated, deceased, other) | |
| appointment_order_ref | text | | | เลขที่คำสั่ง |
| notes | text | | | |

มี UQ (id, staff_id) สำหรับ composite FK, unique index (staff_id) WHERE end_date IS NULL (เปิดได้ทีละหนึ่งรายการ, A-06) และ index (staff_id, start_date DESC), (staff_type_id)

**`app.staff_assignments`**: ประวัติตำแหน่งและหน่วยงาน รวมถึงหัวหน้าหน่วยงาน

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| hospital_id | uuid | ✔ | | ใช้ใน composite FK และ RLS |
| staff_id | uuid | ✔ | FK (staff_id, hospital_id)→staff CASCADE | |
| employment_record_id | uuid | ✔ | FK (employment_record_id, staff_id)→employment_records RESTRICT | การจ้างงานต้องเป็นของคนเดียวกัน |
| unit_id | uuid | ✔ | FK (unit_id, hospital_id)→organizational_units RESTRICT | ป้องกันไม่ให้ประวัติเสียหายเมื่อแก้โครงสร้าง |
| position_id | uuid | | FK (position_id, hospital_id)→positions RESTRICT | |
| assignment_kind | text | ✔ | CHECK (primary, secondary, temporary) | primary = สังกัดหลัก, temporary = ช่วยราชการ |
| unit_role | text | ✔ | `'member'` CHECK (member, head, acting_head, deputy_head) | |
| start_date | date | ✔ | | |
| end_date | date | | CHECK (end_date >= start_date) | ค่า null หมายถึงยังปฏิบัติงานอยู่ |
| order_ref | text | | | เลขที่คำสั่ง |
| notes | text | | | |

Index และ constraint:
- unique index (staff_id) WHERE assignment_kind = 'primary' AND end_date IS NULL
- unique index (unit_id) WHERE unit_role IN ('head', 'acting_head') AND end_date IS NULL ให้มีหัวหน้าได้ครั้งละหนึ่งคน
- index (staff_id, start_date DESC), (unit_id, end_date), (position_id), (employment_record_id)

กฎที่ฐานข้อมูลบังคับ:
1. ช่วงเวลาของสังกัดหลักต้องไม่ทับกัน: `EXCLUDE USING gist (staff_id WITH =, daterange(start_date, end_date, '[]') WITH &&) WHERE (assignment_kind = 'primary')` (C1, C2)
2. บุคลากร หน่วยงาน ตำแหน่ง และการจ้างงานต้องเป็นของโรงพยาบาลและคนเดียวกัน ด้วย composite FK (C3, C4)
3. หน่วยงานต้องยังใช้งานอยู่ตอนเปิด assignment ใหม่ ด้วย trigger

`end_date` นับรวมวันนั้นด้วย การย้ายที่มีผลวันที่ D จึงปิดรายการเดิมที่ D − 1 ถ้า D ไม่หลังวันเริ่มของรายการเดิม API ตอบ 422

### 3.5 คุณวุฒิ ทักษะ และเอกสาร (หลายรายการต่อคน)

**`app.education_records`**

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| staff_id | uuid | ✔ | FK→staff CASCADE | |
| education_level | text | ✔ | CHECK (below_bachelor, diploma, bachelor, graduate_diploma, master, doctorate, other) | |
| degree_name | text | | | |
| major | text | | | |
| institution | text | ✔ | | |
| country_code | text | | CHECK `~ '^[A-Z]{2}$'` | |
| graduation_year | smallint | | CHECK (1900–2200) | ปีค.ศ. ส่วน UI แสดงเป็นพ.ศ. |
| is_highest | boolean | ✔ | false | |
| evidence_document_id | uuid | | FK (evidence_document_id, staff_id)→staff_documents SET NULL (evidence_document_id) | |

มี unique index (staff_id) WHERE is_highest และ index (staff_id), (evidence_document_id)

**`app.professional_licenses`**

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| hospital_id | uuid | ✔ | | ใช้ใน composite FK และ RLS |
| staff_id | uuid | ✔ | FK (staff_id, hospital_id)→staff CASCADE | |
| professional_type_id | uuid | | FK (professional_type_id, hospital_id)→professional_types RESTRICT | |
| license_name | text | ✔ | | |
| license_number | text | ✔ | | |
| issuing_body | text | ✔ | | เช่น สภาวิชาชีพ |
| issued_date | date | | | |
| expiry_date | date | | CHECK (expiry_date >= issued_date) | สถานะ "หมดอายุ" คำนวณจากวันที่นี้ ไม่เก็บซ้ำ |
| administrative_status | text | ✔ | `'active'` CHECK (active, suspended, revoked) | |
| verified_at | timestamptz | | | |
| evidence_document_id | uuid | | FK (evidence_document_id, staff_id)→staff_documents SET NULL (evidence_document_id) | |

มี UQ (staff_id, issuing_body, license_number) และ index (expiry_date) WHERE administrative_status = 'active' AND expiry_date IS NOT NULL, (professional_type_id), (evidence_document_id)

**`app.training_records`**

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| staff_id | uuid | ✔ | FK→staff CASCADE | |
| course_name | text | ✔ | | |
| provider | text | | | |
| start_date | date | ✔ | | |
| end_date | date | | CHECK (>= start_date) | |
| hours | numeric(6,2) | | CHECK (>= 0) | |
| credit_units | numeric(6,2) | | CHECK (>= 0) | หน่วยกิตการศึกษาต่อเนื่องของสภาวิชาชีพ |
| certificate_no | text | | | |
| evidence_document_id | uuid | | FK (evidence_document_id, staff_id)→staff_documents SET NULL (evidence_document_id) | |

index (staff_id, start_date DESC), (evidence_document_id)

**`app.staff_skills`** (M:N)

| Field | Type | NN | Default / Constraint |
|---|---|---|---|
| hospital_id | uuid | ✔ | |
| staff_id | uuid | ✔ | FK (staff_id, hospital_id)→staff CASCADE |
| skill_id | uuid | ✔ | FK (skill_id, hospital_id)→skills RESTRICT |
| proficiency | text | | CHECK (basic, intermediate, advanced, expert) |
| notes | text | | |

PK (staff_id, skill_id) และ index (skill_id)

**`app.staff_documents`**

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| staff_id | uuid | ✔ | FK→staff CASCADE | |
| document_type | text | ✔ | CHECK (education_certificate, license_copy, training_certificate, appointment_order, id_card_copy, house_registration_copy, other) | **ไม่มีประเภทเอกสารสุขภาพ** (A-08) |
| classification | text | ✔ | CHECK (internal, restricted) | id_card_copy และ house_registration_copy ต้องเป็น restricted เสมอ (CHECK) |
| storage_key | text | ✔ | UQ | Rust ตั้งเป็น UUID แบบสุ่ม |
| original_filename | text | ✔ | CHECK ความยาว ≤ 255 | |
| content_type | text | ✔ | CHECK (application/pdf, image/jpeg, image/png, image/webp) | ตรวจจาก magic bytes |
| size_bytes | bigint | ✔ | CHECK (> 0 AND <= 10485760) | |
| sha256 | bytea | ✔ | CHECK (octet_length = 32) | |
| deleted_at | timestamptz | | | ลบไฟล์จริงตามรอบ retention |

UQ (id, staff_id) สำหรับ composite FK และ index (staff_id)

### 3.6 บัญชีผู้ใช้และสิทธิ์

ตารางกลุ่มนี้ออกแบบตาม Q-01 ทางเลือก (ก) คือให้ Rust จัดการ Login เอง

**`app.users`**: แยกจาก `staff` ตามข้อกำหนด

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| username | text | ✔ | UQ, CHECK ตัวพิมพ์เล็กทั้งหมด `~ '^[a-z0-9._-]{3,64}$'` | |
| email | text | | UQ, CHECK ตัวพิมพ์เล็ก | |
| display_name | text | ✔ | | |
| staff_id | uuid | | UQ, FK→staff SET NULL | บัญชี service หรือ IT อาจไม่ผูกกับบุคลากร |
| default_hospital_id | uuid | | FK→hospitals SET NULL | โรงพยาบาลที่ดูแลบัญชีนี้ (ใช้กับ `user.read` และ `user.manage`) ค่า null คือบัญชีระดับระบบ ซึ่ง Super Admin ดูแลเท่านั้น |
| password_hash | text | | | PHC string แบบ **Argon2id** ห้ามเก็บ plain text |
| must_change_password | boolean | ✔ | true | |
| password_changed_at | timestamptz | | | |
| status | text | ✔ | `'active'` CHECK (active, disabled) | การล็อกคำนวณจาก `locked_until` |
| failed_login_count | smallint | ✔ | 0 | |
| locked_until | timestamptz | | | |
| mfa_totp_secret_ciphertext | bytea | | | เข้ารหัสในแอป |
| mfa_enabled_at | timestamptz | | | |
| last_login_at | timestamptz | | | |
| row_version | integer | ✔ | 1 | |

**`app.user_sessions`**

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| user_id | uuid | ✔ | FK→users CASCADE | |
| token_hash | bytea | ✔ | UQ, CHECK (octet_length = 32) | SHA-256 ของ token สุ่ม ไม่เก็บ token จริง |
| auth_level | text | ✔ | CHECK (password, mfa) | |
| last_seen_at | timestamptz | ✔ | now() | อัปเดตไม่เกินนาทีละครั้ง |
| idle_expires_at | timestamptz | ✔ | | |
| absolute_expires_at | timestamptz | ✔ | | |
| revoked_at | timestamptz | | | |
| revoke_reason | text | | CHECK (logout, admin, password_change, security) | |
| ip_address | inet | | | |
| user_agent | text | | | |

index (user_id), (absolute_expires_at) ตารางนี้ไม่มี `updated_at`

**`app.roles`**

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| code | text | ✔ | UQ, CHECK `~ '^[A-Z_]{3,40}$'` | SUPER_ADMIN, HR_ADMIN, HR_STAFF, DEPARTMENT_ADMIN, DEPARTMENT_STAFF, VIEWER, BREAK_GLASS |
| name_th | text | ✔ | | |
| description | text | | | |
| allowed_scope_kinds | text[] | ✔ | CHECK เป็นส่วนย่อยของ {system, hospital, unit} และไม่ว่าง | ขอบเขตที่มอบบทบาทนี้ได้ เช่น HR_STAFF และ VIEWER มอบได้ทั้ง hospital และ unit |
| is_builtin | boolean | ✔ | false | บทบาทในตัวลบไม่ได้ |

**`app.permissions`**: ใช้ code เป็น PK เพราะสิทธิ์ถูกนิยามในโค้ดและต้องคงที่ (S-2) รายการสิทธิ์ทั้งหมดอยู่ใน [phase-1/04](../phase-1/04-rbac-permission-matrix.md)

| Field | Type | NN | Default / Constraint |
|---|---|---|---|
| code | text | ✔ | PK, CHECK `~ '^[a-z_]+(\.[a-z_]+)+$'` |
| description_th | text | ✔ | |
| data_class | text | | CHECK (D1, D2, D3, D4) |

ตารางนี้มีแค่ `created_at`

**`app.role_permissions`**

| Field | Type | NN | Default / Constraint |
|---|---|---|---|
| role_id | uuid | ✔ | FK→roles CASCADE |
| permission_code | text | ✔ | FK→permissions RESTRICT |

PK (role_id, permission_code) และ index (permission_code) ตารางนี้มีแค่ `created_at`

**`app.user_roles`**: การมอบบทบาทพร้อมขอบเขต

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| user_id | uuid | ✔ | FK→users CASCADE | |
| role_id | uuid | ✔ | FK→roles RESTRICT | |
| scope_kind | text | ✔ | CHECK (system, hospital, unit) | ขอบเขตของการมอบครั้งนี้ |
| hospital_id | uuid | | FK→hospitals RESTRICT | CHECK: null เมื่อ scope_kind = system เท่านั้น |
| scope_unit_id | uuid | | FK (scope_unit_id, hospital_id)→organizational_units(id, hospital_id) RESTRICT | ครอบคลุมหน่วยนี้และหน่วยย่อยทั้งหมด CHECK: มีค่าเมื่อ scope_kind = unit เท่านั้น |
| granted_by_user_id | uuid | | FK→users SET NULL | |
| granted_at | timestamptz | ✔ | now() | |
| expires_at | timestamptz | | | |
| revoked_at | timestamptz | | | |
| reason | text | | | |

Index และ constraint:
- unique index (user_id, role_id, hospital_id, scope_unit_id) NULLS NOT DISTINCT WHERE revoked_at IS NULL
- index (user_id), (role_id), (hospital_id), (scope_unit_id), (granted_by_user_id)
- trigger ตรวจว่า `scope_kind` อยู่ใน `roles.allowed_scope_kinds` และ `BREAK_GLASS` มี `reason` กับ `expires_at` ไม่เกิน 1 ชั่วโมง

### 3.7 Audit และ Import

**`audit.audit_logs`**: แบ่ง partition รายเดือน `PARTITION BY RANGE (occurred_at)` ตารางนี้ไม่มี `updated_at`

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | bigint | ✔ | GENERATED ALWAYS AS IDENTITY | |
| occurred_at | timestamptz | ✔ | now() | partition key, PK คือ (id, occurred_at) |
| hospital_id | uuid | | | ไม่มี FK |
| actor_user_id | uuid | | | ไม่มี FK |
| actor_session_id | uuid | | | |
| action | text | ✔ | CHECK (insert, update, delete, read_personal, reveal_national_id, download_document, export, import_confirm, login_success, login_failure, logout, session_revoke, password_reset, role_grant, role_revoke, break_glass_activate, permission_denied) | |
| entity_type | text | ✔ | | เช่น `staff` หรือ `staff_personal_details` |
| entity_id | uuid | | | |
| changes | jsonb | | | รูปแบบ `{"col": {"old": …, "new": …}}` คอลัมน์ D3/D4 จะเป็น `"[REDACTED]"` |
| context | jsonb | | | เหตุผล, ตัวกรองตอน export, จำนวนแถว |
| request_id | uuid | | | |
| ip_address | inet | | | |
| user_agent | text | | | |

index (entity_type, entity_id, occurred_at DESC), (actor_user_id, occurred_at DESC), (hospital_id, occurred_at DESC) และ `app_user` ไม่มีสิทธิ์ UPDATE หรือ DELETE

**`app.import_jobs`**

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| hospital_id | uuid | ✔ | FK→hospitals RESTRICT | |
| import_kind | text | ✔ | CHECK (staff_basic, …) | ชนิดที่รองรับขึ้นกับ Q-11 |
| file_format | text | ✔ | CHECK (xlsx, csv) | |
| storage_key | text | ✔ | | |
| original_filename | text | ✔ | | |
| file_sha256 | bytea | ✔ | | ใช้ตรวจการอัปโหลดไฟล์ซ้ำ |
| detected_encoding | text | | | เช่น utf-8 หรือ windows-874 |
| mode | text | ✔ | CHECK (insert_only, upsert_by_staff_code) | |
| status | text | ✔ | CHECK (uploaded, validating, validated, failed, confirmed, committing, completed, cancelled, expired) | |
| total_rows / valid_rows / warning_rows / error_rows | integer | ✔ | 0 | |
| created_by_user_id | uuid | ✔ | FK→users RESTRICT | ผู้อัปโหลด |
| confirmed_by_user_id | uuid | | FK→users RESTRICT | ผู้ยืนยัน (Q-16) |
| validated_at / confirmed_at / completed_at | timestamptz | | | |
| purge_after | timestamptz | ✔ | | กำหนดเวลาลบไฟล์และข้อมูลดิบ |
| summary | jsonb | | | |
| failure_message | text | | | |
| row_version | integer | ✔ | 1 | |

index (hospital_id, created_at DESC), (status, created_at) WHERE status IN ('uploaded', 'confirmed'), (created_by_user_id), (confirmed_by_user_id)

**`app.import_job_rows`**: ตารางนี้ไม่มี `updated_at`

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | bigint | ✔ | GENERATED ALWAYS AS IDENTITY PK | |
| job_id | uuid | ✔ | FK→import_jobs CASCADE | |
| row_number | integer | ✔ | UQ (job_id, row_number) | |
| raw_data | jsonb | ✔ | | **มีข้อมูลส่วนบุคคล** ระบบลบเมื่อถึง `purge_after` |
| normalized_data | jsonb | | | |
| status | text | ✔ | CHECK (valid, warning, error, duplicate, skipped, committed) | |
| messages | jsonb | ✔ | `'[]'` | รายการข้อผิดพลาดและคำเตือนเป็นภาษาไทย |
| matched_staff_id | uuid | | FK→staff SET NULL | |

index (job_id, status, row_number), (matched_staff_id)

## 4. ความสัมพันธ์ระหว่างตาราง

| Parent | Child.FK | Cardinality | ON DELETE | หมายเหตุ |
|---|---|---|---|---|
| hospitals | unit_types, organizational_units, staff_types, professional_types, positions, skills, staff, import_jobs (.hospital_id) | 1:N | RESTRICT | ทุกอย่างผูกกับโรงพยาบาล |
| unit_types | organizational_units.unit_type_id | 1:N | RESTRICT | composite FK บังคับให้อยู่โรงพยาบาลเดียวกัน |
| organizational_units | organizational_units.parent_unit_id | 1:N (self) | RESTRICT | โครงสร้างต้นไม้ |
| organizational_units | organizational_unit_paths.ancestor_unit_id และ descendant_unit_id | 1:N ×2 | CASCADE | ข้อมูลที่คำนวณจากต้นไม้ |
| professional_types | professional_types.parent_type_id | 1:N (self) | RESTRICT | กลุ่มสายงาน |
| professional_types | positions, staff, professional_licenses (.professional_type_id) | 1:N | RESTRICT | |
| organizational_units / positions / staff_types | staff.current_unit_id / current_position_id / current_staff_type_id | 1:N | RESTRICT | trigger คำนวณให้ |
| staff | staff_personal_details.staff_id | 1:0..1 | CASCADE | |
| staff | staff_contacts, employment_records, staff_assignments, education_records, professional_licenses, training_records, staff_documents (.staff_id) | 1:N | CASCADE | CASCADE ใช้ได้เฉพาะขั้นตอนลบข้อมูลตามคำขอภายใต้ PDPA ส่วน `app_user` ไม่มีสิทธิ์ DELETE ตาราง staff |
| staff_types | employment_records.staff_type_id | 1:N | RESTRICT | |
| employment_records | staff_assignments.(employment_record_id, staff_id) | 1:N | RESTRICT | composite FK บังคับให้เป็นคนเดียวกัน ส่วนการลบบุคลากรแบบ CASCADE ยังทำได้ (B1, B2) |
| organizational_units | staff_assignments.unit_id | 1:N | RESTRICT | **ปกป้องประวัติ**: หน่วยงานที่มีประวัติอ้างถึงลบไม่ได้ ทำได้แค่ปิดใช้งาน |
| positions | staff_assignments.position_id | 1:N | RESTRICT | |
| staff_documents | education_records, professional_licenses, training_records (.evidence_document_id) | 1:N | SET NULL | |
| staff ↔ skills | staff_skills | M:N | CASCADE / RESTRICT | |
| staff | users.staff_id | 1:0..1 | SET NULL | บัญชีแยกจากบุคลากร |
| hospitals | users.default_hospital_id | 1:N | SET NULL | |
| users | user_sessions.user_id | 1:N | CASCADE | |
| users ↔ roles | user_roles | M:N พร้อมขอบเขต | CASCADE / RESTRICT | |
| hospitals / organizational_units | user_roles.hospital_id / scope_unit_id | 1:N | RESTRICT | |
| users | user_roles.granted_by_user_id | 1:N | SET NULL | |
| roles ↔ permissions | role_permissions | M:N | CASCADE / RESTRICT | |
| users | import_jobs.created_by_user_id / confirmed_by_user_id | 1:N | RESTRICT | |
| import_jobs | import_job_rows.job_id | 1:N | CASCADE | |
| staff | import_job_rows.matched_staff_id | 1:N | SET NULL | |
| — | audit.audit_logs | — | ไม่มี FK | ตั้งใจไม่ผูก |

## 5. แผน Index

Constraint แบบ UNIQUE และ PRIMARY KEY สร้าง index ให้อยู่แล้ว ตารางนี้จึงระบุเฉพาะที่ต้องสร้างเพิ่ม ทุก FK ต้องมี index ที่ขึ้นต้นด้วยคอลัมน์ของ FK นั้น (skill `schema-foreign-key-indexes`) ยืนยันขั้นสุดท้ายด้วย `EXPLAIN (ANALYZE, BUFFERS)` ที่ 20k และ 100k คนใน Phase 3

| ตาราง | Index | ใช้กับ |
|---|---|---|
| `organizational_units` | `(parent_unit_id, hospital_id)`, `(unit_type_id, hospital_id)` | หน่วยลูก, FK |
| `organizational_units` | unique `(hospital_id) WHERE parent_unit_id IS NULL` | หน่วยรากเดียว |
| `organizational_units` | unique `(hospital_id, parent_unit_id, name_th) NULLS NOT DISTINCT WHERE status = 'active'` | ชื่อพี่น้องไม่ซ้ำ |
| `organizational_unit_paths` | `(descendant_unit_id, depth)`, `(hospital_id)` | breadcrumb, ตรวจขอบเขต, นับคน |
| `professional_types`, `positions` | `(parent_type_id, hospital_id)`, `(professional_type_id, hospital_id)` | FK |
| `staff` | `(hospital_id, first_name_th, last_name_th, id) WHERE deleted_at IS NULL` | เรียงตามชื่อแบบ keyset |
| `staff` | `(hospital_id, updated_at DESC, id DESC) WHERE deleted_at IS NULL` | เรียงตามวันที่แก้ไข (Phase 1 §7 ระบุว่าเรียงได้แต่ไม่ได้ให้ index ไว้) |
| `staff` | GIN `(search_text gin_trgm_ops) WHERE deleted_at IS NULL` | ค้นบางส่วนของคำ |
| `staff` | `(current_unit_id, hospital_id)`, `(current_position_id, hospital_id)`, `(current_staff_type_id, hospital_id)`, `(professional_type_id, hospital_id)` | ตัวกรอง, FK, Dashboard |
| `staff_contacts` | `(staff_id)`, unique `(staff_id, contact_type) WHERE is_primary` | โปรไฟล์ |
| `employment_records` | unique `(staff_id) WHERE end_date IS NULL`, `(staff_id, start_date DESC)`, `(staff_type_id, hospital_id)` | การจ้างงานปัจจุบัน, ประวัติ, FK |
| `staff_assignments` | unique `(staff_id) WHERE assignment_kind = 'primary' AND end_date IS NULL` | สังกัดปัจจุบัน |
| `staff_assignments` | unique `(unit_id) WHERE unit_role IN ('head', 'acting_head') AND end_date IS NULL` | หัวหน้าหนึ่งคนต่อหน่วย |
| `staff_assignments` | `(staff_id, start_date DESC)`, `(unit_id, end_date)`, `(position_id, hospital_id)`, `(employment_record_id, staff_id)` | ประวัติ, ตรวจขอบเขต, FK |
| `education_records`, `professional_licenses`, `training_records` | `(staff_id, …)` และ `(evidence_document_id, staff_id)` | โปรไฟล์, FK |
| `professional_licenses` | `(expiry_date) WHERE administrative_status = 'active' AND expiry_date IS NOT NULL`, `(professional_type_id, hospital_id)` | ใบอนุญาตใกล้หมดอายุ, FK |
| `staff_skills` | `(skill_id, hospital_id)` | FK |
| `user_sessions` | `(user_id)`, `(absolute_expires_at)` | รายการ session, ล้างของหมดอายุ |
| `user_roles` | `(user_id) WHERE revoked_at IS NULL`, `(role_id)`, `(hospital_id)`, `(scope_unit_id, hospital_id)`, `(granted_by_user_id)` | โหลดสิทธิ์ทุก request, FK |
| `role_permissions` | `(permission_code)` | FK |
| `audit_logs` (ทุก partition) | `(entity_type, entity_id, occurred_at DESC)`, `(actor_user_id, occurred_at DESC)`, `(hospital_id, occurred_at DESC)` | ค้น audit |
| `import_jobs` | `(hospital_id, created_at DESC)`, `(status, created_at) WHERE status IN ('uploaded', 'confirmed')`, `(created_by_user_id)`, `(confirmed_by_user_id)` | ประวัติ, คิวงาน, FK |
| `import_job_rows` | `(job_id, status, row_number)`, `(matched_staff_id)` | Preview, FK |
