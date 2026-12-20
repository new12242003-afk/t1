# 03 — Organization Hierarchy Design

> Phase 1 · ร่างเพื่อให้ผู้ใช้ตรวจ · 2026-12-20 · ส่งมอบข้อ 5
> Field และ type ของตารางอยู่ใน [02 §4.1](02-database-design.md)

## 1. ความต้องการ

- โครงสร้างเป็นต้นไม้หลายระดับ ใช้ตาราง `organizational_units` กับคอลัมน์ `parent_unit_id` (v2 §3)
- **ห้ามกำหนดระดับตายตัว** เพราะแต่ละโรงพยาบาลมีระดับ จำนวนชั้น และชื่อต่างกัน
- ต้องเพิ่ม แก้ไข ย้าย และปิดใช้งานหน่วยงานได้ **โดยไม่ทำให้ประวัติบุคลากรเสียหาย**
- เลือกหน่วยใดก็ได้เพื่อดูบุคลากรทั้งหมดในหน่วยนั้นรวมหน่วยย่อย และแสดงจำนวนคน
- กำหนดหัวหน้าหน่วยงานได้ (v1 §4.3)
- กรองรายชื่อตามกลุ่มภารกิจ กลุ่มงาน และแผนก ได้ โดยไม่ hardcode ระดับเหล่านี้ไว้ในโค้ด (v2 §6)

## 2. โมเดล

```mermaid
flowchart TB
    H["hospitals"] --> T["unit_types<br/>ป้ายกำกับระดับที่แต่ละโรงพยาบาลกำหนดเอง"]
    H --> U["organizational_units<br/>parent_unit_id = แหล่งข้อมูลจริง"]
    T --> U
    U --> P["organizational_unit_paths<br/>closure table ที่ trigger คำนวณ"]
    U --> A["staff_assignments<br/>อ้างถึง unit_id ที่ไม่เปลี่ยน"]
```

1. **`unit_types` เป็นแค่ป้ายกำกับ** เช่น "กลุ่มภารกิจ", "หอผู้ป่วย" หรือ "หน่วยบริการ" แต่ละโรงพยาบาลสร้างเอง ระบบไม่มีคอลัมน์ `level` และไม่บังคับว่าประเภทใดต้องอยู่ใต้ประเภทใด หน่วยประเภทเดียวกันจึงอยู่คนละความลึกได้
2. **`parent_unit_id` เป็นแหล่งข้อมูลจริง** (adjacency list) ตามข้อกำหนด
3. **`organizational_unit_paths` เป็น closure table** ที่ trigger คำนวณให้ เก็บทุกคู่ (บรรพบุรุษ, ลูกหลาน, ระยะห่าง) รวมคู่ที่เป็นตัวเองซึ่งมีระยะ 0
4. ความลึกของหน่วยหาได้จาก `max(depth)` ในตารางเส้นทาง ระบบไม่เก็บระดับไว้

### 2.1 เหตุผลที่เลือก closure table

| ทางเลือก | อ่าน subtree | ตรวจสิทธิ์ตามขอบเขต (ทุก request) | ย้ายหน่วยงาน | ต้องใช้ extension |
|---|---|---|---|---|
| adjacency list + recursive CTE อย่างเดียว | ต้องรัน recursive ทุกครั้ง | ต้องรัน recursive ทุกครั้ง ช้าเมื่อเรียกบ่อย | แก้แถวเดียว | ไม่ต้อง |
| ltree (materialized path) | เร็ว ด้วย GiST | เร็ว | แก้ path ของทั้ง subtree | ต้องใช้ `ltree` ซึ่งยังไม่ได้ยืนยันว่ามีบน Supabase (V-02) |
| **adjacency + closure table (เลือกแบบนี้)** | **เร็ว ใช้แค่ index ธรรมดา** | **เร็ว ตรวจด้วย PK lookup ครั้งเดียว** | ลบและเพิ่มแถวเฉพาะ subtree ภายใน transaction | **ไม่ต้อง** |

ระบบตรวจขอบเขตสิทธิ์ (RBAC scope) และ RLS ในทุก request การตอบคำถาม "หน่วย X อยู่ใต้หน่วย Y หรือไม่" ด้วย lookup ครั้งเดียวจึงสำคัญที่สุด ส่วนจำนวนแถวของ closure ประมาณเท่ากับจำนวนหน่วย × ความลึกเฉลี่ย ซึ่งน้อยมาก เช่น 1,000 หน่วยที่ลึก 5 ชั้นมีราว 5,000 แถว

## 3. กฎความถูกต้อง

| กฎ | กลไก |
|---|---|
| หน่วยแม่และหน่วยลูกต้องอยู่โรงพยาบาลเดียวกัน | composite FK `(parent_unit_id, hospital_id)` → `(id, hospital_id)` |
| ประเภทหน่วยต้องเป็นของโรงพยาบาลเดียวกัน | composite FK `(unit_type_id, hospital_id)` |
| แต่ละโรงพยาบาลมีหน่วยรากได้หนึ่งหน่วย | unique index `(hospital_id) WHERE parent_unit_id IS NULL` |
| ห้ามเกิดวงจร | trigger ตรวจว่า parent ใหม่ไม่ได้อยู่ใน subtree ของตัวเอง |
| หน่วยพี่น้องที่ใช้งานอยู่ห้ามชื่อซ้ำ | partial unique index ([02 §4.1](02-database-design.md)) |
| ห้ามเปิดใช้งานหน่วยลูกที่อยู่ใต้หน่วยแม่ที่ปิดอยู่ | trigger |
| **ห้ามปิดหน่วยที่ยังมีหน่วยลูกที่ใช้งานอยู่ หรือยังมีบุคลากรสังกัดอยู่** | trigger ปฏิเสธพร้อมแจ้งจำนวนหน่วยลูกและบุคลากรที่ค้างอยู่ (ค่าที่แนะนำของ Q-14) |
| ห้ามลบหน่วยงานจริง | FK จาก `staff_assignments` เป็น RESTRICT และ `app_user` ไม่มีสิทธิ์ DELETE |

## 4. การทำงานหลัก

ทุกคำสั่งที่เปลี่ยนโครงสร้างทำในหนึ่ง transaction และเริ่มด้วย `pg_advisory_xact_lock` ต่อโรงพยาบาล (skill `lock-advisory`) เพื่อให้การเปลี่ยนโครงสร้างของโรงพยาบาลเดียวกันเกิดขึ้นทีละรายการ ป้องกันการย้ายสองครั้งพร้อมกันจนเกิดวงจร

```sql
select pg_advisory_xact_lock(hashtextextended('org:' || $1::text, 0));  -- $1 = hospital_id
```

### 4.1 เพิ่มหน่วยงาน

`INSERT` ลง `organizational_units` แล้ว trigger AFTER INSERT จะเพิ่มเส้นทางให้

```sql
insert into app.organizational_unit_paths (hospital_id, ancestor_unit_id, descendant_unit_id, depth)
select new.hospital_id, p.ancestor_unit_id, new.id, p.depth + 1
from app.organizational_unit_paths p
where p.descendant_unit_id = new.parent_unit_id
union all
select new.hospital_id, new.id, new.id, 0;
```

### 4.2 แก้ไขชื่อหรือข้อมูลหน่วยงาน

ใช้ `UPDATE` ร่วมกับ `row_version` (optimistic locking) โดยไม่แตะ closure table
- ค่าเดิมถูกเก็บใน `audit_logs` ผ่าน trigger
- trigger คำนวณ `search_text` ใหม่เฉพาะบุคลากรที่สังกัดหน่วยนั้นในปัจจุบัน

### 4.3 ย้ายหน่วยงาน (ย้ายทั้ง subtree)

`UPDATE parent_unit_id` แล้ว trigger BEFORE UPDATE ตรวจวงจร จากนั้น trigger AFTER UPDATE เชื่อมเส้นทางใหม่ด้วยรูปแบบมาตรฐานของ closure table

```sql
-- 1) ตรวจวงจร: parent ใหม่ต้องไม่อยู่ใน subtree ของหน่วยที่ย้าย
--    ถ้า query นี้คืน true ให้ RAISE EXCEPTION
select exists (select 1 from app.organizational_unit_paths
               where ancestor_unit_id = new.id and descendant_unit_id = new.parent_unit_id);

-- 2) ตัดเส้นทางจากบรรพบุรุษเดิมไปยังทุกหน่วยใน subtree
delete from app.organizational_unit_paths
where descendant_unit_id in (select descendant_unit_id from app.organizational_unit_paths
                             where ancestor_unit_id = new.id)
  and ancestor_unit_id in (select ancestor_unit_id from app.organizational_unit_paths
                           where descendant_unit_id = new.id and ancestor_unit_id <> new.id);

-- 3) เชื่อมบรรพบุรุษของ parent ใหม่เข้ากับทุกหน่วยใน subtree
insert into app.organizational_unit_paths (hospital_id, ancestor_unit_id, descendant_unit_id, depth)
select new.hospital_id, sup.ancestor_unit_id, sub.descendant_unit_id, sup.depth + sub.depth + 1
from app.organizational_unit_paths sup
cross join app.organizational_unit_paths sub
where sup.descendant_unit_id = new.parent_unit_id
  and sub.ancestor_unit_id = new.id;
```

**ผลต่อประวัติบุคลากร:** ไม่มีเลย เพราะ `staff_assignments.unit_id` ยังชี้ไปที่หน่วยเดิม การย้ายเปลี่ยนแค่ตำแหน่งของหน่วยในผัง บุคลากรในหน่วยจึงถูกนับใต้หน่วยแม่ใหม่ทันที ส่วนการย้ายครั้งนี้ถูกบันทึกใน `audit_logs` (ค่า parent เดิมและใหม่ พร้อมเวลา)

### 4.4 ปิดและเปิดใช้งานหน่วยงาน

- **ปิด:** `status = 'inactive'` และ `inactive_since = วันที่มีผล` ต้องผ่านกฎใน §3 คือไม่มีหน่วยลูกที่ใช้งานอยู่และไม่มี assignment ที่เปิดอยู่
- หน่วยที่ปิดแล้วยังแสดงในประวัติของบุคลากร เช่น "เคยสังกัดหอผู้ป่วย X (ปิดแล้ว)" แต่ไม่ปรากฏในตัวเลือกตอนสร้าง assignment ใหม่
- **เปิดใหม่:** หน่วยแม่ต้องยังใช้งานอยู่

### 4.5 กำหนดหัวหน้าหน่วยงาน

ระบบไม่ได้ใช้คอลัมน์ `head_staff_id` แต่เก็บหัวหน้าเป็น `staff_assignments` ที่ `unit_role` = head, acting_head หรือ deputy_head วิธีนี้ทำให้
- มีประวัติหัวหน้าย้อนหลังโดยอัตโนมัติ
- รองรับหัวหน้าที่สังกัดหลักอยู่ที่หน่วยอื่น (ใช้ assignment ชนิด secondary)
- partial unique index บังคับให้มีหัวหน้าหรือผู้รักษาการได้ครั้งละหนึ่งคนต่อหน่วย

## 5. การรักษาประวัติ

| เหตุการณ์ | ประวัติบุคลากร | ประวัติโครงสร้าง |
|---|---|---|
| เปลี่ยนชื่อหน่วย | assignment ยังชี้หน่วยเดิม UI แสดงชื่อปัจจุบัน | ชื่อเดิมเก็บใน `audit_logs` |
| ย้ายหน่วย | ไม่เปลี่ยน | parent เดิมเก็บใน `audit_logs` |
| ปิดหน่วย | assignment เดิมยังอยู่ครบ | `status` และ `inactive_since` |
| บุคลากรย้ายหน่วย | ปิด assignment เดิมและเปิดรายการใหม่ ประวัติครบทุกช่วง | — |

**ข้อจำกัด:** ระบบไม่เก็บภาพผังองค์กร ณ วันใดวันหนึ่งในอดีตเป็นตาราง ถ้าต้องการ (Q-07) ให้เพิ่มตาราง `organizational_unit_history` ซึ่งเก็บ unit_id, ชื่อ, parent_unit_id, valid_from และ valid_to โดย trigger เป็นผู้เขียน จะเพิ่มทีหลังโดยไม่กระทบตารางอื่นก็ได้

## 6. Query ที่ใช้บ่อย

```sql
-- ต้นไม้ทั้งโรงพยาบาล: ดึงทุกหน่วยครั้งเดียวแล้วประกอบต้นไม้ในแอป
-- (โรงพยาบาลหนึ่งมีหลักร้อยถึงพันหน่วย จึงดึงทั้งหมดได้)
select u.id, u.parent_unit_id, u.unit_type_id, u.name_th, u.status, u.sort_order
from app.organizational_units u
where u.hospital_id = $1
order by u.sort_order, u.name_th;

-- จำนวนบุคลากรรวมทุกหน่วยย่อย คำนวณให้ทุกหน่วยในครั้งเดียว (cache ได้ ดู 01 §6)
select p.ancestor_unit_id as unit_id, count(s.id) as total_staff
from app.organizational_unit_paths p
join app.staff s on s.current_unit_id = p.descendant_unit_id
where p.hospital_id = $1 and s.status = 'active' and s.deleted_at is null
group by p.ancestor_unit_id;

-- breadcrumb: เส้นทางจากรากถึงหน่วยปัจจุบัน
select u.id, u.name_th, p.depth
from app.organizational_unit_paths p
join app.organizational_units u on u.id = p.ancestor_unit_id
where p.descendant_unit_id = $1
order by p.depth desc;

-- ตรวจขอบเขต: หน่วยของบุคลากรอยู่ใต้หน่วยที่ผู้ใช้ได้รับสิทธิ์หรือไม่ (PK lookup ครั้งเดียว)
select exists (select 1 from app.organizational_unit_paths
               where ancestor_unit_id = $scope_unit_id and descendant_unit_id = $staff_unit_id);
```

## 7. ตัวกรองหน้ารายชื่อโดยไม่ hardcode ระดับ

- HR Admin ติ๊ก `unit_types.is_filter_dimension` ให้ประเภทที่ต้องการเป็นตัวกรอง เช่น กลุ่มภารกิจ, กลุ่มงาน และแผนก แล้วเรียงลำดับด้วย `display_order`
- UI สร้าง dropdown ตามรายการนี้ dropdown ตัวถัดไปแสดงเฉพาะหน่วยที่อยู่ใต้หน่วยที่เลือกไว้ในตัวก่อนหน้า
- API รับแค่ `unitId` ของ dropdown ที่ลึกที่สุดที่ผู้ใช้เลือก แล้วกรองทั้ง subtree ผ่าน closure table
- ถ้าโรงพยาบาลใดไม่มีระดับ "ฝ่าย" ก็ไม่มี dropdown ของระดับนั้น ไม่ต้องแก้โค้ด
- Dashboard ใช้การตั้งค่าเดียวกันในการเลือกมิติ เช่น "นับตามกลุ่มงาน" ระบบนับบุคลากรใต้หน่วยทุกหน่วยที่มีประเภทนั้น

## 8. ตัวอย่างโครงสร้าง

ตัวอย่างนี้สมมติขึ้นเพื่อแสดงว่าระบบรองรับความลึกที่ต่างกัน **ไม่ใช่โครงสร้างของโรงพยาบาลจริง**

```
โรงพยาบาลตัวอย่าง                                  [โรงพยาบาล]       depth 0
├── กลุ่มภารกิจด้านการพยาบาล                        [กลุ่มภารกิจ]     depth 1
│   └── กลุ่มงานการพยาบาลผู้ป่วยใน                  [กลุ่มงาน]        depth 2
│       ├── หอผู้ป่วยอายุรกรรม 1                     [หอผู้ป่วย]       depth 3
│       └── หอผู้ป่วยศัลยกรรม 1                      [หอผู้ป่วย]       depth 3
├── กลุ่มภารกิจด้านอำนวยการ                        [กลุ่มภารกิจ]     depth 1
│   └── กลุ่มงานทรัพยากรบุคคล                      [กลุ่มงาน]        depth 2
│       └── ฝ่ายสรรหา                              [ฝ่าย]            depth 3
│           └── งานทะเบียนประวัติ                    [หน่วยงานย่อย]    depth 4
└── กลุ่มงานเภสัชกรรม                              [กลุ่มงาน]        depth 1  ← ขึ้นตรงกับโรงพยาบาล ข้ามระดับกลุ่มภารกิจ
    └── หน่วยบริการจ่ายยาผู้ป่วยนอก                  [หน่วยบริการ]     depth 2
```

ประเภท "กลุ่มงาน" ในตัวอย่างอยู่ทั้งที่ depth 1 และ depth 2 ส่วน "หอผู้ป่วย" กับ "หน่วยบริการ" ก็อยู่คนละความลึก ทั้งหมดนี้ใช้ได้เพราะระบบไม่ผูกประเภทกับระดับชั้น
