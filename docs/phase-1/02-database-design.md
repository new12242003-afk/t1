# 02 — Database Design: ER Diagram, Schema และความสัมพันธ์

> Phase 1 · ร่างเพื่อให้ผู้ใช้ตรวจ · 2026-12-20 · ส่งมอบข้อ 2, 3 และ 4
> ฐานข้อมูลคือ Supabase PostgreSQL ต้องตรวจเวอร์ชันและ extension ก่อนตามรายการ V-01 และ V-02 ใน [00](00-analysis-and-assumptions.md) ส่วนรายละเอียดโครงสร้างหน่วยงานอยู่ใน [03](03-organization-hierarchy.md)

## 1. หลักการออกแบบ

| หลักการ | ที่มา |
|---|---|
| ชื่อ table และ column ใช้ snake_case ตัวพิมพ์เล็กทั้งหมด ไม่ใส่ quote | skill `schema-lowercase-identifiers` |
| ใช้ `text` แทน `varchar(n)` และใช้ CHECK เมื่อต้องจำกัดรูปแบบ, ใช้ `timestamptz` กับเวลา, `date` กับวันที่ (ค.ศ.) และ `numeric` กับเงิน | skill `schema-data-types` |
| PK ของข้อมูลหลักเป็น **UUIDv7**, ตาราง log และ staging ใช้ `bigint identity`, ส่วน `permissions` ใช้ code เป็น PK | ข้อกำหนด v2 §4 และ skill `schema-primary-keys` (S-2) |
| สร้าง index ให้ทุก FK | skill `schema-foreign-key-indexes` |
| สถานะที่ระบบกำหนดเองใช้ `text` + CHECK ส่วนหมวดหมู่ที่โรงพยาบาลกำหนดเองใช้ lookup table ไม่ hardcode | ข้อกำหนด v2 §3 และ v1 §4.3 |
| แยกข้อมูลแต่ละประเภทเป็นตารางของตัวเอง ไม่รวมไว้ใน `staff` ตารางเดียว และแยกข้อมูล D3/D4 ไปไว้ในตารางที่จำกัดสิทธิ์ | ข้อกำหนด v1 §5 และ v2 §7 |
| ทุกตารางมี `created_at` และ `updated_at` (ตั้งค่าด้วย trigger) ส่วน**ผู้แก้ไข**เก็บใน `audit.audit_logs` ที่เดียว ไม่เก็บซ้ำในแต่ละแถว | ให้มีแหล่งข้อมูลจริงเพียงแห่งเดียว |
| ข้อมูลที่ผู้ใช้แก้ไขพร้อมกันได้มี `row_version` สำหรับ optimistic locking | §8 |
| Migration ต้องรันซ้ำได้ เช่นใช้ DO block ตรวจก่อนเพิ่ม constraint | skill `schema-constraints` |

## 2. Schema และ Role (สรุป)

| Schema | เนื้อหา | การเข้าถึง |
|---|---|---|
| `app` | ตารางธุรกิจทั้งหมด | role `app_user` ผ่าน RLS |
| `app_private` | ฟังก์ชันช่วยของ RLS และ trigger แบบ `SECURITY DEFINER` | ไม่มีสิทธิ์ EXECUTE โดยตรง |
| `audit` | `audit_logs` แบ่ง partition รายเดือน | `app_user` ทำได้แค่ INSERT และ SELECT |

ทั้งสาม schema ไม่ expose ผ่าน Supabase Data API (V-06) รายละเอียดของ DB role และ RLS อยู่ใน [07 §4](07-security-design.md)

## 3. ER Diagram

### 3.1 โครงสร้างองค์กร บุคลากร และประวัติ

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
    staff ||--o{ compensation_records : "เงินเดือน Q-05"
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

หมายเหตุ: `staff.current_unit_id`, `current_position_id` และ `current_staff_type_id` เป็นค่าที่ trigger คำนวณจากประวัติ (§4.3) ไม่ได้วาดไว้ในแผนภาพเพื่อให้อ่านง่าย

### 3.2 บัญชีผู้ใช้ สิทธิ์ Audit และ Import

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

## 4. Schema: Field และ Data Type

สัญลักษณ์: **PK** primary key · **FK→** foreign key · **UQ** unique · **NN** not null
ทุกตารางที่ไม่ได้ระบุเป็นอย่างอื่นมี `created_at timestamptz NN default now()` และ `updated_at timestamptz NN default now()` ซึ่ง trigger อัปเดตให้ ตารางด้านล่างจะไม่ระบุสองคอลัมน์นี้ซ้ำ

### 4.1 องค์กร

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

**`app.organizational_unit_paths`** (closure table): มีแค่ trigger ที่เขียนตารางนี้ได้ รายละเอียดอยู่ใน [03](03-organization-hierarchy.md)

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| hospital_id | uuid | ✔ | FK→hospitals | |
| ancestor_unit_id | uuid | ✔ | FK→organizational_units CASCADE | |
| descendant_unit_id | uuid | ✔ | FK→organizational_units CASCADE | |
| depth | smallint | ✔ | CHECK (depth >= 0) | 0 หมายถึงตัวเอง |

PK (ancestor_unit_id, descendant_unit_id) และ index (descendant_unit_id, depth), (hospital_id) ตารางนี้ไม่มี `updated_at`

### 4.2 ข้อมูลหลัก (Master data ต่อโรงพยาบาล)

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

**`app.professional_types`** (วิชาชีพและสายงาน: แพทย์ การพยาบาล สหวิชาชีพ และสายสนับสนุน)

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| hospital_id | uuid | ✔ | FK→hospitals RESTRICT | |
| parent_type_id | uuid | | FK→professional_types RESTRICT | ใช้จัดกลุ่ม เช่น "สายการพยาบาล" อยู่เหนือ "พยาบาลวิชาชีพ" |
| code | text | ✔ | UQ (hospital_id, code) | |
| name_th | text | ✔ | | |
| name_en | text | | | |
| requires_license | boolean | ✔ | false | ใช้เตือนเมื่อยังไม่มีใบอนุญาต |
| sort_order | smallint | ✔ | 0 | |
| is_active | boolean | ✔ | true | |

**`app.positions`**

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| hospital_id | uuid | ✔ | FK→hospitals RESTRICT | |
| code | text | | UQ (hospital_id, code) | |
| name_th | text | ✔ | | |
| name_en | text | | | |
| position_level | text | | | ระดับตำแหน่ง เช่น ปฏิบัติการ หรือ ชำนาญการ |
| professional_type_id | uuid | | FK→professional_types RESTRICT | |
| sort_order | smallint | ✔ | 0 | |
| is_active | boolean | ✔ | true | |

เพิ่ม UQ (hospital_id, name_th, position_level) NULLS NOT DISTINCT

**`app.skills`**

| Field | Type | NN | Default / Constraint |
|---|---|---|---|
| id | uuid | ✔ | PK |
| hospital_id | uuid | ✔ | FK→hospitals RESTRICT |
| name_th | text | ✔ | UQ (hospital_id, name_th) |
| name_en | text | | |
| category | text | | |
| is_active | boolean | ✔ | true |

### 4.3 บุคลากร

**`app.staff`**: ข้อมูลระดับ D1 ใช้ทำรายชื่อและค้นหา

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| hospital_id | uuid | ✔ | FK→hospitals RESTRICT | |
| staff_code | text COLLATE "C" | ✔ | UQ (hospital_id, staff_code), CHECK `~ '^[A-Za-z0-9._-]{1,32}$'` | รหัสบุคลากร ใช้ collation C เพื่อให้ค้นแบบขึ้นต้นด้วยใช้ index ได้ |
| name_prefix_th | text | | | คำนำหน้า เช่น นาย นพ. พญ. |
| first_name_th | text | ✔ | CHECK ความยาว 1–100 | collation ไทยแบบ ICU (V-02) |
| last_name_th | text | ✔ | CHECK ความยาว 1–100 | |
| name_prefix_en | text | | | |
| first_name_en | text | | | |
| last_name_en | text | | | |
| professional_type_id | uuid | | FK→professional_types RESTRICT | วิชาชีพหลัก |
| current_unit_id | uuid | | FK→organizational_units RESTRICT | **คำนวณโดย trigger** จาก assignment หลักที่ยังเปิดอยู่ |
| current_position_id | uuid | | FK→positions RESTRICT | คำนวณโดย trigger |
| current_staff_type_id | uuid | | FK→staff_types RESTRICT | คำนวณโดย trigger จาก employment record ที่ยังเปิดอยู่ |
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

### 4.4 การจ้างงานและประวัติตำแหน่ง/หน่วยงาน

**`app.employment_records`**: ช่วงการจ้างงานกับโรงพยาบาล

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| staff_id | uuid | ✔ | FK→staff CASCADE | |
| staff_type_id | uuid | ✔ | FK→staff_types RESTRICT | ประเภทบุคลากรในช่วงนั้น |
| start_date | date | ✔ | | |
| end_date | date | | CHECK (end_date >= start_date) | ค่า null หมายถึงยังจ้างอยู่ |
| end_reason | text | | CHECK (resigned, retired, contract_ended, transferred_out, terminated, deceased, other) | |
| appointment_order_ref | text | | | เลขที่คำสั่ง |
| notes | text | | | |

มี unique index (staff_id) WHERE end_date IS NULL (เปิดได้ทีละหนึ่งรายการ, A-06) และ index (staff_id, start_date DESC), (staff_type_id)

**`app.staff_assignments`**: ประวัติตำแหน่งและหน่วยงาน รวมถึงหัวหน้าหน่วยงาน

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| staff_id | uuid | ✔ | FK→staff CASCADE | |
| employment_record_id | uuid | ✔ | FK→employment_records RESTRICT | |
| unit_id | uuid | ✔ | FK→organizational_units RESTRICT | ป้องกันไม่ให้ประวัติเสียหายเมื่อแก้โครงสร้าง |
| position_id | uuid | | FK→positions RESTRICT | |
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

Trigger ตรวจ 3 เรื่อง:
1. หน่วยงานต้องยังใช้งานอยู่ตอนเปิด assignment ใหม่
2. บุคลากรและหน่วยงานต้องอยู่โรงพยาบาลเดียวกัน
3. ช่วงเวลาของสังกัดหลักต้องไม่ทับกัน ถ้ามี `btree_gist` ให้ใช้ exclusion constraint แทน (V-02)

**`app.compensation_records`** (D4): รอคำตอบ Q-05 จะสร้างตารางนี้ก็ต่อเมื่อยืนยันว่าต้องเก็บเงินเดือน

| Field | Type | NN | Default / Constraint |
|---|---|---|---|
| id | uuid | ✔ | PK |
| staff_id | uuid | ✔ | FK→staff CASCADE |
| effective_date | date | ✔ | |
| salary_amount | numeric(12,2) | ✔ | CHECK (>= 0) |
| salary_step | text | | |
| allowance_amount | numeric(12,2) | | CHECK (>= 0) |
| currency | text | ✔ | `'THB'` CHECK `~ '^[A-Z]{3}$'` |
| reference | text | | |

index (staff_id, effective_date DESC)

### 4.5 คุณวุฒิ ทักษะ และเอกสาร (หลายรายการต่อคน)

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
| evidence_document_id | uuid | | FK→staff_documents SET NULL | |

มี unique index (staff_id) WHERE is_highest และ index (staff_id), (evidence_document_id)

**`app.professional_licenses`**

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| staff_id | uuid | ✔ | FK→staff CASCADE | |
| professional_type_id | uuid | | FK→professional_types RESTRICT | |
| license_name | text | ✔ | | |
| license_number | text | ✔ | | |
| issuing_body | text | ✔ | | เช่น สภาวิชาชีพ |
| issued_date | date | | | |
| expiry_date | date | | CHECK (expiry_date >= issued_date) | สถานะ "หมดอายุ" คำนวณจากวันที่นี้ ไม่เก็บซ้ำ |
| administrative_status | text | ✔ | `'active'` CHECK (active, suspended, revoked) | |
| verified_at | timestamptz | | | |
| evidence_document_id | uuid | | FK→staff_documents SET NULL | |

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
| evidence_document_id | uuid | | FK→staff_documents SET NULL | |

index (staff_id, start_date DESC), (evidence_document_id)

**`app.staff_skills`** (M:N)

| Field | Type | NN | Default / Constraint |
|---|---|---|---|
| staff_id | uuid | ✔ | FK→staff CASCADE |
| skill_id | uuid | ✔ | FK→skills RESTRICT |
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

index (staff_id)

### 4.6 บัญชีผู้ใช้และสิทธิ์

ตารางกลุ่มนี้ออกแบบตาม Q-01 ทางเลือก (ก) คือให้ Rust จัดการ Login เอง

**`app.users`**: แยกจาก `staff` ตามข้อกำหนด

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | uuid | ✔ | PK | |
| username | text | ✔ | UQ, CHECK ตัวพิมพ์เล็กทั้งหมด `~ '^[a-z0-9._-]{3,64}$'` | |
| email | text | | UQ, CHECK ตัวพิมพ์เล็ก | |
| display_name | text | ✔ | | |
| staff_id | uuid | | UQ, FK→staff SET NULL | บัญชี service หรือ IT อาจไม่ผูกกับบุคลากร |
| default_hospital_id | uuid | | FK→hospitals SET NULL | |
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
| code | text | ✔ | UQ, CHECK `~ '^[A-Z_]{3,40}$'` | SUPER_ADMIN, HR_ADMIN, HR_STAFF, DEPARTMENT_ADMIN, DEPARTMENT_STAFF, VIEWER |
| name_th | text | ✔ | | |
| description | text | | | |
| scope_kind | text | ✔ | CHECK (system, hospital, unit) | ชนิดของขอบเขตที่ต้องระบุตอนมอบบทบาท |
| is_builtin | boolean | ✔ | false | บทบาทในตัวลบไม่ได้ |

**`app.permissions`**: ใช้ code เป็น PK เพราะสิทธิ์ถูกนิยามในโค้ดและต้องคงที่ (S-2) รายการสิทธิ์ทั้งหมดอยู่ใน [04](04-rbac-permission-matrix.md)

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
| hospital_id | uuid | | FK→hospitals RESTRICT | ค่า null ใช้ได้เฉพาะ scope_kind = system |
| scope_unit_id | uuid | | FK (scope_unit_id, hospital_id)→organizational_units(id, hospital_id) RESTRICT | ครอบคลุมหน่วยนี้และหน่วยย่อยทั้งหมด |
| granted_by_user_id | uuid | | FK→users SET NULL | |
| granted_at | timestamptz | ✔ | now() | |
| expires_at | timestamptz | | | |
| revoked_at | timestamptz | | | |
| reason | text | | | |

Index และ constraint:
- unique index (user_id, role_id, hospital_id, scope_unit_id) NULLS NOT DISTINCT WHERE revoked_at IS NULL
- index (user_id), (role_id), (hospital_id), (scope_unit_id), (granted_by_user_id)
- trigger ตรวจว่า `hospital_id` และ `scope_unit_id` ตรงกับ `roles.scope_kind`

### 4.7 Audit และ Import

**`audit.audit_logs`**: แบ่ง partition รายเดือน `PARTITION BY RANGE (occurred_at)` ตารางนี้ไม่มี `updated_at`

| Field | Type | NN | Default / Constraint | หมายเหตุ |
|---|---|---|---|---|
| id | bigint | ✔ | GENERATED ALWAYS AS IDENTITY | |
| occurred_at | timestamptz | ✔ | now() | partition key, PK คือ (id, occurred_at) |
| hospital_id | uuid | | | ไม่มี FK |
| actor_user_id | uuid | | | ไม่มี FK |
| actor_session_id | uuid | | | |
| action | text | ✔ | CHECK (insert, update, delete, read_personal, reveal_national_id, read_compensation, download_document, export, import_confirm, login_success, login_failure, logout, session_revoke, password_reset, role_grant, role_revoke, permission_denied) | |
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

## 5. ความสัมพันธ์ระหว่างตาราง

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
| staff | staff_contacts, employment_records, staff_assignments, education_records, professional_licenses, training_records, staff_documents, compensation_records (.staff_id) | 1:N | CASCADE | CASCADE ใช้ได้เฉพาะขั้นตอนลบข้อมูลตามคำขอภายใต้ PDPA ส่วน `app_user` ไม่มีสิทธิ์ DELETE ตาราง staff |
| staff_types | employment_records.staff_type_id | 1:N | RESTRICT | |
| employment_records | staff_assignments.employment_record_id | 1:N | RESTRICT | |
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

## 6. Index และการค้นหา

### 6.1 Index หลัก (ชุดเริ่มต้น ยืนยันขั้นสุดท้ายด้วย EXPLAIN ANALYZE ใน Phase 3)

| ตาราง | Index | ใช้กับ |
|---|---|---|
| staff | UQ (hospital_id, staff_code) โดย staff_code เป็น collation "C" | ค้นรหัสแบบตรงตัวหรือขึ้นต้นด้วย และป้องกันรหัสซ้ำ |
| staff | (hospital_id, first_name_th, last_name_th, id) WHERE deleted_at IS NULL | เรียงตามชื่อด้วย keyset |
| staff | GIN (search_text gin_trgm_ops) WHERE deleted_at IS NULL | ค้นบางส่วนของคำ |
| staff | (current_unit_id), (current_position_id), (current_staff_type_id), (professional_type_id) | ตัวกรองและ FK |
| organizational_unit_paths | PK (ancestor, descendant) และ (descendant_unit_id, depth) | หา subtree และ breadcrumb |
| staff_assignments | partial unique (staff_id) และ (unit_id) และ (unit_id, end_date) | สังกัดปัจจุบัน หัวหน้า และประวัติ |
| professional_licenses | (expiry_date) แบบ partial | รายงานใบอนุญาตใกล้หมดอายุ |
| audit_logs | (entity_type, entity_id, occurred_at DESC) | ประวัติการแก้ไขรายบุคคล |

### 6.2 คอลัมน์ `search_text`

trigger สร้างค่านี้จาก `staff_code`, คำนำหน้า, ชื่อและนามสกุลภาษาไทยและอังกฤษ, ชื่อตำแหน่งปัจจุบัน, ชื่อหน่วยงานปัจจุบัน และชื่อวิชาชีพ
- เมื่อแก้ `staff` หรือ `staff_assignments` ระบบคำนวณใหม่เฉพาะคนนั้น
- เมื่อเปลี่ยนชื่อตำแหน่ง หน่วยงาน หรือวิชาชีพ ระบบคำนวณใหม่เป็นชุดเฉพาะคนที่เกี่ยวข้อง

ข้อความถูก normalize ด้วยฟังก์ชันเดียวกันทั้งตอนเขียนและตอนค้น จึงมีกฎ normalize อยู่ที่เดียว:

```sql
create function app.search_normalize(input text) returns text
language sql stable parallel safe
as $$
  -- NFKC → ตัวพิมพ์เล็ก → เลขไทยเป็นเลขอารบิก → ลบ zero-width space → ยุบช่องว่างซ้ำ
  select trim(regexp_replace(
           translate(lower(normalize(coalesce(input, ''), NFKC)),
                     '๐๑๒๓๔๕๖๗๘๙' || chr(8203),
                     '0123456789'),
           '\s+', ' ', 'g'));
$$;

create function app.search_like_pattern(term text) returns text
language sql stable parallel safe
as $$
  -- escape อักขระพิเศษของ LIKE หลัง normalize แล้ว
  select '%' || replace(replace(replace(app.search_normalize(term),
           '\', '\\'), '%', '\%'), '_', '\_') || '%';
$$;
```

ยังต้องทดสอบใน Phase 2 ว่า NFKC รวม "ำ" (U+0E33) กับ "ํา" (U+0E4D U+0E32) ที่พิมพ์ต่างกันแต่หน้าตาเหมือนกันให้เป็นแบบเดียวกันหรือไม่

### 6.3 ตัวอย่าง query (ค้นหา + ตัวกรอง + keyset)

```sql
select s.id, s.staff_code, s.name_prefix_th, s.first_name_th, s.last_name_th,
       s.current_position_id, s.current_unit_id, s.current_staff_type_id
from app.staff s
where s.hospital_id = $1
  and s.deleted_at is null
  and s.status = 'active'
  and s.search_text like app.search_like_pattern($2)        -- คำที่ 1
  and s.search_text like app.search_like_pattern($3)        -- คำที่ 2 (ถ้ามี)
  and s.current_unit_id in (select p.descendant_unit_id
                            from app.organizational_unit_paths p
                            where p.ancestor_unit_id = $4)  -- ตัวกรองหน่วยงาน ครอบคลุม subtree
  and s.current_staff_type_id = $5                          -- ตัวกรองประเภทบุคลากร
  and (s.first_name_th, s.last_name_th, s.id) > ($6, $7, $8) -- cursor
order by s.first_name_th, s.last_name_th, s.id
limit 25;
```

Rust สร้าง query นี้ด้วย `QueryBuilder` โดยใส่เงื่อนไขเฉพาะตัวกรองที่ผู้ใช้ส่งมาจริง ไม่ใช้รูปแบบ `($x is null or …)` เพราะทำให้ planner เลือก index ได้ไม่ดี ส่วนข้อความค้นหาจะถูกแยกเป็นคำตามช่องว่าง ไม่เกิน 5 คำ

### 6.4 การเรียงชื่อภาษาไทย

collation แบบ C หรือ libc เรียงตาม code point ทำให้ชื่อที่ขึ้นต้นด้วยสระหน้า (เ แ โ ใ ไ) ไปอยู่ท้ายรายการ ซึ่งผิดจากลำดับในพจนานุกรม จึงต้องใช้ ICU collation ภาษาไทย เช่น `create collation app.th_icu (provider = icu, locale = 'th-TH')` กับคอลัมน์ชื่อ ต้องตรวจก่อนว่า Supabase มี ICU (V-02)

### 6.5 แผนสำรองถ้า trigram กับภาษาไทยไม่ดีพอ

เอกสาร pg_trgm บอกว่า *"ignores non-word characters (non-alphanumerics)"* และ *"a pattern with no extractable trigrams will degenerate to a full-index scan"* ถ้าทดสอบแล้วพบว่าสระหรือวรรณยุกต์ถูกตัดทิ้ง ผลค้นหายังถูกต้อง เพราะ LIKE ตรวจข้อความจริงซ้ำอีกครั้ง แต่ index จะคัดกรองได้น้อยลง ให้เลือกแผนตามลำดับนี้:

1. ถ้าวัดที่ 20k และ 100k แถวแล้วยังได้ตามเป้า NFR-01 ใช้ต่อได้ เพราะข้อมูลมีขนาดเล็ก
2. เพิ่มคอลัมน์ `search_text_base` ที่ตัดวรรณยุกต์ออก ใช้สำหรับค้นแบบหยาบ
3. คำค้น 1–2 ตัวอักษร ให้ค้นแบบขึ้นต้นด้วยบนชื่อผ่าน B-tree แทน trigram
4. Search engine ภายนอก ต้องได้รับอนุญาตก่อน เพราะเป็นการเปลี่ยน stack

### 6.6 แผนตรวจ Performance

ใช้ข้อมูลสมมติขนาด 20k และ 100k คน วัด 5 กรณี คือ ค้นหา 1 คำ, ค้นหา 2 คำ, ค้นรหัสแบบขึ้นต้นด้วย, ใช้ตัวกรอง subtree ร่วมกับประเภทบุคลากร และใช้ cursor หน้าลึก บันทึกผล `EXPLAIN (ANALYZE, BUFFERS)` ไว้ที่ `docs/phase-3/query-plans.md` (skill `monitor-explain-analyze`)

## 7. Pagination

- ใช้ keyset (skill `data-pagination`) โดย cursor คือค่า sort key กับ `id` ของแถวสุดท้าย เข้ารหัสเป็น base64url และใส่ hash ของชุดตัวกรองไว้ด้วย ถ้า cursor ไม่ตรงกับตัวกรองปัจจุบัน API ตอบ 400
- `limit` ค่าเริ่มต้น 25 สูงสุด 100
- จำนวนทั้งหมดใช้ `count(*)` ด้วยตัวกรองเดียวกัน และรันขนานกับ query หลักบนอีก connection
- ลำดับที่เรียงได้: ชื่อ, รหัสบุคลากร และวันที่แก้ไขล่าสุด ทุกแบบมี index รองรับ

## 8. Transaction และ Concurrency

| การทำงาน | สิ่งที่อยู่ใน transaction เดียวกัน |
|---|---|
| เพิ่มบุคลากร | staff + personal details + employment record + primary assignment + contacts |
| ย้ายหน่วยงานหรือเปลี่ยนตำแหน่ง | ปิด assignment หลักเดิม + เปิดรายการใหม่ แล้ว trigger อัปเดต `staff.current_*` และ `search_text` |
| ปิดใช้งานบุคลากร | เปลี่ยน status + ปิด employment record + ปิด assignment ที่ยังเปิดอยู่ |
| ย้ายหน่วยงานในผังองค์กร | `pg_advisory_xact_lock` ต่อโรงพยาบาล + แก้ parent ซึ่ง trigger จะเชื่อม closure ใหม่ ([03](03-organization-hierarchy.md)) |
| บันทึกข้อมูล Import | ทั้งไฟล์สำเร็จทั้งหมดหรือไม่บันทึกเลย จำกัดไม่เกิน 5,000 แถวต่อไฟล์ จะวัดผลและปรับค่าใน Phase 7 |

- **Optimistic locking:** ใช้ `UPDATE … SET …, row_version = row_version + 1 WHERE id = $1 AND row_version = $2` ถ้าไม่มีแถวถูกแก้ API ตอบ 412
- Transaction ต้องสั้น ห้ามทำ I/O ภายนอกระหว่าง transaction ไฟล์ต้องอัปโหลดให้เสร็จก่อนเริ่ม transaction ถ้า transaction ล้มเหลว job ล้างข้อมูลจะลบไฟล์ที่ค้างอยู่ (skill `lock-short-transactions`)
- เมื่อแก้ข้อมูลหลายคนพร้อมกัน ให้ lock แถวตามลำดับ id เสมอ (skill `lock-deadlock-prevention`)

## 9. การป้องกันข้อมูลซ้ำ

| ระดับ | กลไก |
|---|---|
| รหัสบุคลากร | UQ (hospital_id, staff_code) |
| เลขบัตรประชาชน | UQ (hospital_id, national_id_hmac) ใช้ blind index เพราะข้อมูลถูกเข้ารหัส |
| ใบอนุญาต | UQ (staff_id, issuing_body, license_number) |
| Import | ตรวจรายการซ้ำภายในไฟล์ ตรวจกับฐานข้อมูลด้วยรหัสและเลขบัตร และ**เตือน**เมื่อชื่อไทยกับวันเกิดตรงกันแต่รหัสต่างกัน |
| สร้างพร้อมกัน | ถ้าชน unique constraint API ตอบ 409 พร้อมระบุฟิลด์ที่ซ้ำ |

## 10. Soft Delete และสถานะการใช้งาน

| Entity | วิธี |
|---|---|
| staff | `status` active หรือ inactive สำหรับปิดใช้งานโดยเก็บประวัติไว้ และ `deleted_at` ใช้เฉพาะบันทึกที่สร้างผิด ซึ่งจะถูกซ่อนจากทุกหน้า |
| organizational_units | `status` + `inactive_since` ไม่มีการลบจริง (RESTRICT) |
| ข้อมูลหลัก | `is_active` |
| users | `status = disabled` ไม่ลบ เพราะ audit อ้างถึง |
| user_roles | `revoked_at` |
| staff_documents | `deleted_at` แล้วลบไฟล์จริงตามรอบ retention |
| รายการย่อย (education, training, licenses, contacts, skills) | ลบจริงได้ โดยค่าเดิมถูกเก็บใน audit_logs แล้ว |
| คำขอลบข้อมูลตาม PDPA | ขั้นตอนพิเศษโดย Super Admin ใช้ CASCADE หรือทำให้ไม่ระบุตัวตน และต้องมีการอนุมัติ |

## 11. Audit Trigger

- trigger กลาง `audit.capture_change()` ทำงาน AFTER INSERT, UPDATE และ DELETE แบบ FOR EACH ROW บนตารางสำคัญทั้งหมดใน `app`
- บันทึกเฉพาะคอลัมน์ที่เปลี่ยน คอลัมน์ D3/D4 (national_id_*, birth_date, address_text, personal_phone, personal_email, เงินเดือน, mfa secret, password_hash) บันทึกแค่**ชื่อคอลัมน์**ที่เปลี่ยนและใส่ค่าเป็น `"[REDACTED]"`
- ผู้กระทำอ่านจาก `current_setting('app.user_id', true)` และ request id จาก `current_setting('app.request_id', true)` ซึ่ง Rust ตั้งค่าไว้ในทุก transaction
- **การอ่านข้อมูลสำคัญ** ได้แก่ D3, การเปิดดูเลขบัตร, เงินเดือน, การดาวน์โหลดเอกสาร และ Export ให้ Rust บันทึกเองใน transaction เดียวกับการอ่าน ถ้าบันทึก audit ไม่สำเร็จ ระบบจะไม่ส่งข้อมูลกลับ

## 12. Migration และข้อมูลตั้งต้น

- ใช้ **Supabase CLI แบบ imperative migrations** ใน `supabase/migrations/` สร้างไฟล์ด้วย `supabase migration new` เท่านั้น ห้ามตั้งชื่อไฟล์เอง (skill `supabase`)
- **ใส่ใน migration ได้:** ข้อมูลที่ทุกสภาพแวดล้อมต้องมี คือ `permissions`, built-in `roles` และ `role_permissions`
- **ห้ามใส่ในโค้ดหรือ migration:** ข้อมูลเฉพาะโรงพยาบาล ได้แก่ hospital, unit types, หน่วยงาน และข้อมูลหลักต่างๆ ให้ผู้ดูแลกรอกผ่าน UI หรือ Import เพื่อไม่ hardcode โครงสร้างโรงพยาบาล
- ข้อมูลสำหรับพัฒนาใช้ generator ข้อมูลสมมติ (`backend/crates/devtools`) ที่สร้างชื่อที่ดูออกชัดว่าไม่ใช่คนจริง
- Migration ที่ทำลายข้อมูลต้องได้รับอนุญาตก่อน (CLAUDE.md §10) และใช้รูปแบบ expand/contract

## 13. Backup และ Recovery

| ชั้น | วิธี | ต้องตรวจ |
|---|---|---|
| Managed backup และ PITR ของ Supabase | ตามแพ็กเกจ | V-07 |
| Logical backup | `pg_dump` เข้ารหัสทุกวัน เก็บแยกนอก Supabase | Phase 10 |
| Object storage | สำรองรูปและเอกสารแยก | Phase 10 |
| Restore drill | กู้คืนเข้า staging ทุกไตรมาสและบันทึกผล | Phase 10 |

เป้าหมายที่เสนอ: RPO ≤ 24 ชั่วโมงถ้าใช้ backup รายวัน หรือ ≤ 5 นาทีถ้ามี PITR และ RTO ≤ 4 ชั่วโมง ต้องยืนยันกับโรงพยาบาล

## 14. ปริมาณข้อมูลและ Partition

- `staff` และตารางลูก (หลักหมื่นถึงหลักแสนแถว) ไม่ต้องแบ่ง partition
- `audit_logs` แบ่งรายเดือน**ตั้งแต่แรก** เพราะมีนโยบาย retention (Q-13) การ drop partition เก่าเร็วกว่า DELETE มาก (skill `schema-partitioning`) และถ้าจะเปลี่ยนตารางเป็น partition ภายหลังต้องย้ายข้อมูลทั้งตาราง worker สร้าง partition ล่วงหน้า 3 เดือน ([01 §9](01-system-architecture.md))
- `import_job_rows` ลบตามรอบ `purge_after`
