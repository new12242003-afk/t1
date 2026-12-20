# Phase 2 — 02: RLS, DB role และตารางเทียบสิทธิ์

> ใช้แทน [phase-1/07 §4](../phase-1/07-security-design.md) และเพิ่มกฎให้ [phase-1/04 §6](../phase-1/04-rbac-permission-matrix.md)
> การอ่านรายชื่อและประวัติใช้ `units_with` และ `seconded_staff_with` แทนการเรียก `can_access_staff` ทีละแถว ดูเหตุผลใน [phase-3](../phase-3/README.md)
> กลไกที่อ้างถึง (รหัส R, S, N) มีชุดทดสอบใน [verification/06-rls-prototype.sql](verification/06-rls-prototype.sql)

## 1. DB role

| Role | Login | หน้าที่ | ข้อจำกัดสำคัญ |
|---|---|---|---|
| `postgres` | ✔ | เจ้าของ schema ใช้รัน migration เท่านั้น | แอปไม่มีรหัสผ่านนี้ |
| `app_api` | ✔ `noinherit` | role ที่ Rust ใช้เชื่อมต่อ | ไม่มีสิทธิ์ตารางใดเลย ต้อง `SET LOCAL ROLE` ก่อน (fail-closed) |
| `app_auth` **(ใหม่)** | — | login, ตรวจ session, MFA และเปลี่ยนรหัสผ่านตัวเอง | เห็นแค่ `users`, `user_sessions` และตารางสิทธิ์ ไม่เห็นข้อมูลบุคลากร |
| `app_user` | — | ทุก request หลังยืนยันตัวตนแล้ว | อยู่ใต้ RLS และอ่าน `password_hash`, MFA secret, `token_hash` และเลขบัตรที่เข้ารหัสไม่ได้ |
| `app_worker` **(ใหม่)** | — | ตรวจไฟล์ Import, retention และ partition ของ audit | การบันทึก Import ใช้ `app_user` ในนามผู้กดยืนยัน ไม่ใช้สิทธิ์ของ worker |

```sql
create role app_api login noinherit;
create role app_user nologin;
create role app_auth nologin;
create role app_worker nologin;
grant app_user, app_auth, app_worker to app_api with inherit false, set true;
```

**เหตุผลที่เพิ่ม `app_auth`:** ตอน login ยังไม่มี `app.user_id` RLS ของ `app_user` จึงมองไม่เห็นบัญชีใดเลย แบบใน Phase 1 ไม่ได้ระบุทางออกไว้ การแยก role ทำให้ login ทำงานได้ โดยที่ request ปกติยังอ่านรหัสผ่านที่ hash ไว้ไม่ได้

## 2. Helper ใน `app_private`

ทุกตัวเป็น `SECURITY DEFINER`, `STABLE`, `set search_path = ''` และไม่รับ user id เป็นพารามิเตอร์ (อ่านจาก `app.user_id` เสมอ)

| ฟังก์ชัน | คืนค่า | ใช้กับ |
|---|---|---|
| `current_user_id()` | uuid | ทุก policy |
| `current_staff_id()` | uuid | สิทธิ์ดูข้อมูลของตัวเอง |
| `hospitals_with(perm)` | uuid[] | โรงพยาบาลที่ผู้ใช้มีสิทธิ์นี้ระดับ hospital หรือ system |
| `can_access_unit(perm, unit_id)` | boolean | หน่วยอยู่ในขอบเขตหรือไม่ |
| `can_access_staff(perm, staff_id)` | boolean | มี assignment ที่เปิดอยู่ในขอบเขตหรือไม่ |
| `can_manage_user(user_id)` | boolean | กฎ §4 |

- **ต้อง `GRANT EXECUTE` ให้ `app_user`** เพราะ PostgreSQL เรียกฟังก์ชันใน policy ด้วยสิทธิ์ของผู้ query แบบ Phase 1 สั่ง revoke จาก PUBLIC อย่างเดียว ซึ่งจะทำให้ทุก query ล้มเหลว (R1) ส่วน schema `app_private` ไม่ให้ `USAGE` ผู้ใช้จึงยังเรียกฟังก์ชันตรงๆ ไม่ได้ (R2, R3)
- **รายชื่อ (D1)** ใช้ `hospital_id = any ((select app_private.hospitals_with('staff.directory.read'))::uuid[])` ซึ่งคำนวณครั้งเดียวต่อ query ส่วน `can_access_staff` ที่ตรวจทีละแถวจะถูกเรียกเฉพาะผู้ที่มีแค่สิทธิ์ระดับหน่วยงาน

## 3. ตารางเทียบ policy กับ permission

"สมาชิก" คือผู้ใช้ที่มีบทบาทใดก็ได้ในโรงพยาบาลนั้น · "ตัวเอง" คือข้อมูลของบุคลากรที่ผูกกับบัญชี (ค่าแนะนำของ Q-06) · "—" คือไม่มีทั้ง GRANT และ policy

| ตาราง | SELECT | INSERT | UPDATE | DELETE |
|---|---|---|---|---|
| `hospitals` | สมาชิก | `hospital.manage` | `hospital.manage` | — |
| `unit_types`, `organizational_units` | `org.read` | `org.manage` | `org.manage` | — |
| `organizational_unit_paths` | `org.read` | trigger เท่านั้น | trigger เท่านั้น | trigger เท่านั้น |
| `staff_types`, `professional_types`, `positions`, `skills` | สมาชิก | `master_data.manage` | `master_data.manage` | — |
| `staff` | `staff.directory.read` และ `deleted_at is null` | `staff.create` | `staff.update` หรือ `staff.deactivate` | — |
| `staff_personal_details` | `staff.personal.read` หรือตัวเอง | `staff.personal.update` | `staff.personal.update` | — |
| `staff_contacts` | `staff.directory.read` | `staff.update` หรือตัวเอง | `staff.update` หรือตัวเอง | `staff.update` หรือตัวเอง |
| `employment_records` | `staff.professional.read` หรือตัวเอง | `staff.employment.manage` | `staff.employment.manage` | — |
| `staff_assignments` | `staff.professional.read` หรือตัวเอง | `staff.employment.manage` ที่**หน่วยปลายทาง** | `staff.employment.manage` ที่ตัวบุคลากร | — |
| `education_records`, `professional_licenses`, `training_records`, `staff_skills` | `staff.professional.read` หรือตัวเอง | `staff.qualification.manage` | `staff.qualification.manage` | `staff.qualification.manage` |
| `staff_documents` | ตามระดับเอกสาร: `staff.document.read_internal` / `read_restricted` หรือตัวเอง | `staff.document.manage` และสิทธิ์อ่านระดับเดียวกัน | เหมือน INSERT | — (ใช้ `deleted_at`) |
| `users` | ตัวเอง หรือ `user.read` | `user.manage` | `can_manage_user` | — |
| `user_sessions` | ตัวเอง หรือ `can_manage_user` | `app_auth` | เฉพาะ `revoked_at`, `revoke_reason` | `app_worker` (หมดอายุแล้ว) |
| `roles`, `permissions`, `role_permissions` | ผู้ที่ login แล้ว | `role.manage` | `role.manage` | `role.manage` (เฉพาะ `role_permissions`) |
| `user_roles` | ตัวเอง หรือ `user.read` | `role.assign` และกฎ §4 | `role.assign` (ถอนสิทธิ์) | — |
| `import_jobs` | `import.upload` | `import.upload` | `import.upload` หรือ `import.confirm` | — |
| `import_job_rows` | `import.upload` ของ job นั้น | `app_worker` | `app_worker` | `app_worker` |
| `audit.audit_logs` | `audit.read` ในโรงพยาบาลนั้น | ผ่านฟังก์ชันเท่านั้น | — | — |

### 3.1 คอลัมน์ที่ไม่ให้ `app_user` เข้าถึง

| ตาราง | คอลัมน์ | สิทธิ์ที่ตัด |
|---|---|---|
| `staff` | `current_unit_id`, `current_position_id`, `current_staff_type_id`, `search_text` | INSERT, UPDATE (trigger เขียนให้) |
| `staff_personal_details` | `national_id_ciphertext`, `national_id_hmac` | SELECT |
| `users` | `password_hash`, `mfa_totp_secret_ciphertext` | SELECT |
| `user_sessions` | `token_hash` | SELECT |

### 3.2 ฟังก์ชันที่เป็นทางเข้าเดียวของข้อมูลบางอย่าง

| ฟังก์ชัน | เหตุผล |
|---|---|
| `app.reveal_national_id(staff_id, reason)` | ตรวจ `staff.national_id.reveal` และเหตุผล เขียน audit แล้วจึงคืนเลขที่เข้ารหัส กฎ "ไม่มี audit ก็ไม่ได้ข้อมูล" จึงบังคับที่ฐานข้อมูล แม้โค้ด Rust จะผิดพลาด (N1–N5) |
| `audit.record_event(action, entity_type, entity_id, context)` | ผู้กระทำอ่านจาก context ไม่รับจากผู้เรียก `app_user` ไม่มีสิทธิ์ INSERT ตาราง audit ตรงๆ จึงปลอมแถวไม่ได้ (N4) |
| `app.current_unit_heads(hospital_id)` | ผู้ที่มี `org.read` เห็นว่าใครเป็นหัวหน้าหน่วย โดยไม่ต้องเปิดตารางประวัติ D2 ให้ Viewer |

## 4. กฎเพิ่มเติมเพื่อกันการยกระดับสิทธิ์

แบบ Phase 1 คุมแค่การ**มอบบทบาท** แต่ `user.manage` รีเซ็ตรหัสผ่านและ MFA ของใครก็ได้ในโรงพยาบาล HR Admin จึงรีเซ็ตรหัสผ่านของ Super Admin แล้วเข้าระบบแทนได้ จึงเพิ่มกฎต่อไปนี้

1. **จัดการบัญชีได้เฉพาะผู้ที่มีสิทธิ์ต่ำกว่า:** `can_manage_user` เป็นจริงเมื่อทุกบทบาทที่ยังมีผลของบัญชีเป้าหมายเป็นบทบาทที่ผู้กระทำมอบได้ ผลคือ Super Admin เท่านั้นที่รีเซ็ตบัญชี HR Admin และ Super Admin
2. **กฎเดียวกันใช้กับ** การรีเซ็ตรหัสผ่าน, รีเซ็ต MFA, ปิดบัญชี, ปลดล็อก และยกเลิก session
3. **Break-glass ของ Super Admin (Q-18):** เพิ่มบทบาทในตัว `BREAK_GLASS` ที่มีแค่ `staff.national_id.reveal` Super Admin เปิดให้ตัวเองได้โดยต้องมีเหตุผล และ `expires_at` ไม่เกิน 1 ชั่วโมง (trigger บังคับ) การเปิดใช้บันทึก audit `break_glass_activate` และแสดงให้ HR Admin เห็น เป็นข้อยกเว้นเดียวของกฎ "มอบสิทธิ์ให้ตัวเองไม่ได้"

## 5. ข้อควรระวังตอนเขียน Phase 3–4

- **สร้างบุคลากรใหม่:** แถวใน `staff` ยังไม่มีสังกัด ผู้ใช้ที่มีสิทธิ์ระดับหน่วยงานจึงยังมองไม่เห็นแถวที่เพิ่งสร้าง Rust ต้องสร้าง UUID เองและไม่ใช้ `INSERT … RETURNING` ส่วนขอบเขตตรวจที่ policy ของ `staff_assignments`
- **UPDATE policy ต้องมีทั้ง `USING` และ `WITH CHECK`** และตารางต้องมี SELECT policy ด้วย (skill `supabase`)
- policy แยกไม่ได้ว่ากำลังแก้คอลัมน์ใด การแยก `staff.update` กับ `staff.deactivate` จึงตัดสินที่ Rust
