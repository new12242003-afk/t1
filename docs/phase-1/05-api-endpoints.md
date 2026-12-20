# 05 — API Endpoint Design

> Phase 1 · ร่างเพื่อให้ผู้ใช้ตรวจ · 2026-12-20 · ส่งมอบข้อ 7
> Rust API (Axum) อยู่บนเครือข่ายภายในเท่านั้น และมีผู้เรียกคือ Next.js server รายเดียว **ไม่มี Public API** (v2 §7)

## 1. ข้อตกลงร่วม

| เรื่อง | ข้อตกลง |
|---|---|
| Base path | `/api/v1` |
| Authentication | ทุก endpoint ต้องมี `Authorization: Bearer <session token>` ยกเว้น `POST /auth/login` และ health check Next.js อ่าน token จาก cookie `__Host-session` แล้วแนบมา |
| รูปแบบข้อมูล | JSON แบบ camelCase, วันที่เป็น `YYYY-MM-DD` (ค.ศ.), เวลาเป็น RFC 3339 UTC, ID เป็น UUID |
| Pagination | `limit` (ค่าเริ่มต้น 25 สูงสุด 100) และ `cursor` ซึ่งเป็นค่าทึบ ผลลัพธ์อยู่ในรูป `{ "data": [...], "page": { "nextCursor": "…", "prevCursor": "…", "total": 1234 } }` |
| การเรียงลำดับ | `sort` รับเฉพาะค่าใน whitelist ของแต่ละ endpoint เช่น `name`, `-name`, `staffCode` หรือ `-updatedAt` |
| ตัวกรองหน่วยงาน | `unitId` โดย `includeDescendants=true` เป็นค่าเริ่มต้น |
| Optimistic locking | `PATCH` และ `PUT` ของข้อมูลที่มี `rowVersion` ต้องส่ง `If-Match: "<rowVersion>"` ถ้าไม่ส่งได้ 428 ถ้าค่าไม่ตรงได้ 412 |
| Error | ใช้ RFC 9457 `application/problem+json` และเพิ่มฟิลด์ `code`, `requestId` และ `errors[]` สำหรับ validation โดยข้อความเป็นภาษาไทย |
| Request ID | header `X-Request-Id` ส่งต่อมาจาก Next.js ถ้าไม่มี API สร้างใหม่ และส่งกลับไปใน response |
| Rate limit | header `RateLimit-*` และตอบ 429 เมื่อเกิน |
| Idempotency | ใช้กลไกตามธรรมชาติของข้อมูล เช่น รหัสบุคลากรที่ unique และการเปลี่ยนสถานะ import ที่ทำได้ครั้งเดียว จึงไม่ต้องมี idempotency key |

### 1.1 Status code

| Code | ใช้เมื่อ |
|---|---|
| 200 / 201 / 204 | สำเร็จ / สร้างแล้ว / ไม่มีเนื้อหาตอบกลับ |
| 202 | งาน async เช่น Import |
| 400 | request ผิดรูปแบบหรือ cursor ไม่ตรงกับตัวกรอง |
| 401 | ไม่มี session หรือ session หมดอายุ |
| 403 | อยู่ในขอบเขตแต่ไม่มี permission |
| 404 | ไม่พบข้อมูล **หรืออยู่นอกขอบเขตของผู้ใช้** |
| 409 | ข้อมูลซ้ำหรือสถานะขัดแย้ง เช่น ปิดหน่วยงานที่ยังมีคน |
| 412 / 428 | `If-Match` ไม่ตรง / ไม่ได้ส่ง `If-Match` |
| 413 / 415 | ไฟล์ใหญ่เกิน / ชนิดไฟล์ไม่รองรับ |
| 422 | validation ไม่ผ่าน |
| 429 | เกิน rate limit |
| 500 / 503 | ข้อผิดพลาดภายใน โดยไม่เปิดเผยรายละเอียด / ระบบไม่พร้อม |

### 1.2 ตัวอย่าง

```http
GET /api/v1/hospitals/0193f5c2-…/staff?q=สมชาย&unitId=0193f5c3-…&staffTypeId=0193f5c4-…&sort=name&limit=25
Authorization: Bearer <session token>
X-Request-Id: 0193f5c5-…
```

```json
{
  "data": [
    {
      "id": "0193f5d0-…",
      "staffCode": "N0123",
      "namePrefixTh": "นาง",
      "firstNameTh": "สมชาย",
      "lastNameTh": "ตัวอย่าง",
      "position": { "id": "…", "nameTh": "พยาบาลวิชาชีพ", "level": "ชำนาญการ" },
      "unit": { "id": "…", "nameTh": "หอผู้ป่วยอายุรกรรม 1" },
      "staffType": { "id": "…", "nameTh": "ข้าราชการ" },
      "photoUrl": "/api/files/staff/0193f5d0-…/photo?size=card",
      "workContacts": [{ "type": "extension", "value": "1234" }]
    }
  ],
  "page": { "nextCursor": "eyJ…", "prevCursor": null, "total": 1 }
}
```

ข้อมูลในตัวอย่างเป็นข้อมูลสมมติ

```json
{
  "type": "https://hr.example.invalid/problems/validation",
  "title": "ข้อมูลไม่ถูกต้อง",
  "status": 422,
  "code": "validation_failed",
  "requestId": "0193f5c5-…",
  "errors": [
    { "field": "staffCode", "code": "duplicate", "message": "รหัสบุคลากรนี้มีอยู่แล้วในโรงพยาบาล" }
  ]
}
```

## 2. Endpoint

คอลัมน์ "สิทธิ์" อ้างถึง permission ใน [04](04-rbac-permission-matrix.md) ทุก endpoint ตรวจขอบเขตด้วย ตัวอย่างเช่น `/staff/{id}` จะตรวจว่าบุคลากรคนนั้นอยู่ในขอบเขตของบทบาทที่ให้ permission นั้นมา

### 2.1 Authentication และบัญชีของตัวเอง

| Method | Path | คำอธิบาย | สิทธิ์ |
|---|---|---|---|
| POST | `/auth/login` | ส่ง `{username, password}` ได้ session หรือ `{mfaRequired: true}` | ไม่ต้อง login แต่มี rate limit |
| POST | `/auth/mfa/verify` | ส่งรหัส TOTP เพื่อยกระดับ session เป็น `auth_level = mfa` | session ระดับ password |
| POST | `/auth/logout` | ยกเลิก session ปัจจุบัน | session |
| GET | `/auth/me` | ผู้ใช้, staff ที่ผูกไว้, บทบาท, ขอบเขต และรายการ permission สำหรับ UI | session |
| POST | `/auth/password` | เปลี่ยนรหัสผ่านโดยต้องใส่รหัสเดิม แล้วยกเลิก session อื่นทั้งหมด | session |
| POST | `/auth/mfa/setup`, `/auth/mfa/confirm` | ลงทะเบียน TOTP | session |
| GET | `/auth/sessions` | รายการ session ของตัวเอง | session |
| DELETE | `/auth/sessions/{sessionId}` | ยกเลิก session ของตัวเอง | session |

### 2.2 Dashboard และโรงพยาบาล

| Method | Path | คำอธิบาย | สิทธิ์ |
|---|---|---|---|
| GET | `/hospitals` | โรงพยาบาลที่ผู้ใช้มีบทบาทอยู่ | session |
| POST | `/hospitals` | เพิ่มโรงพยาบาล | `hospital.manage` |
| PATCH | `/hospitals/{hospitalId}` | แก้ข้อมูลโรงพยาบาล | `hospital.manage` |
| GET | `/hospitals/{hospitalId}/dashboard?groupByUnitTypeId=` | จำนวนทั้งหมด, ที่ปฏิบัติงาน, แยกตามมิติหน่วยงานที่เลือก วิชาชีพ และประเภทบุคลากร, หน่วยที่มีคนมากที่สุด 10 อันดับ | `dashboard.read` |

### 2.3 โครงสร้างหน่วยงาน

| Method | Path | คำอธิบาย | สิทธิ์ |
|---|---|---|---|
| GET | `/hospitals/{hospitalId}/unit-types` | ประเภทหน่วยงาน รวมรายการที่เป็นตัวกรอง | `org.read` |
| POST | `/hospitals/{hospitalId}/unit-types` | เพิ่มประเภท | `org.manage` |
| PATCH | `/unit-types/{unitTypeId}` | แก้ประเภท, `isFilterDimension` หรือ `isActive` | `org.manage` |
| GET | `/hospitals/{hospitalId}/org-units/tree?includeInactive=&withCounts=` | ต้นไม้ทั้งโรงพยาบาลพร้อมจำนวนคน | `org.read` |
| GET | `/org-units/{unitId}` | รายละเอียด, breadcrumb, หัวหน้า และจำนวนคนในหน่วยโดยตรงและรวมหน่วยย่อย | `org.read` |
| POST | `/org-units` | เพิ่มหน่วย `{hospitalId, parentUnitId, unitTypeId, code, nameTh, nameEn}` | `org.manage` |
| PATCH | `/org-units/{unitId}` | แก้ชื่อ รหัส ประเภท หรือลำดับ (If-Match) | `org.manage` |
| POST | `/org-units/{unitId}/move` | `{newParentUnitId}` (If-Match) | `org.manage` |
| POST | `/org-units/{unitId}/deactivate` | `{effectiveDate, reason}` ถ้ายังมีหน่วยลูกหรือบุคลากรได้ 409 | `org.manage` |
| POST | `/org-units/{unitId}/reactivate` | เปิดใช้งานอีกครั้ง | `org.manage` |
| PUT | `/org-units/{unitId}/head` | `{staffId, unitRole, startDate, orderRef}` สร้าง assignment ของหัวหน้า | `staff.employment.manage` |
| GET | `/org-units/{unitId}/staff?includeDescendants=&…` | รายชื่อบุคลากรในหน่วย ใช้ตัวกรองและ pagination แบบเดียวกับ §2.5 | `staff.directory.read` |

### 2.4 ข้อมูลหลัก

| Method | Path | คำอธิบาย | สิทธิ์ |
|---|---|---|---|
| GET | `/hospitals/{hospitalId}/positions` (และ `staff-types`, `professional-types`, `skills`) | รายการทั้งหมด กรอง `isActive` ได้ | session |
| POST | `/hospitals/{hospitalId}/positions` (และชุดเดียวกัน) | เพิ่มรายการ | `master_data.manage` |
| PATCH | `/positions/{id}` (และ `/staff-types/{id}`, `/professional-types/{id}`, `/skills/{id}`) | แก้ไข และปิดใช้งานด้วย `isActive=false` | `master_data.manage` |

### 2.5 บุคลากร

| Method | Path | คำอธิบาย | สิทธิ์ |
|---|---|---|---|
| GET | `/hospitals/{hospitalId}/staff` | รายชื่อ ค้นหา กรอง เรียง และแบ่งหน้า พารามิเตอร์: `q`, `unitId`, `includeDescendants`, `staffTypeId`, `professionalTypeId`, `positionId`, `status`, `sort`, `cursor`, `limit` | `staff.directory.read` |
| POST | `/hospitals/{hospitalId}/staff` | เพิ่มบุคลากร โดยบันทึก staff + employment record + primary assignment + contacts และ personal details (ถ้ามี) ใน transaction เดียว | `staff.create` และ `staff.personal.update` ถ้าส่งข้อมูล D3 |
| GET | `/staff/{staffId}?include=professional,employment` | โปรไฟล์ แต่ละ section ต้องมีสิทธิ์ของตัวเอง section ที่ไม่มีสิทธิ์จะไม่ถูกส่งมา | `staff.directory.read` และสิทธิ์ของแต่ละ section |
| PATCH | `/staff/{staffId}` | แก้ข้อมูล D1 (If-Match) | `staff.update` |
| POST | `/staff/{staffId}/deactivate` | `{reason, effectiveDate}` ปิด employment และ assignment ที่ยังเปิดอยู่ใน transaction เดียว | `staff.deactivate` |
| POST | `/staff/{staffId}/reactivate` | เปิดใช้งาน และต้องสร้าง employment record ใหม่ | `staff.deactivate` และ `staff.employment.manage` |
| GET | `/staff/{staffId}/photo?size=thumb\|card\|profile` | stream รูป ใช้ `Cache-Control: private` | `staff.directory.read` |
| PUT / DELETE | `/staff/{staffId}/photo` | อัปโหลดแบบ multipart / ลบรูป | `staff.update` |
| GET | `/staff/{staffId}/personal-details` | ข้อมูล D3 โดยเลขบัตรเป็นแบบ mask และ**บันทึก audit `read_personal`** | `staff.personal.read` |
| PUT | `/staff/{staffId}/personal-details` | แก้ข้อมูล D3 (If-Match) | `staff.personal.update` |
| POST | `/staff/{staffId}/national-id/reveal` | ต้องส่ง `{reason}` จึงได้เลขบัตรเต็ม และ**บันทึก audit** พร้อม rate limit | `staff.national_id.reveal` |
| GET / POST | `/staff/{staffId}/contacts` | ดู / เพิ่มช่องทางติดต่องาน | อ่าน: `staff.directory.read` · เขียน: `staff.update` |
| PATCH / DELETE | `/contacts/{contactId}` | แก้ / ลบ | `staff.update` |
| GET / POST | `/staff/{staffId}/employment-records` | ดู / เพิ่มประวัติการจ้างงาน | อ่าน: `staff.professional.read` · เขียน: `staff.employment.manage` |
| PATCH | `/employment-records/{id}` | แก้หรือปิดการจ้างงาน | `staff.employment.manage` |
| GET | `/staff/{staffId}/assignments` | ประวัติตำแหน่งและหน่วยงานทั้งหมด | `staff.professional.read` |
| POST | `/staff/{staffId}/assignments/transfer` | `{unitId, positionId, effectiveDate, orderRef}` ปิดสังกัดหลักเดิมและเปิดใหม่ใน transaction เดียว | `staff.employment.manage` (ขอบเขตต้องครอบคลุมทั้งหน่วยต้นทางและปลายทาง) |
| POST | `/staff/{staffId}/assignments` | เพิ่มงานรองหรือช่วยราชการ | `staff.employment.manage` |
| PATCH | `/assignments/{assignmentId}` | แก้ไขหรือปิดด้วย `endDate` | `staff.employment.manage` |
| GET / POST | `/staff/{staffId}/education-records` | ดู / เพิ่มการศึกษา | อ่าน: `staff.professional.read` · เขียน: `staff.qualification.manage` |
| PATCH / DELETE | `/education-records/{id}` | แก้ / ลบ | `staff.qualification.manage` |
| GET / POST | `/staff/{staffId}/licenses` | ดู / เพิ่มใบอนุญาต | อ่านและเขียนตามแถวบน |
| PATCH / DELETE | `/licenses/{id}` | แก้ / ลบ | `staff.qualification.manage` |
| GET / POST | `/staff/{staffId}/training-records` | ดู / เพิ่มการอบรม | อ่านและเขียนตามแถวบน |
| PATCH / DELETE | `/training-records/{id}` | แก้ / ลบ | `staff.qualification.manage` |
| GET / PUT | `/staff/{staffId}/skills` | ดู / แทนที่ทักษะทั้งชุด | อ่าน: `staff.professional.read` · เขียน: `staff.qualification.manage` |
| GET | `/staff/{staffId}/documents` | รายการเอกสาร กรองตาม classification ที่ผู้ใช้มีสิทธิ์ | `staff.document.read_internal` หรือ `staff.document.read_restricted` |
| POST | `/staff/{staffId}/documents` | อัปโหลดแบบ multipart `{documentType, classification}` | `staff.document.manage` และสิทธิ์อ่านระดับเดียวกัน |
| GET | `/documents/{documentId}/content` | stream ไฟล์แบบ `attachment` และ**บันทึก audit `download_document`** | ตาม classification ของเอกสาร |
| DELETE | `/documents/{documentId}` | soft delete | `staff.document.manage` |
| GET / POST | `/staff/{staffId}/compensation-records` | เงินเดือน รอคำตอบ Q-05 ถ้าอ่านจะบันทึก audit | `staff.compensation.read` / `staff.compensation.manage` |
| GET | `/staff/{staffId}/history` | ประวัติการแก้ไขของบุคลากรคนนี้จาก audit | `audit.read` |

### 2.6 ผู้ใช้และสิทธิ์

| Method | Path | คำอธิบาย | สิทธิ์ |
|---|---|---|---|
| GET | `/users?hospitalId=&q=&status=` | รายการบัญชี | `user.read` |
| POST | `/users` | `{username, displayName, email, staffId}` ระบบสร้างรหัสผ่านชั่วคราวแบบใช้ครั้งเดียว และบังคับเปลี่ยนเมื่อ login ครั้งแรก | `user.manage` |
| GET | `/users/{userId}` | รายละเอียดบัญชี | `user.read` |
| PATCH | `/users/{userId}` | แก้ชื่อที่แสดง การผูก staff หรือ status (If-Match) | `user.manage` |
| POST | `/users/{userId}/reset-password` | ออกรหัสผ่านชั่วคราวใหม่และยกเลิกทุก session | `user.manage` |
| POST | `/users/{userId}/unlock` | ปลดล็อกบัญชี | `user.manage` |
| POST | `/users/{userId}/mfa/reset` | รีเซ็ต MFA | `user.manage` |
| POST | `/users/{userId}/sessions/revoke` | ยกเลิกทุก session ของผู้ใช้ | `user.manage` |
| GET | `/users/{userId}/roles` | บทบาทและขอบเขต | `user.read` |
| POST | `/users/{userId}/roles` | `{roleId, hospitalId, scopeUnitId, expiresAt, reason}` | `role.assign` (ตามกฎใน 04 §6) |
| DELETE | `/user-roles/{userRoleId}` | ถอนบทบาทด้วยการตั้ง `revoked_at` | `role.assign` |
| GET | `/roles`, `/roles/{roleId}` | บทบาทพร้อม permission | `user.read` |
| PUT | `/roles/{roleId}/permissions` | แทนที่ชุด permission ของบทบาท | `role.manage` |
| GET | `/permissions` | รายการ permission | `user.read` |

### 2.7 Import (ตาม 10 ขั้นตอนใน v1 §7)

| Method | Path | คำอธิบาย | สิทธิ์ |
|---|---|---|---|
| GET | `/imports/templates/{kind}?format=xlsx\|csv` | ไฟล์แม่แบบที่มีหัวคอลัมน์ภาษาไทยและคำอธิบาย | `import.upload` |
| POST | `/hospitals/{hospitalId}/imports` | multipart `{file, kind, mode}` ได้ **202** `{importId}` จากนั้น worker ตรวจไฟล์ในขั้นที่ 1–7 | `import.upload` |
| GET | `/hospitals/{hospitalId}/imports` | ประวัติการนำเข้า | `import.upload` |
| GET | `/imports/{importId}` | สถานะ จำนวนแถวที่ valid/warning/error และสรุป | `import.upload` |
| GET | `/imports/{importId}/rows?status=&cursor=` | Preview พร้อมข้อผิดพลาดรายแถว ข้อมูล D3 แสดงแบบ mask | `import.upload` |
| GET | `/imports/{importId}/error-report` | ดาวน์โหลดรายการข้อผิดพลาดเป็น xlsx | `import.upload` |
| POST | `/imports/{importId}/confirm` | ขั้นที่ 8 (If-Match) ได้ 202 แล้ว worker บันทึกในขั้นที่ 9 ใน transaction เดียว ถ้ายังมีแถว error ได้ 409 | `import.confirm` |
| POST | `/imports/{importId}/cancel` | ยกเลิกและล้างไฟล์ | `import.upload` |

### 2.8 Export

| Method | Path | คำอธิบาย | สิทธิ์ |
|---|---|---|---|
| POST | `/hospitals/{hospitalId}/exports` | ส่ง `{format: xlsx\|csv, filters, fields[], reason}` ระบบตรวจว่าผู้ใช้มีสิทธิ์ในทุกฟิลด์ที่ขอ แล้ว stream ไฟล์ออกไป จำกัด 20,000 แถว และ**บันทึก audit `export`** พร้อมตัวกรอง ฟิลด์ และจำนวนแถว | `export.directory`, `export.professional` และ `export.personal` ตามระดับของฟิลด์ |

CSV ใส่ UTF-8 BOM เพื่อให้ Excel แสดงภาษาไทยถูกต้อง และทุกเซลล์ที่ขึ้นต้นด้วย `= + - @` จะถูกใส่ `'` นำหน้าเพื่อป้องกัน formula injection

### 2.9 Audit และ Health

| Method | Path | คำอธิบาย | สิทธิ์ |
|---|---|---|---|
| GET | `/hospitals/{hospitalId}/audit-logs?entityType=&entityId=&actorUserId=&action=&from=&to=&cursor=` | ค้นหา Audit Log | `audit.read` |
| GET | `/health/live` | process ยังทำงาน | เครือข่ายภายในเท่านั้น |
| GET | `/health/ready` | ฐานข้อมูลและ Redis (ถ้าเปิดใช้) พร้อมใช้งาน | เครือข่ายภายในเท่านั้น |

## 3. ฝั่ง Next.js

- **หน้า UI:** ดูรายการเส้นทางใน [06](06-folder-structure.md)
- **Server Actions** ใช้กับการแก้ไขข้อมูลทั้งหมด แต่ละ action เรียก Rust API พร้อม session token โดย Next.js ตรวจ Origin ของ request ด้วย
- **`/api/files/[...path]`** เป็น route handler ที่ proxy ไฟล์ (รูป เอกสาร และ Export) ไปยัง Rust แบบ stream พร้อมแนบ session ทำให้ browser ไม่เคยรู้ URL ของ Rust API

## 4. การออกแบบ DTO ใน Rust

- แต่ละระดับข้อมูลมี struct ของตัวเอง ได้แก่ `StaffListItem` (D1), `StaffProfile` ซึ่งมี section `professional: Option<ProfessionalSection>`, `PersonalDetailsMasked` (D3) และ `NationalIdRevealed` (D4)
- **ฟิลด์ D3/D4 จึงหลุดไปอยู่ใน response ระดับ D1 ไม่ได้** เพราะ compiler บังคับที่ระดับ type
- ข้อมูล D3/D4 อยู่ใน endpoint แยก จึงไม่มีการดึงมาโดยไม่จำเป็น และเขียน audit ได้ตรงจุด
- Request DTO ใช้ `#[serde(deny_unknown_fields)]` และแปลงเป็น newtype ที่ตรวจข้อมูลแล้ว เช่น `StaffCode`, `ThaiNationalId` (ตรวจ checksum หลักที่ 13) และ `PersonName` ก่อนถึง business logic
- สร้างเอกสาร OpenAPI จากโค้ดเพื่อให้ Next.js generate type ได้ (เครื่องมือ เช่น `utoipa` ต้องขออนุมัติตอนเริ่ม Phase 4)

## 5. ลำดับ Middleware (tower)

1. `X-Request-Id`: รับค่าที่ส่งมาหรือสร้างใหม่
2. Tracing: บันทึก log โดยปิดค่าของ `Authorization` และ `Cookie`
3. Timeout ต่อ request (เช่น 15 วินาที ส่วนอัปโหลดใช้ค่าแยก)
4. Body size limit (JSON 1 MB, รูป 5 MB, เอกสาร 10 MB, Import 10 MB)
5. Rate limit ต่อ IP และต่อผู้ใช้
6. Authentication extractor `CurrentUser` (route ที่ต้อง login)
7. Handler ตรวจ permission และขอบเขต แล้วเปิด transaction ที่ตั้ง role และ context

## 6. ค่า Rate limit เริ่มต้น (ปรับใน Phase 8–9)

| กลุ่ม | ค่าที่เสนอ |
|---|---|
| `POST /auth/login` | 5 ครั้งต่อนาทีต่อบัญชี, 20 ครั้งต่อนาทีต่อ IP และล็อกบัญชีแบบไล่ระดับเมื่อผิดติดกัน |
| API ทั่วไป | 300 request ต่อนาทีต่อผู้ใช้ |
| `national-id/reveal` | 20 ครั้งต่อวันต่อผู้ใช้ |
| Export | 10 ครั้งต่อชั่วโมงต่อผู้ใช้ |
| Import upload | 10 ครั้งต่อชั่วโมงต่อผู้ใช้ |
