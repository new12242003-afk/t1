# 04 — RBAC Permission Matrix

> Phase 1 · ร่างเพื่อให้ผู้ใช้ตรวจ · 2026-12-20 · ส่งมอบข้อ 6
> **matrix นี้เป็นค่าเริ่มต้นที่เสนอ ต้องให้โรงพยาบาลยืนยัน (Q-04)** Super Admin แก้สิทธิ์ของแต่ละบทบาทได้ภายหลังผ่าน `role_permissions` โดยไม่ต้องแก้โค้ด

## 1. โมเดล

```mermaid
flowchart LR
    U["users"] --> UR["user_roles<br/>role + ขอบเขต: system / hospital / unit subtree<br/>expires_at · revoked_at"]
    UR --> R["roles"]
    R --> RP["role_permissions"]
    RP --> P["permissions"]
    UR -.->|scope_unit_id| OU["organizational_units<br/>+ closure table"]
```

- **สิทธิ์ที่ผู้ใช้มี** คือ union ของ permission จากทุกบทบาทที่ยังมีผล (ยังไม่ revoke และยังไม่หมดอายุ) ระบบจับคู่ permission แต่ละตัวกับขอบเขตของบทบาทที่ให้ permission นั้นมา
- **ขอบเขตมี 3 ชนิด:**
  - `system` ใช้กับ Super Admin ครอบคลุมทุกโรงพยาบาล
  - `hospital` ครอบคลุมทั้งโรงพยาบาล
  - `unit` ครอบคลุมหน่วยที่กำหนดและหน่วยย่อยทั้งหมด
- **บุคลากรอยู่ในขอบเขต** เมื่อ assignment ที่เปิดอยู่ของคนนั้น (ทั้งหลักและรอง) อยู่ใต้หน่วยของขอบเขต เมื่อบุคลากรย้ายออกไป ผู้ดูแลหน่วยเดิมจะเสียสิทธิ์ทันที

## 2. ระดับชั้นข้อมูล

| ระดับ | ข้อมูล | ตัวอย่างฟิลด์ |
|---|---|---|
| **D1 Directory** | ข้อมูลไดเรกทอรีภายใน | รหัส, ชื่อ-นามสกุล (ไทย/อังกฤษ), รูป, ตำแหน่ง, หน่วยงาน, วิชาชีพ, ประเภทบุคลากร, สถานะ, ช่องทางติดต่องาน |
| **D2 Professional** | ประวัติวิชาชีพ | การศึกษา, ใบอนุญาต, การอบรม, ทักษะ, ประวัติการจ้างงานและการย้ายหน่วยงาน/ตำแหน่ง, เอกสารประเภท internal |
| **D3 Personal** | ข้อมูลส่วนบุคคลที่จำกัดสิทธิ์ | วันเกิด, ที่อยู่, เบอร์และอีเมลส่วนตัว, เอกสารประเภท restricted, เลขบัตรประชาชน**แบบ mask** |
| **D4 Highly restricted** | ข้อมูลอ่อนไหวสูง | เลขบัตรประชาชน**เต็ม** (ต้องกดเปิดดูและระบุเหตุผล), เงินเดือน (Q-05) |

## 3. บทบาท

| บทบาท | code | ขอบเขตตอนมอบ | หน้าที่โดยสรุป |
|---|---|---|---|
| Super Admin | `SUPER_ADMIN` | system | ดูแลทั้งระบบ เช่น โรงพยาบาล บทบาทและสิทธิ์ ผู้ใช้ทุกคน และการตั้งค่า |
| HR Admin | `HR_ADMIN` | hospital | ดูแลข้อมูลบุคลากร โครงสร้าง ข้อมูลหลัก ผู้ใช้ และการยืนยัน Import ในโรงพยาบาลของตน |
| HR Staff | `HR_STAFF` | hospital (หรือ unit) | บันทึกและแก้ไขประวัติบุคลากร และอัปโหลด Import |
| Department Admin | `DEPARTMENT_ADMIN` | unit | ดูแลข้อมูลพื้นฐานและวิชาชีพของบุคลากรในหน่วยที่ได้รับมอบ |
| Department Staff | `DEPARTMENT_STAFF` | unit | ดูข้อมูลบุคลากรในหน่วยของตน (อ่านอย่างเดียวในค่าเริ่มต้นนี้ ดู Q-04) |
| Viewer | `VIEWER` | hospital (หรือ unit) | ดูไดเรกทอรีและ Dashboard |

## 4. รายการ Permission

| code | คำอธิบาย | ระดับข้อมูล |
|---|---|---|
| `dashboard.read` | ดู Dashboard | ตัวเลขรวม |
| `org.read` | ดูโครงสร้างหน่วยงาน | — |
| `org.manage` | เพิ่ม แก้ไข ย้าย ปิด และเปิดหน่วยงาน, จัดการประเภทหน่วยงาน | — |
| `master_data.manage` | จัดการตำแหน่ง ประเภทบุคลากร วิชาชีพ และทักษะ | — |
| `staff.directory.read` | ดูรายชื่อ ค้นหา และดูโปรไฟล์ระดับ D1 | D1 |
| `staff.professional.read` | ดูข้อมูล D2 | D2 |
| `staff.personal.read` | ดูข้อมูล D3 (เลขบัตรแบบ mask) | D3 |
| `staff.national_id.reveal` | เปิดดูเลขบัตรเต็มโดยต้องระบุเหตุผล | D4 |
| `staff.compensation.read` | ดูเงินเดือน | D4 |
| `staff.create` | เพิ่มบุคลากร | D1 |
| `staff.update` | แก้ข้อมูล D1, ช่องทางติดต่องาน และรูป | D1 |
| `staff.deactivate` | ปิดและเปิดใช้งานบุคลากร | — |
| `staff.employment.manage` | จัดการการจ้างงาน การย้าย การเปลี่ยนตำแหน่ง และการแต่งตั้งหัวหน้า | D2 |
| `staff.qualification.manage` | จัดการการศึกษา ใบอนุญาต การอบรม และทักษะ | D2 |
| `staff.personal.update` | แก้ข้อมูล D3 | D3 |
| `staff.compensation.manage` | แก้เงินเดือน | D4 |
| `staff.document.read_internal` | ดูหรือดาวน์โหลดเอกสาร internal | D2 |
| `staff.document.read_restricted` | ดูหรือดาวน์โหลดเอกสาร restricted | D3 |
| `staff.document.manage` | อัปโหลดและลบเอกสาร (ต้องมีสิทธิ์อ่านระดับเดียวกันด้วย) | — |
| `import.upload` | อัปโหลด ตรวจสอบ และดู Preview | — |
| `import.confirm` | ยืนยันบันทึกข้อมูล Import | — |
| `export.directory` | ส่งออกข้อมูล D1 | D1 |
| `export.professional` | ส่งออกข้อมูล D2 | D2 |
| `export.personal` | ส่งออกข้อมูล D3 (ไม่รวมเลขบัตรเต็มและเงินเดือน) | D3 |
| `user.read` | ดูบัญชีผู้ใช้และบทบาท | — |
| `user.manage` | สร้างและปิดบัญชี, รีเซ็ตรหัสผ่านและ MFA, ยกเลิก session | — |
| `role.assign` | มอบและถอนบทบาท (ตามกฎใน §6) | — |
| `role.manage` | แก้ permission ของบทบาท | — |
| `audit.read` | ดู Audit Log | — |
| `hospital.manage` | จัดการข้อมูลโรงพยาบาล | — |

## 5. Permission Matrix (ค่าเริ่มต้นที่เสนอ)

สัญลักษณ์: ● มีสิทธิ์ภายในขอบเขตของบทบาท · ◐ มีสิทธิ์แบบมีเงื่อนไข (ดูหมายเหตุ) · — ไม่มีสิทธิ์

| Permission | Super Admin | HR Admin | HR Staff | Dept Admin | Dept Staff | Viewer |
|---|:-:|:-:|:-:|:-:|:-:|:-:|
| `dashboard.read` | ● | ● | ● | ● | ● | ● |
| `org.read` | ● | ● | ● | ● | ● | ● |
| `org.manage` | ● | ● | — | — | — | — |
| `master_data.manage` | ● | ● | — | — | — | — |
| `staff.directory.read` | ● | ● | ● | ● | ● | ● |
| `staff.professional.read` | ● | ● | ● | ● | ● | — |
| `staff.personal.read` | ● | ● | ● | — | — | — |
| `staff.national_id.reveal` | ◐¹ | ● | — | — | — | — |
| `staff.compensation.read` | ◐¹ | ● | — | — | — | — |
| `staff.create` | ● | ● | ● | — | — | — |
| `staff.update` | ● | ● | ● | ● | — | — |
| `staff.deactivate` | ● | ● | — | — | — | — |
| `staff.employment.manage` | ● | ● | ● | — | — | — |
| `staff.qualification.manage` | ● | ● | ● | ● | — | — |
| `staff.personal.update` | ● | ● | ● | — | — | — |
| `staff.compensation.manage` | ◐¹ | ● | — | — | — | — |
| `staff.document.read_internal` | ● | ● | ● | ● | ● | — |
| `staff.document.read_restricted` | ● | ● | ● | — | — | — |
| `staff.document.manage` | ● | ● | ● | ◐² | — | — |
| `import.upload` | ● | ● | ● | — | — | — |
| `import.confirm` | ● | ● | — | — | — | — |
| `export.directory` | ● | ● | ● | ● | — | — |
| `export.professional` | ● | ● | ● | ● | — | — |
| `export.personal` | ● | ● | — | — | — | — |
| `user.read` | ● | ● | — | — | — | — |
| `user.manage` | ● | ● | — | — | — | — |
| `role.assign` | ● | ◐³ | — | — | — | — |
| `role.manage` | ● | — | — | — | — | — |
| `audit.read` | ● | ● | — | — | — | — |
| `hospital.manage` | ● | — | — | — | — | — |

หมายเหตุ:
1. **Super Admin กับข้อมูล D4:** แนะนำให้ใช้ขั้นตอน *break-glass* คือ Super Admin ซึ่งมักเป็นฝ่าย IT ไม่เห็นเลขบัตรเต็มหรือเงินเดือนโดยอัตโนมัติ ต้องเปิดสิทธิ์ชั่วคราวพร้อมระบุเหตุผล ระบบบันทึก audit และแจ้ง HR Admin (Q-18)
2. Department Admin จัดการได้เฉพาะเอกสารประเภท internal เช่น ใบประกาศอบรม
3. HR Admin มอบได้เฉพาะ HR Staff, Department Admin, Department Staff และ Viewer ภายในโรงพยาบาลของตน มอบ Super Admin หรือ HR Admin ไม่ได้

**ทุกบทบาทยกเว้น Viewer เห็นข้อมูลนอกขอบเขตของตนในระดับ D1 ได้หรือไม่:** ค่าที่เสนอคือ**ได้** เพราะเป็นไดเรกทอรีภายในที่ทุกคนใช้หาเบอร์ติดต่อของกันและกัน ดังนั้นค่าเริ่มต้นจะมอบบทบาท Viewer ระดับโรงพยาบาลให้ผู้ใช้ทุกคน ส่วนสิทธิ์ D2 ขึ้นไปจำกัดตามขอบเขตของบทบาท (Q-04)

## 6. กฎการมอบสิทธิ์ (ป้องกันการยกระดับสิทธิ์ตัวเอง)

1. ผู้มอบต้องมี `role.assign` ในขอบเขตนั้น และบทบาทที่มอบต้องมีชุด permission ที่**เป็นส่วนย่อย**ของ permission ที่ผู้มอบมีอยู่ในขอบเขตเดียวกัน
2. ขอบเขตที่มอบต้องอยู่ภายในขอบเขตของผู้มอบ
3. Super Admin เท่านั้นที่มอบบทบาท Super Admin ได้ และระบบต้องมี Super Admin ที่ใช้งานอยู่อย่างน้อย 1 คนเสมอ
4. ผู้ใช้มอบบทบาทหรือเพิ่มสิทธิ์ให้ตัวเองไม่ได้
5. ทุกการมอบและถอนสิทธิ์ถูกบันทึกใน audit (`role_grant` และ `role_revoke`) และมีผลทันที เพราะระบบตรวจสิทธิ์ใหม่ทุก request ส่วน cache ของสิทธิ์ถูกล้างทันทีที่มีการเปลี่ยนแปลง
6. บทบาทชั่วคราว เช่น ผู้รักษาการ ใช้ `expires_at`

## 7. สิทธิ์ของตัวเอง (Self-service, Q-06)

ค่าที่เสนอ: ผู้ใช้ที่ผูกบัญชีกับ `staff` แล้วดูโปรไฟล์ของตัวเองได้ถึงระดับ D3 (สิทธิ์เข้าถึงข้อมูลของตนตาม PDPA) โดยเลขบัตรยังเป็นแบบ mask และแก้ช่องทางติดต่องานของตัวเองได้ ส่วนการแก้ข้อมูลอื่นต้องให้ HR ทำ

## 8. จุดบังคับใช้สิทธิ์

| ชั้น | บทบาท | รายละเอียด |
|---|---|---|
| **Rust API (หลัก)** | ตัดสินสิทธิ์ | extractor `CurrentUser` โหลดสิทธิ์และขอบเขต ทุก handler เรียก policy เช่น `authorize(&user, Permission::StaffPersonalRead, &target)` ก่อนแตะข้อมูล และ DTO ถูกสร้างตามสิทธิ์ทีละ section |
| **PostgreSQL RLS (ชั้นสำรอง)** | กันความผิดพลาดของโค้ด | policy ใช้ helper ใน `app_private` ซึ่งตรวจ `user_roles` ร่วมกับ closure table ([07 §4](07-security-design.md)) |
| **Next.js UI** | ความสะดวกในการใช้งาน | ซ่อนปุ่มตามรายการสิทธิ์จาก `GET /auth/me` แต่**ไม่ใช่การป้องกัน** (v1 §9) |

ผลที่ API ส่งกลับ:
- ข้อมูลอยู่นอกขอบเขต → **404**
- อยู่ในขอบเขตแต่ไม่มี permission → **403**
- ถ้าผู้ใช้มีแค่ `staff.directory.read` API จะไม่ส่ง section D2–D4 มาในโปรไฟล์เลย ไม่ใช่ส่งมาเป็นค่าว่าง

## 9. Test case ที่ต้องเขียนเป็น automated test (Phase 4 และ 9)

| # | สถานการณ์ | ผลที่ต้องได้ |
|---|---|---|
| T-01 | Dept Admin ของหอผู้ป่วย A แก้ช่องทางติดต่อของบุคลากรในหอ A | 200 |
| T-02 | Dept Admin ของหอผู้ป่วย A แก้ข้อมูลบุคลากรในหอ B | 404 |
| T-03 | Dept Admin ของหอผู้ป่วย A ดูโปรไฟล์ D1 ของบุคลากรในหอ B | 200 เฉพาะ D1 (เพราะมี Viewer ระดับโรงพยาบาล) |
| T-04 | HR Staff เรียก `national-id/reveal` | 403 |
| T-05 | HR Admin เรียก `national-id/reveal` โดยไม่ระบุเหตุผล | 422 |
| T-06 | HR Admin เรียก `national-id/reveal` พร้อมเหตุผล | 200 และมีแถว `reveal_national_id` ใน audit |
| T-07 | Viewer เรียก export | 403 |
| T-08 | บุคลากรย้ายออกจากหอ A แล้ว Dept Admin ของหอ A เรียกดู D2 | 404 |
| T-09 | HR Admin พยายามมอบ SUPER_ADMIN | 403 |
| T-10 | ผู้ใช้ถูกปิดบัญชีระหว่างที่ session ยังไม่หมดอายุ | request ถัดไปได้ 401 |
| T-11 | โค้ดลืม `SET LOCAL ROLE` (ทดสอบที่ชั้น DB) | query ล้มเหลว (fail-closed) |
| T-12 | `app_user` query `staff_personal_details` โดยไม่มีสิทธิ์ (ทดสอบ RLS ด้วย pgTAP) | 0 แถว |
