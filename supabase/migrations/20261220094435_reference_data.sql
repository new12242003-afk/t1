-- Permissions and built-in roles. Source: docs/phase-1/04-rbac-permission-matrix.md

insert into app.permissions (code, description_th, data_class) values
  ('dashboard.read', 'ดูแดชบอร์ด', null),
  ('org.read', 'ดูโครงสร้างหน่วยงาน', null),
  ('org.manage', 'จัดการหน่วยงานและประเภทหน่วยงาน', null),
  ('master_data.manage', 'จัดการตำแหน่ง ประเภทบุคลากร วิชาชีพ และทักษะ', null),
  ('staff.directory.read', 'ดูรายชื่อและโปรไฟล์พื้นฐาน', 'D1'),
  ('staff.professional.read', 'ดูประวัติวิชาชีพและการปฏิบัติงาน', 'D2'),
  ('staff.personal.read', 'ดูข้อมูลส่วนบุคคล', 'D3'),
  ('staff.national_id.reveal', 'เปิดดูเลขบัตรประชาชนเต็มโดยระบุเหตุผล', 'D4'),
  ('staff.create', 'เพิ่มบุคลากร', 'D1'),
  ('staff.update', 'แก้ข้อมูลพื้นฐาน ช่องทางติดต่องาน และรูป', 'D1'),
  ('staff.deactivate', 'ปิดและเปิดใช้งานบุคลากร', null),
  ('staff.employment.manage', 'จัดการการจ้างงาน การย้าย และการแต่งตั้ง', 'D2'),
  ('staff.qualification.manage', 'จัดการการศึกษา ใบอนุญาต การอบรม และทักษะ', 'D2'),
  ('staff.personal.update', 'แก้ข้อมูลส่วนบุคคล', 'D3'),
  ('staff.document.read_internal', 'ดูเอกสารภายใน', 'D2'),
  ('staff.document.read_restricted', 'ดูเอกสารส่วนบุคคล', 'D3'),
  ('staff.document.manage', 'อัปโหลดและลบเอกสาร', null),
  ('import.upload', 'อัปโหลดและตรวจสอบไฟล์นำเข้า', null),
  ('import.confirm', 'ยืนยันการนำเข้าข้อมูล', null),
  ('export.directory', 'ส่งออกข้อมูลพื้นฐาน', 'D1'),
  ('export.professional', 'ส่งออกประวัติวิชาชีพ', 'D2'),
  ('export.personal', 'ส่งออกข้อมูลส่วนบุคคล', 'D3'),
  ('user.read', 'ดูบัญชีผู้ใช้และบทบาท', null),
  ('user.manage', 'จัดการบัญชีผู้ใช้', null),
  ('role.assign', 'มอบและถอนบทบาท', null),
  ('role.manage', 'แก้สิทธิ์ของบทบาท', null),
  ('audit.read', 'ดู Audit Log', null),
  ('hospital.manage', 'จัดการข้อมูลโรงพยาบาล', null);

insert into app.roles (code, name_th, description, allowed_scope_kinds, is_builtin) values
  ('SUPER_ADMIN', 'ผู้ดูแลระบบสูงสุด', 'ดูแลทั้งระบบ ไม่เห็นเลขบัตรเต็มโดยอัตโนมัติ', '{system}', true),
  ('HR_ADMIN', 'ผู้ดูแลงานบุคคล', 'ดูแลข้อมูลบุคลากร โครงสร้าง และผู้ใช้ของโรงพยาบาล', '{hospital}', true),
  ('HR_STAFF', 'เจ้าหน้าที่งานบุคคล', 'บันทึกและแก้ไขประวัติบุคลากร', '{hospital,unit}', true),
  ('DEPARTMENT_ADMIN', 'ผู้ดูแลหน่วยงาน', 'ดูแลข้อมูลบุคลากรในหน่วยที่ได้รับมอบ', '{unit}', true),
  ('DEPARTMENT_STAFF', 'เจ้าหน้าที่หน่วยงาน', 'ดูข้อมูลบุคลากรในหน่วยของตน', '{unit}', true),
  ('VIEWER', 'ผู้ดูข้อมูล', 'ดูรายชื่อและแดชบอร์ด', '{hospital,unit}', true),
  ('BREAK_GLASS', 'เปิดสิทธิ์ฉุกเฉิน', 'เปิดดูเลขบัตรเต็มชั่วคราว ไม่เกิน 1 ชั่วโมง', '{system}', true);

insert into app.role_permissions (role_id, permission_code)
select r.id, p.code
from app.roles r
join app.permissions p on case r.code
  when 'SUPER_ADMIN' then p.code <> 'staff.national_id.reveal'
  when 'HR_ADMIN' then p.code not in ('role.manage', 'hospital.manage')
  when 'HR_STAFF' then p.code in ('dashboard.read', 'org.read', 'staff.directory.read', 'staff.professional.read', 'staff.personal.read',
    'staff.create', 'staff.update', 'staff.employment.manage', 'staff.qualification.manage', 'staff.personal.update',
    'staff.document.read_internal', 'staff.document.read_restricted', 'staff.document.manage', 'import.upload',
    'export.directory', 'export.professional')
  when 'DEPARTMENT_ADMIN' then p.code in ('dashboard.read', 'org.read', 'staff.directory.read', 'staff.professional.read', 'staff.update',
    'staff.qualification.manage', 'staff.document.read_internal', 'staff.document.manage', 'export.directory', 'export.professional')
  when 'DEPARTMENT_STAFF' then p.code in ('dashboard.read', 'org.read', 'staff.directory.read', 'staff.professional.read', 'staff.document.read_internal')
  when 'VIEWER' then p.code in ('dashboard.read', 'org.read', 'staff.directory.read')
  when 'BREAK_GLASS' then p.code = 'staff.national_id.reveal'
  else false end;
