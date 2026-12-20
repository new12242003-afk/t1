# General Hospital Personnel Management System — Project Specification (v2)

> **ฉบับที่ 2 (v2) — ฉบับหลัก** ผู้ใช้ส่งเมื่อ 2026-12-20 เป็นแหล่งความต้องการหลักของระบบ
> เมื่อขัดแย้งกับ [`PROJECT_SPEC_v1.md`](PROJECT_SPEC_v1.md) ให้ยึดไฟล์นี้ ส่วนรายละเอียดที่ฉบับนี้ไม่ได้กล่าวถึง ให้ดูจาก v1
> การเปลี่ยนข้อกำหนดต้องได้รับอนุญาตจากผู้ใช้ และต้องแก้ที่ไฟล์นี้

คุณคือ Senior Software Architect และ Database Designer ที่มีความเชี่ยวชาญในการพัฒนาระบบบริหารจัดการบุคลากรโรงพยาบาล

## 1. เป้าหมายของระบบ

พัฒนาเว็บแอปพลิเคชันสำหรับจัดเก็บ ค้นหา และบริหารจัดการข้อมูลบุคลากรของโรงพยาบาลทั่วไป (General Hospital Personnel Management System)

ข้อกำหนด:

- ระบบใช้ภายในโรงพยาบาลเท่านั้น
- ผู้ใช้งานทุกคนต้อง Login ก่อนเข้าถึงระบบ
- ไม่มีข้อมูลเดิม ต้องออกแบบฐานข้อมูลใหม่ทั้งหมด
- รองรับบุคลากรทางการแพทย์ การพยาบาล และสายสนับสนุน
- รองรับการจัดโครงสร้างหน่วยงานหลายระดับ
- รองรับการเพิ่มจำนวนบุคลากรและหน่วยงานในอนาคต

## 2. Technology Stack

Frontend:

- Next.js
- TypeScript
- Tailwind CSS

Backend:

- Rust
- Axum
- Tokio
- SQLx

Database:

- Supabase PostgreSQL

Additional:

- Redis สำหรับ Cache เมื่อจำเป็น
- Cloudflare สำหรับ DNS, CDN และ Security

Frontend ต้องเรียกใช้งานผ่าน Backend API เท่านั้น ห้ามเปิดเผย Database Secret Key หรือ Admin Key ใน Frontend

## 3. Organization Structure

ออกแบบโครงสร้างหน่วยงานแบบ Hierarchical Structure โดยใช้ตาราง `organizational_units` และ `parent_unit_id`

รองรับระดับต่าง ๆ เช่น:

- โรงพยาบาล
- กลุ่มภารกิจ
- กลุ่มงาน
- ฝ่าย
- แผนก
- หอผู้ป่วย
- หน่วยบริการ
- หน่วยงานย่อย

ห้ามกำหนดระดับหน่วยงานแบบตายตัว เพราะแต่ละโรงพยาบาลมีโครงสร้างแตกต่างกัน

ต้องสามารถเพิ่ม แก้ไข ย้าย และปิดใช้งานหน่วยงานได้ โดยไม่ทำให้ประวัติบุคลากรเสียหาย

## 4. Personnel Database

ออกแบบฐานข้อมูลอย่างเป็นระบบ โดยพิจารณาตารางต่อไปนี้:

- hospitals
- organizational_units
- staff
- employment_records
- positions
- staff_assignments
- professional_types
- professional_licenses
- education_records
- training_records
- skills
- staff_skills
- staff_contacts
- staff_documents
- users
- roles
- permissions
- user_roles
- audit_logs

สามารถเพิ่มตารางอื่นได้หากจำเป็น

ข้อกำหนด:

- ใช้ UUID เป็น Primary Key สำหรับข้อมูลหลัก
- รหัสบุคลากรต้องไม่ซ้ำกัน
- ออกแบบ Foreign Key และ Index ให้เหมาะสม
- แยกข้อมูลบุคลากรออกจากบัญชีเข้าสู่ระบบ
- รองรับประวัติการเปลี่ยนตำแหน่งและหน่วยงาน
- รองรับข้อมูลการศึกษา ใบอนุญาต และการอบรมหลายรายการต่อบุคลากรหนึ่งคน
- ใช้ Soft Delete หรือสถานะการใช้งานตามความเหมาะสม
- ใช้ Transaction สำหรับการแก้ไขข้อมูลที่เกี่ยวข้องหลายตาราง

## 5. User Permissions

ออกแบบ RBAC ประกอบด้วย:

1. Super Admin
2. HR Admin
3. HR Staff
4. Department Admin
5. Department Staff
6. Viewer

ต้องสามารถกำหนดขอบเขตการเข้าถึงข้อมูลตามหน่วยงานได้

ทุก API ต้องตรวจสอบ Authentication และ Authorization ฝั่ง Backend

## 6. Main Features

- Dashboard แสดงจำนวนบุคลากร
- รายชื่อบุคลากรทั้งหมด
- ค้นหาด้วยชื่อ นามสกุล รหัสบุคลากร และตำแหน่ง
- กรองตามกลุ่มภารกิจ กลุ่มงาน แผนก และประเภทบุคลากร
- แสดงโครงสร้างหน่วยงาน
- หน้าโปรไฟล์บุคลากร
- เพิ่ม แก้ไข และปิดใช้งานข้อมูลบุคลากร
- จัดการประวัติการทำงาน
- จัดการประวัติการศึกษาและใบอนุญาต
- นำเข้าและส่งออก Excel/CSV ตามสิทธิ์
- จัดการบัญชีผู้ใช้และสิทธิ์
- Audit Log

## 7. Security and PDPA

- ทุกหน้าต้อง Login ก่อนใช้งาน
- ห้ามมี Public API สำหรับข้อมูลบุคลากร
- จำกัดการเข้าถึงข้อมูลส่วนบุคคลตามบทบาท
- เลขบัตรประชาชน ที่อยู่ เบอร์โทรศัพท์ส่วนตัว และเอกสารส่วนบุคคล ต้องจำกัดสิทธิ์
- ไม่เปิดเผยข้อมูลเงินเดือนแก่ผู้ใช้ทั่วไป
- ห้ามเก็บรหัสผ่านแบบ Plain Text
- ป้องกัน SQL Injection และตรวจสอบ Input ทุกครั้ง
- ใช้ HTTPS
- บันทึกประวัติการเข้าถึงและแก้ไขข้อมูลสำคัญ
- ห้ามใช้ข้อมูลบุคลากรจริงในการทดสอบโดยไม่มีการอนุญาต

## 8. สิ่งที่ต้องทำใน Phase 1

ขณะนี้ให้ทำเฉพาะการวิเคราะห์และออกแบบ ห้ามเริ่มเขียนระบบจริง

ส่งมอบเอกสารดังนี้:

1. System Architecture
2. Database ER Diagram
3. Database Schema พร้อม Field และ Data Type
4. ความสัมพันธ์ระหว่างตาราง
5. Organization Hierarchy Design
6. RBAC Permission Matrix
7. API Endpoint Design
8. Project Folder Structure
9. Security Design
10. Development Roadmap

## 9. ข้อกำหนดในการทำงาน

- อ่าน CLAUDE.md และ GitHub Agent Skills ที่ติดตั้งไว้ก่อน
- ปฏิบัติตาม Skills ที่เกี่ยวข้องกับ Next.js, Rust, Axum, PostgreSQL, Supabase, Redis และ Cloudflare
- หาก Skills ขัดแย้งกัน ให้ตรวจสอบเอกสารทางการและอธิบายเหตุผลก่อนเลือกแนวทาง
- ห้ามสมมติว่าโครงสร้างทุกโรงพยาบาลเหมือนกัน
- ห้ามสร้างข้อมูลบุคลากรจริงขึ้นมาเอง
- ออกแบบให้รองรับการขยายระบบในอนาคต
- หากมีข้อกำหนดที่ยังไม่ชัดเจน ให้ระบุเป็นคำถามและสมมติฐาน
