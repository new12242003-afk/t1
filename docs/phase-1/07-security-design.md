# 07 — Security Design

> Phase 1 · ร่างเพื่อให้ผู้ใช้ตรวจ · 2026-12-20 · ส่งมอบข้อ 9
> ส่วน PDPA ในเอกสารนี้เป็นแนวทางทางเทคนิค ไม่ใช่คำแนะนำทางกฎหมาย ควรให้ DPO ของโรงพยาบาลตรวจ

## 1. Threat Model (สรุป)

**ทรัพย์สินที่ต้องปกป้อง:** ข้อมูล D3/D4 (เลขบัตรประชาชน วันเกิด ที่อยู่ เบอร์ส่วนตัว เอกสารส่วนบุคคล เงินเดือน), รหัสผ่านและ session, กุญแจเข้ารหัส และความถูกต้องของประวัติบุคลากรกับ Audit Log

| ภัยคุกคาม (STRIDE) | ตัวอย่าง | มาตรการหลัก |
|---|---|---|
| Spoofing | เดารหัสผ่าน หรือขโมย session | Argon2id, ล็อกบัญชี, MFA, cookie HttpOnly + `__Host-` และ session ฝั่ง server ที่ยกเลิกได้ทันที |
| Tampering | แก้ข้อมูลข้ามหน่วยงาน หรือ SQL injection | ตรวจสิทธิ์และขอบเขตทุก request, RLS, bind parameter และ optimistic locking |
| Repudiation | ปฏิเสธว่าไม่ได้แก้หรือเปิดดูข้อมูล | Audit trigger และ audit การอ่านข้อมูลสำคัญ โดย `app_user` ทำได้แค่ INSERT |
| Information disclosure | IDOR, ข้อมูล D3 หลุดไปใน response D1, ข้อมูลหลุดทาง log หรือ export | DTO แยกตามระดับข้อมูล, ตอบ 404 เมื่ออยู่นอกขอบเขต, ไม่ log PII และตรวจสิทธิ์รายฟิลด์ตอน export |
| Denial of service | ยิง login หรือค้นหาจำนวนมาก, อัปโหลดไฟล์ใหญ่หรือ zip bomb | Cloudflare WAF และ rate limit, จำกัดขนาด body และจำนวนแถว, timeout |
| Elevation of privilege | มอบบทบาทให้ตัวเอง หรือใช้ `SECURITY DEFINER` ผิดวิธี | กฎการมอบสิทธิ์ ([04 §6](04-rbac-permission-matrix.md)), DB role ที่ fail-closed และ security checklist ของ skill supabase |

## 2. Authentication (ตาม Q-01 ทางเลือก (ก))

| เรื่อง | การออกแบบ |
|---|---|
| ที่เก็บบัญชี | `app.users` แยกจาก `app.staff` |
| รหัสผ่าน | **Argon2id** เก็บเป็น PHC string ใช้ค่าพารามิเตอร์ไม่ต่ำกว่าที่ OWASP Password Storage Cheat Sheet แนะนำ (ฉบับที่ฉันจำได้คือ m = 19 MiB, t = 2, p = 1 ต้องตรวจค่าล่าสุดตอน Phase 4) **ห้ามเก็บ plain text** และห้ามเขียนรหัสผ่านลง log |
| นโยบายรหัสผ่าน | ยาวอย่างน้อย 12 ตัวอักษร, ไม่บังคับให้ผสมชนิดตัวอักษร, ห้ามซ้ำกับ username และบังคับเปลี่ยนเมื่อ login ครั้งแรก |
| ป้องกันการเดารหัส | นับครั้งที่ผิดไว้ในฐานข้อมูล ผิด 5 ครั้งล็อก 15 นาที แล้วเพิ่มเวลาล็อกเป็นขั้น ร่วมกับ rate limit ต่อ IP และ Cloudflare rate limit ที่ `/login` ข้อความแจ้งเมื่อ login ไม่ผ่านใช้แบบเดียวกันทุกกรณี เพื่อไม่ให้รู้ว่า username มีอยู่จริงหรือไม่ |
| MFA | TOTP (RFC 6238) **บังคับ**สำหรับ Super Admin และ HR Admin และแนะนำสำหรับ HR Staff (Q-12) โดย secret ถูกเข้ารหัสด้วย AES-256-GCM |
| Session | token สุ่มขนาด 256 bit ฐานข้อมูลเก็บแค่ SHA-256 hash, cookie ชื่อ `__Host-session` ตั้ง `HttpOnly; Secure; SameSite=Lax; Path=/` หมดอายุเมื่อไม่ใช้งาน 30 นาที และสูงสุด 12 ชั่วโมง (Q-12) |
| การหมุน session | สร้าง session ใหม่เมื่อ login และเมื่อยืนยัน MFA สำเร็จ ส่วนการเปลี่ยนรหัสผ่านจะยกเลิก session อื่นทั้งหมด |
| การยกเลิก | logout, admin ยกเลิกให้ หรือปิดบัญชี มีผลใน request ถัดไปทันที เพราะตรวจ session กับฐานข้อมูลทุกครั้ง |
| รีเซ็ตรหัสผ่าน | admin ออกรหัสชั่วคราวแบบใช้ครั้งเดียวให้ และบังคับเปลี่ยนเมื่อ login ส่วน self-service ทางอีเมลยังไม่ทำ จนกว่าจะมีระบบอีเมลของโรงพยาบาล |
| SSO ในอนาคต | เพิ่มตาราง `auth_identities` สำหรับ OIDC เช่น Entra ID หรือ Google Workspace ได้โดยไม่ต้องแก้ตาราง `users` |
| CSRF | Server Actions ของ Next.js ตรวจ Origin, cookie เป็น `SameSite=Lax` และ Rust API ไม่รับ cookie เลย รับเฉพาะ Bearer token จาก Next.js |

## 3. Authorization

- ใช้ RBAC ที่มีขอบเขตตามหน่วยงาน รายละเอียดอยู่ใน [04](04-rbac-permission-matrix.md)
- **Backend ตรวจทุก API** ส่วนการซ่อนปุ่มใน UI ไม่นับเป็นการป้องกัน
- ตอบ 404 เมื่อข้อมูลอยู่นอกขอบเขต และ 403 เมื่ออยู่ในขอบเขตแต่ไม่มีสิทธิ์
- Rust กรองฟิลด์ด้วย DTO ที่แยก type ตามระดับข้อมูล และดึงข้อมูล D3/D4 จาก endpoint แยกเท่านั้น

## 4. ความปลอดภัยของฐานข้อมูล

### 4.1 Role แบบสิทธิ์น้อยที่สุด (fail-closed)

```sql
create role app_api login noinherit;      -- Rust ใช้ login ด้วย role นี้ โดยไม่มีสิทธิ์ตารางใดๆ
create role app_user nologin;             -- สิทธิ์ DML เท่าที่จำเป็น และอยู่ภายใต้ RLS
grant app_user to app_api;                -- ต้อง SET ROLE ก่อนจึงจะใช้สิทธิ์นี้ได้
alter role app_api set statement_timeout = '5s';
alter role app_api set idle_in_transaction_session_timeout = '30s';
```

- **ทุก transaction** ที่ Rust เปิด จะรันคำสั่งเหล่านี้ก่อน:
  ```sql
  begin;
  set local role app_user;
  select set_config('app.user_id', $1, true), set_config('app.request_id', $2, true);
  -- … query …
  commit;
  ```
  ถ้าลืม `SET ROLE` query จะล้มเหลว (fail-closed) ซึ่งมี test T-11 ยืนยัน
- `app_user` **ไม่มีสิทธิ์** DELETE ตาราง `staff` และ `organizational_units`, TRUNCATE ตารางใดๆ, UPDATE คอลัมน์ที่ trigger ดูแล (`current_*` และ `search_text`) และ UPDATE หรือ DELETE `audit.audit_logs`
- Migration รันด้วย role เจ้าของ schema ผ่าน Supabase CLI แยกจาก role ของแอปพลิเคชัน
- ทั้งหมดนี้ทำตาม skill `security-privileges` แต่การสร้าง login role และใช้ `SET ROLE` ผ่าน pooler ของ Supabase ยังต้องตรวจ (V-05)

### 4.2 RLS

- เปิด `ENABLE` และ `FORCE ROW LEVEL SECURITY` **ทุกตาราง**ใน `app` และ `audit` เพื่อป้องกันอีกชั้นหลังการตรวจใน Rust
- policy ใช้ helper ใน schema `app_private` ซึ่งไม่ expose และเป็น `SECURITY DEFINER` ที่ตั้ง `search_path = ''` และ `REVOKE EXECUTE … FROM PUBLIC` ตาม skill `supabase` และ `security-rls-performance`

```sql
-- ตัวอย่างแนวคิด ส่วนรายละเอียดออกแบบใน Phase 2–3 พร้อม pgTAP test
create function app_private.current_user_id() returns uuid
language sql stable
as $$ select nullif(current_setting('app.user_id', true), '')::uuid $$;

create function app_private.can_access_staff(perm text, target_staff_id uuid) returns boolean
language sql stable security definer set search_path = ''
as $$
  select exists (
    select 1
    from app.user_roles ur
    join app.roles r            on r.id = ur.role_id
    join app.role_permissions rp on rp.role_id = ur.role_id and rp.permission_code = perm
    join app.staff s            on s.id = target_staff_id
    where ur.user_id = app_private.current_user_id()
      and ur.revoked_at is null
      and (ur.expires_at is null or ur.expires_at > now())
      and (   r.scope_kind = 'system'
           or (r.scope_kind = 'hospital' and ur.hospital_id = s.hospital_id)
           or (r.scope_kind = 'unit' and exists (
                 select 1
                 from app.staff_assignments a
                 join app.organizational_unit_paths p
                   on p.descendant_unit_id = a.unit_id and p.ancestor_unit_id = ur.scope_unit_id
                 where a.staff_id = s.id and a.end_date is null)))
  );
$$;
revoke execute on function app_private.can_access_staff(text, uuid) from public;

alter table app.staff_personal_details enable row level security;
alter table app.staff_personal_details force row level security;

create policy staff_personal_details_select on app.staff_personal_details
  for select to app_user
  using (app_private.can_access_staff('staff.personal.read', staff_id));
```

- **ข้อควรระวังด้าน performance:** policy ที่ตรวจทีละแถวใช้ได้กับตารางที่อ่านทีละคน เช่น D3 ส่วนหน้ารายชื่อ D1 ใช้ policy ระดับโรงพยาบาลที่เรียบง่าย ซึ่งคำนวณครั้งเดียวต่อ query ตามรูปแบบ `(select …)` ใน skill `security-rls-performance` และต้องวัดผลใน Phase 3
- UPDATE policy มีทั้ง `USING` และ `WITH CHECK` และทุกตารางที่ UPDATE ได้ต้องมี SELECT policy ด้วย ตาม checklist ของ skill `supabase`
- View ทุกตัวสร้างด้วย `WITH (security_invoker = true)`
- ไม่ expose schema ใดผ่าน Data API และ role `anon` กับ `authenticated` ของ Supabase ไม่มีสิทธิ์ใน schema ของระบบ (V-06)

### 4.3 การเชื่อมต่อ

- ใช้ TLS ระหว่าง Rust กับ PostgreSQL ด้วย `sslmode=verify-full` เมื่อมี CA ให้ตรวจ
- รหัสผ่านของ `app_api` เก็บใน secret store และหมุนเวียนได้

## 5. การปกป้องข้อมูล

| ข้อมูล | มาตรการ |
|---|---|
| ทุกการรับส่ง | HTTPS ที่ Cloudflare edge (Full strict + HSTS), Tunnel ที่เข้ารหัสไปยัง origin, TLS ไปยัง PostgreSQL และ Redis |
| ข้อมูลที่จัดเก็บ | การเข้ารหัสของผู้ให้บริการฐานข้อมูลและ storage ต้องตรวจตามที่ตั้งระบบ (Q-09) |
| เลขบัตรประชาชน | **เข้ารหัสในแอป** ด้วย AES-256-GCM (nonce สุ่มทุกครั้ง) ร่วมกับ **blind index** แบบ HMAC-SHA256 ที่ใช้กุญแจแยก ไว้ตรวจข้อมูลซ้ำและค้นแบบตรงตัว เก็บเลข 4 ตัวท้ายไว้แสดงแบบ mask (`x-xxxx-xxxxx-12-3`) ตรวจ checksum หลักที่ 13 ก่อนบันทึก การเปิดดูเลขเต็มต้องระบุเหตุผลและถูกบันทึก audit |
| TOTP secret | AES-256-GCM |
| เงินเดือน (Q-05) | อยู่ในตารางแยก มี permission เฉพาะ และบันทึก audit ทุกครั้งที่อ่าน |
| กุญแจ | เก็บนอกฐานข้อมูลใน secret store แยกต่อ env มี `crypto_key_version` เพื่อหมุนเวียนกุญแจ (re-encrypt แบบเป็นชุด) การหมุนกุญแจ HMAC ต้อง re-hash ทั้งหมด จึงทำผ่าน job เฉพาะ |
| Backup | เข้ารหัส และจำกัดผู้เข้าถึง |

## 6. Input Validation และ Injection

- **ขอบ API:** ใช้ `serde(deny_unknown_fields)`, จำกัดความยาวทุกฟิลด์ข้อความ และแปลงข้อมูลเป็น newtype ที่ตรวจแล้ว (`StaffCode`, `ThaiNationalId`, `PhoneNumber`, `EmailAddress`, `PersonName`) ก่อนถึง business logic
- **SQL injection:** ใช้ bind parameter ของ SQLx เสมอ ชื่อคอลัมน์ของการเรียงและตัวกรองมาจาก enum ที่ map ไปเป็นข้อความ SQL ที่เขียนไว้ตายตัว **ห้ามนำ input ของผู้ใช้ไปต่อเป็น SQL ด้วย `format!`** และข้อความค้นหาต้อง escape อักขระพิเศษของ LIKE ([02 §6.2](02-database-design.md))
- **XSS:** React escape ค่าให้อยู่แล้ว ห้ามใช้ `dangerouslySetInnerHTML` กับข้อมูลจากผู้ใช้ ร่วมกับ CSP แบบ nonce
- **Formula injection ตอน Export:** เซลล์ที่ขึ้นต้นด้วย `= + - @` หรือ tab จะถูกใส่ `'` นำหน้า ส่วนไฟล์ xlsx เขียนทุกค่าเป็นข้อความ ไม่ใช่สูตร
- **Path traversal:** storage key สร้างโดย server เป็น UUID ส่วนชื่อไฟล์เดิมใช้แค่ใน `Content-Disposition` และถูก sanitize แล้ว

## 7. Secure File Upload

| ไฟล์ | ชนิดที่อนุญาต (ตรวจจาก magic bytes) | ขนาดสูงสุด | การประมวลผล |
|---|---|---|---|
| รูปโปรไฟล์ | JPEG, PNG, WebP | 5 MB | decode แล้ว re-encode เป็น WebP 3 ขนาด และ**ลบ EXIF** (รวมพิกัด GPS) จำกัดจำนวน pixel ไม่ให้ decode ภาพที่ใหญ่ผิดปกติ |
| เอกสาร | PDF, JPEG, PNG, WebP | 10 MB | เก็บไฟล์เดิมพร้อม SHA-256 และส่งกลับแบบ `attachment` พร้อม `X-Content-Type-Options: nosniff` |
| Import | xlsx, csv | 10 MB / 5,000 แถว | จำกัดขนาดหลังคลาย zip เพื่อกัน zip bomb, อ่านเฉพาะ sheet แรก, ไม่ประมวลผลสูตร และลบไฟล์ตาม `purge_after` |

- ไฟล์ทุกชนิดเก็บใน private bucket ด้วยชื่อแบบสุ่ม browser เข้าถึงได้ผ่าน proxy ที่ตรวจสิทธิ์เท่านั้น
- การสแกนมัลแวร์ เช่น ClamAV ใน container แยก แนะนำให้ทำก่อนบันทึกถาวร (Q-20)

## 8. Audit Logging

| หมวด | เหตุการณ์ | วิธีบันทึก |
|---|---|---|
| การแก้ไข | insert, update และ delete ทุกตารางสำคัญ | trigger ใน DB ([02 §11](02-database-design.md)) |
| การอ่านข้อมูลสำคัญ | read_personal, reveal_national_id, read_compensation, download_document | Rust บันทึกใน transaction เดียวกับการอ่าน ถ้าบันทึกไม่สำเร็จจะไม่ส่งข้อมูลกลับ |
| การส่งออกและนำเข้า | export (ตัวกรอง ฟิลด์ จำนวนแถว และเหตุผล), import_confirm | Rust |
| ความปลอดภัย | login_success, login_failure, logout, session_revoke, password_reset, role_grant, role_revoke, permission_denied | Rust |

- **กฎของเนื้อหา:** ห้ามเก็บค่า D3/D4 ใน log ให้เก็บแค่ชื่อคอลัมน์ที่เปลี่ยน ส่วน login_failure เก็บ username ที่ normalize แล้ว แต่ไม่เก็บรหัสผ่านที่พิมพ์ผิด
- **ความคงทน:** `app_user` ทำได้แค่ INSERT และ SELECT ข้อมูลแบ่ง partition รายเดือน และมีนโยบาย retention (Q-13) ในอนาคตเพิ่ม hash chain หรือส่ง log ออกไปเก็บนอกระบบเพื่อป้องกันการแก้ไขได้
- **ผู้ตรวจ:** ผู้มีสิทธิ์ `audit.read` ส่วน Dashboard สำหรับตรวจ audit (เช่น การเปิดดูเลขบัตรที่ผิดปกติ) วางแผนไว้ใน Phase 9

## 9. Rate Limiting และการป้องกันการใช้งานผิด

- **ชั้น Cloudflare:** WAF managed rules, DDoS protection และ rate limiting rule สำหรับ `/login` และ Server Actions ส่วน Turnstile บนหน้า login เป็นตัวเลือก (skill `turnstile-spin`)
- **ชั้น Rust:** limiter ต่อผู้ใช้และต่อ IP ([05 §6](05-api-endpoints.md)) ใช้ in-process เมื่อมี instance เดียว และใช้ Redis เมื่อมีหลาย instance ส่วนการนับ login ที่ผิดเก็บในฐานข้อมูลเพื่อไม่ให้หายเมื่อ restart

## 10. HTTPS, Header และเครือข่าย

- **HTTPS เท่านั้น:** Cloudflare SSL/TLS แบบ Full (strict) + HSTS, ส่วน HTTP redirect ไป HTTPS
- **Header จาก Next.js:**
  - `Content-Security-Policy` แบบ nonce พร้อม `frame-ancestors 'none'`
  - `Referrer-Policy: strict-origin-when-cross-origin`
  - `Permissions-Policy` ปิดกล้อง ไมโครโฟน และพิกัด
  - `X-Content-Type-Options: nosniff`
- **Cache:** หน้าที่ต้อง login ส่ง `Cache-Control: private, no-store` และ Cloudflare cache เฉพาะ `/_next/static/*`
- **เครือข่าย:** Rust API ไม่มี hostname สาธารณะ รับ request ได้เฉพาะจาก Next.js บนเครือข่ายภายใน และ origin เชื่อม Cloudflare ผ่าน Tunnel โดยไม่เปิด port รับจากภายนอก
- **Cloudflare Access (Q-19):** ระบบใช้ภายในเท่านั้น จึงแนะนำให้ใช้ Access เป็นด่านแรกก่อนถึง login ของระบบ หรือจำกัดเฉพาะเครือข่ายโรงพยาบาล (skill `cloudflare`: "Require employee login before accessing an internal app")

## 11. Secret Management

- **ห้ามมี secret ใน repository:** มีได้เฉพาะไฟล์ `.env.example` ที่ไม่มีค่าจริง และ `.gitignore` ครอบคลุม `.env*`
- Secret ได้แก่ รหัสผ่าน DB ของ `app_api`, กุญแจ AES และ HMAC, credential ของ storage และ Redis และ token ของ Cloudflare Tunnel ทั้งหมดถูก inject ตอน runtime จาก secret store (เลือกใน Phase 10) แยกต่อ env
- **Next.js ไม่มี secret ใดๆ** มีแค่ URL ภายในของ Rust API ซึ่งเป็นไปตามข้อกำหนดที่ห้ามมี Secret หรือ Admin Key ใน Frontend
- token ของ Supabase, Cloudflare และ CI ต้องเป็นแบบจำกัดขอบเขต (scoped) ตาม skill `supabase`
- มีแผนหมุนเวียน secret ทุกตัว และหมุนทันทีเมื่อสงสัยว่ารั่ว

## 12. Logging Hygiene

- ใช้ log แบบมีโครงสร้าง โดย log เฉพาะ ID ไม่ log ชื่อ
- ปิดค่าของ `Authorization`, `Cookie` และ `Set-Cookie` ทุกครั้ง
- ห้าม log body ของ request ที่อาจมีข้อมูล D3/D4
- error ที่ส่งให้ผู้ใช้ไม่มีรายละเอียดภายใน มีแค่ `requestId` ไว้ใช้สืบค้น

## 13. Supply Chain

- pin เวอร์ชันและ commit `Cargo.lock` กับ `package-lock.json` (skill `supabase` และ `rust-best-practices`)
- CI รัน `cargo deny` หรือ `cargo audit` และ `npm audit`
- เพิ่ม dependency เฉพาะที่จำเป็นและต้องได้รับอนุมัติ

## 14. PDPA (แนวทางทางเทคนิค ไม่ใช่คำแนะนำทางกฎหมาย)

| หลักการ | การออกแบบ |
|---|---|
| ฐานทางกฎหมายและวัตถุประสงค์ | ใช้เพื่อการบริหารงานบุคคล ให้ DPO กำหนดฐานทางกฎหมายและออกประกาศความเป็นส่วนตัวสำหรับบุคลากร |
| เก็บเท่าที่จำเป็น | ไม่เก็บข้อมูลสุขภาพ (A-08) และไม่เก็บฟิลด์ที่ไม่มีวัตถุประสงค์ เช่น ศาสนา หรือผู้ติดต่อฉุกเฉิน (Q-15) ส่วนเงินเดือนรอยืนยัน (Q-05) |
| จำกัดการเข้าถึง | RBAC ตามระดับข้อมูล D1–D4 และขอบเขตหน่วยงาน |
| ความรับผิดชอบ | Audit การแก้ไขและการเข้าถึงข้อมูลสำคัญ |
| สิทธิของเจ้าของข้อมูล | ดูข้อมูลของตัวเองได้ (Q-06), แก้ไขผ่าน HR และลบหรือทำให้ไม่ระบุตัวตนผ่านขั้นตอนพิเศษที่มีการอนุมัติ |
| ระยะเวลาเก็บ | Import 7 วัน, Audit ตาม Q-13 และบุคลากรที่พ้นสภาพตามนโยบาย HR |
| การรั่วไหล | Audit และ log ช่วยสอบสวนได้ ส่วน runbook แจ้งเหตุ (PDPA กำหนดให้แจ้งสำนักงานภายใน 72 ชั่วโมง ตรวจกับ DPO อีกครั้ง) ทำใน Phase 10 |
| ส่งข้อมูลข้ามประเทศ | ถ้าใช้ Supabase Cloud นอกประเทศไทย DPO ต้องประเมินก่อน (Q-09) |
| ข้อมูลทดสอบ | ใช้ข้อมูลสมมติจาก generator เท่านั้น **ห้ามใช้ข้อมูลจริง** |
| DPIA | แนะนำให้ทำ Data Protection Impact Assessment ก่อน go-live |

## 15. แผนทดสอบความปลอดภัย (Phase 9)

1. Automated test ของ authorization matrix ([04 §9](04-rbac-permission-matrix.md)) ใน Rust และ pgTAP สำหรับ RLS
2. Checklist OWASP ASVS Level 2 ครอบคลุม authentication, session, access control, validation, files, logging และ data protection
3. ใช้ skill `rust-review` ตรวจโค้ด Rust ทั้งหมด
4. ตรวจ dependency ด้วย `cargo audit` และ `npm audit`
5. ทดสอบการอัปโหลดด้วยไฟล์ปลอมนามสกุล, zip bomb, ภาพขนาดยักษ์ และ CSV injection
6. ทดสอบเจาะระบบด้วยมือในหัวข้อ IDOR, session fixation, CSRF และการยกระดับสิทธิ์
7. ตรวจ PDPA checklist ร่วมกับ DPO
