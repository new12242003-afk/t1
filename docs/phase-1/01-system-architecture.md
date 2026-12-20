# 01 — System Architecture

> Phase 1 · ร่างเพื่อให้ผู้ใช้ตรวจ · 2026-12-20 · ส่งมอบข้อ 1
> ส่วนที่ขึ้นกับคำถามหรือสิ่งที่ยังต้องตรวจ ได้ติดป้าย Q-xx หรือ V-xx ไว้ ดูรายละเอียดได้ที่ [00](00-analysis-and-assumptions.md)

## 1. ภาพรวม

```mermaid
flowchart LR
    subgraph Client["ผู้ใช้ในโรงพยาบาล (เครือข่ายที่ไม่ไว้วางใจ)"]
        B["Browser"]
    end
    subgraph CF["Cloudflare"]
        E["DNS · TLS · WAF · DDoS<br/>Rate limiting · CDN เฉพาะ static assets<br/>Access แบบ Zero Trust (Q-19)"]
    end
    subgraph Origin["Origin: ไม่มี public IP เชื่อมผ่าน Cloudflare Tunnel (Q-09)"]
        W["Next.js server<br/>UI + BFF<br/>ไม่ถือ key ของ DB หรือ Storage"]
        A["Rust API<br/>Axum + Tokio + SQLx<br/>AuthN · AuthZ · Business logic · Jobs"]
        R[("Redis<br/>เปิดใช้เมื่อจำเป็น")]
    end
    P[("Supabase PostgreSQL<br/>schema app / app_private / audit<br/>RLS เปิดทุกตาราง")]
    O[("Object storage แบบ private<br/>รูปและเอกสาร (Q-10)")]
    B -->|HTTPS| E
    E -->|Tunnel| W
    W -->|"HTTP บนเครือข่ายภายใน<br/>Bearer session token"| A
    A -->|"TLS · role app_api"| P
    A -.-> R
    A -->|"key ฝั่ง server"| O
```

หลักการ:

1. **Browser คุยกับ Next.js เท่านั้น** Next.js ทำหน้าที่เป็น Backend-for-Frontend (BFF) ส่วน Rust API อยู่บนเครือข่ายภายใน ไม่มี hostname สาธารณะ ข้อนี้ทำให้ข้อกำหนด "ไม่มี Public API" และ "Frontend เรียกผ่าน Backend เท่านั้น" เป็นจริง
2. **Rust API เป็นผู้ตัดสินทุกเรื่องด้านความปลอดภัย** ตรวจ session และสิทธิ์ทุก request แม้ request นั้นจะมาจาก Next.js ก็ตาม
3. **ฐานข้อมูลป้องกันซ้ำอีกชั้น** ด้วย RLS และ DB role ที่มีสิทธิ์น้อยที่สุด ถ้าโค้ดลืมตั้ง context ระบบจะปฏิเสธการเข้าถึง (fail-closed)
4. **Next.js ไม่มี secret ใดๆ** ของฐานข้อมูลหรือ storage ค่าที่ Next.js รู้มีแค่ URL ภายในของ Rust API

## 2. หน้าที่ของแต่ละส่วน

| ส่วน | หน้าที่ | สิ่งที่ไม่ทำ |
|---|---|---|
| Cloudflare | DNS, TLS ที่ edge, WAF, DDoS, Rate limiting ที่ edge, cache static assets (`/_next/static/*`), Tunnel ไปยัง origin และ Access ถ้าเลือกใช้ | ไม่ cache HTML หรือข้อมูลที่ผ่านการยืนยันตัวตน และไม่รันโค้ด business |
| Next.js (TypeScript + Tailwind) | Render UI ด้วย Server Components, รับ form ผ่าน Server Actions, เก็บ session token ใน cookie แบบ HttpOnly, proxy ไฟล์ และแสดงผลตามสิทธิ์ที่ API ส่งกลับมา | ไม่ตัดสินสิทธิ์ ไม่เชื่อมต่อ DB และไม่มี secret |
| Rust API (Axum + Tokio + SQLx) | Login และ session, RBAC + scope, validation, business rules, transaction, audit ฝั่งแอป, ไฟล์, Import/Export และ background jobs | ไม่เก็บ state ไว้ใน memory ที่ระบบต้องพึ่ง จึงขยายเป็นหลาย instance ได้ |
| PostgreSQL (Supabase) | เก็บข้อมูล, constraint, RLS, trigger สำหรับ audit, closure table และ `search_text` | ไม่ expose ผ่าน Data API |
| Redis (เมื่อจำเป็น) | Cache ข้อมูลที่ไม่ใช่ข้อมูลส่วนบุคคล และ counter สำหรับ rate limit เมื่อมีหลาย instance | ไม่ใช่แหล่งข้อมูลจริง ถ้า Redis ล่ม ระบบยังทำงานได้ |
| Object storage | เก็บรูปและเอกสาร ทุกไฟล์อยู่ใน bucket แบบ private | ไม่เปิดให้ browser เข้าถึงตรง |

## 3. ขั้นตอนของหนึ่ง request

```mermaid
sequenceDiagram
    autonumber
    participant B as Browser
    participant W as Next.js server
    participant A as Rust API
    participant D as PostgreSQL
    B->>W: GET /staff?q=สมชาย (cookie __Host-session)
    W->>A: GET /api/v1/hospitals/{id}/staff?q=สมชาย (Bearer session token, X-Request-Id)
    A->>D: ตรวจ session (hash ของ token) และโหลด role กับ scope
    A->>A: ตรวจ permission staff.directory.read และขอบเขตหน่วยงาน
    A->>D: BEGIN, SET LOCAL ROLE app_user, ตั้งค่า app.user_id และ app.request_id
    A->>D: SELECT แบบ keyset (RLS กรองซ้ำ)
    A->>D: COMMIT
    A-->>W: JSON เฉพาะฟิลด์ที่มีสิทธิ์
    W-->>B: HTML แบบ stream จาก Server Components
```

- Rust สร้าง `X-Request-Id` (UUIDv7) ถ้า request ไม่มีมา แล้วส่งต่อไปถึง log และ `audit_logs` ทุกจุด
- **ผลของสิทธิ์:** ถ้าข้อมูลอยู่นอกขอบเขตของผู้ใช้ API ตอบ **404** เพื่อไม่ให้รู้ว่าข้อมูลนั้นมีอยู่จริง ถ้าอยู่ในขอบเขตแต่ไม่มีสิทธิ์ทำ action นั้น API ตอบ **403**

## 4. Authentication (สรุป)

ส่วนนี้ออกแบบตามคำตอบที่แนะนำของ Q-01 คือให้ Rust จัดการ Login เอง รายละเอียดอยู่ใน [07](07-security-design.md)

1. ผู้ใช้ส่ง username และ password ผ่าน Server Action ของ Next.js → Next.js เรียก `POST /api/v1/auth/login`
2. Rust ตรวจ hash แบบ Argon2id และนับจำนวนครั้งที่ login ผิด ถ้าบทบาทนั้นบังคับ MFA จะขอรหัส TOTP เพิ่ม
3. Rust สร้าง token สุ่มขนาด 256 bit เก็บเฉพาะ hash SHA-256 ใน `user_sessions` แล้วส่ง token กลับไปให้ Next.js
4. Next.js เก็บ token ใน cookie `__Host-session` (HttpOnly, Secure, SameSite=Lax) และแนบไปกับทุก request ถึง Rust
5. ปิดบัญชี เปลี่ยนบทบาท หรือ logout แล้วมีผลทันที เพราะ Rust ตรวจ session กับฐานข้อมูลทุก request ส่วน cache ของสิทธิ์จะถูกล้างทันทีที่มีการเปลี่ยนแปลง

## 5. การเข้าถึงข้อมูล (Rust ↔ PostgreSQL)

- ใช้ connection pool ของ SQLx (`PgPool`) เพียงชุดเดียว ขนาดเริ่มต้น 10 connection ต่อ instance (ตามสูตรใน skill `conn-pooling`) โหมดการเชื่อมต่อกับ Supabase ต้องตรวจก่อน (V-04) เพราะ SQLx ใช้ prepared statements
- **ทุก request ที่แตะข้อมูลทำงานใน transaction ที่สั้นที่สุด** และเริ่มด้วย `SET LOCAL ROLE app_user` กับ `set_config('app.user_id', …, true)` ค่าทั้งสองหายไปเมื่อ COMMIT จึงไม่ค้างอยู่ใน connection ที่คืน pool
- Login role `app_api` ไม่มีสิทธิ์ตารางใดๆ เลย ถ้าโค้ดลืม `SET ROLE` query จะล้มเหลวทันที (fail-closed)
- ใช้ `statement_timeout` กับ `idle_in_transaction_session_timeout` ที่ระดับ role (skill `lock-short-transactions` และ `conn-idle-timeout`)
- Query ทุกตัวใช้ bind parameter ส่วนเงื่อนไขกรองและการเรียงลำดับที่เปลี่ยนตาม request สร้างด้วย `QueryBuilder` จาก whitelist ที่เขียนไว้ในโค้ด

## 6. Caching (Redis เมื่อจำเป็น)

Phase 4 เริ่มโดย**ไม่ใช้ Redis** แล้ววัดผลใน Phase 8 จะเปิดใช้ Redis ก็ต่อเมื่อวัดได้ว่าคุ้ม หรือเมื่อรันหลาย instance ซึ่งต้องใช้ rate limit ร่วมกัน ทุกจุดที่ใช้ cache อยู่หลัง trait เดียว จึงสลับระหว่างไม่มี cache, cache ใน process และ Redis ได้

| ข้อมูล | Key (ตัวอย่าง) | TTL | Invalidate เมื่อ |
|---|---|---|---|
| ข้อมูลหลัก (ตำแหน่ง ประเภท วิชาชีพ ทักษะ ประเภทหน่วยงาน) | `md:{hospital}:{kind}:v{ver}` | 1 ชม. | แก้ข้อมูลหลัก → `INCR ver:md:{hospital}` |
| ผังหน่วยงานพร้อมจำนวนคน | `org:{hospital}:v{org_ver}.{staff_ver}` | 10 นาที | แก้หน่วยงาน, ย้ายคน, เพิ่มหรือปิดบุคลากร |
| ตัวเลขบน Dashboard | `dash:{hospital}:{dimension}:v{org_ver}.{staff_ver}` | 5 นาที | เหมือนข้อบน |
| ชุดสิทธิ์และขอบเขตของผู้ใช้ | `authz:{user}:v{authz_ver}` | 5 นาที | เปลี่ยน role, scope หรือสถานะผู้ใช้ → ลบทันที |
| Counter สำหรับ rate limit | `rl:{scope}:{key}:{window}` | ตามช่วงเวลา | — |

**ไม่ cache เด็ดขาด:** โปรไฟล์รายบุคคล, ผลค้นหารายชื่อ (เพราะผลลัพธ์ขึ้นกับสิทธิ์ของแต่ละคน), ข้อมูล D3 และ D4, เอกสาร และไฟล์ Export ทั้งหมดนี้เป็นไปตามข้อกำหนด v1 §11 ที่ห้าม cache ข้อมูลส่วนบุคคลหรือข้ามการตรวจสิทธิ์

**Invalidation แบบ version key:** เมื่อเขียนข้อมูลสำเร็จ ระบบจะ `INCR` version ของ namespace นั้น key เก่าจะไม่มีใครอ่านอีกและหมดอายุไปเอง วิธีนี้ไม่ต้องใช้ `KEYS` หรือ `SCAN` เพื่อลบ ส่วน key ที่ประกอบจากข้อความค้นหาจะใช้ hash SHA-256 ของข้อความแทนตัวข้อความ

ถ้า Redis ล่ม ระบบอ่านจากฐานข้อมูลโดยตรง ส่วน rate limit จะกลับไปใช้ limiter ใน process

## 7. การค้นหา (สรุป)

รายละเอียดอยู่ใน [02 §6](02-database-design.md)

- คอลัมน์ `staff.search_text` รวมรหัส ชื่อภาษาไทยและอังกฤษ ตำแหน่งปัจจุบัน หน่วยงานปัจจุบัน และวิชาชีพ แล้ว normalize (NFKC, ตัวพิมพ์เล็ก, เลขไทยเป็นเลขอารบิก) ด้วย trigger
- ใช้ GIN `gin_trgm_ops` index กับเงื่อนไข `LIKE '%คำ%'` ทีละคำ ร่วมกับตัวกรองแบบ ID และ keyset pagination
- รหัสบุคลากรใช้ B-tree แบบ `COLLATE "C"` เพื่อค้นแบบตรงตัวหรือขึ้นต้นด้วย
- ต้องทดสอบ Thai trigram (V-03) และ ICU collation (V-02) ก่อนตัดสินใจขั้นสุดท้าย

## 8. ไฟล์ (รูปและเอกสาร)

- **อัปโหลด:** Browser → Next.js (Server Action หรือ route handler แบบ stream) → Rust
  - Rust ตรวจชนิดไฟล์จาก magic bytes และขนาด
  - รูปจะถูก re-encode เป็น WebP 3 ขนาด และลบ EXIF ทิ้ง (ตัดข้อมูล GPS)
  - Rust ตั้งชื่อไฟล์เป็น UUID แบบสุ่มแล้วเก็บใน private bucket จากนั้นบันทึก metadata ลง DB
- **ดาวน์โหลด:** Browser → `/api/files/...` ของ Next.js → Rust ตรวจสิทธิ์ → stream ไฟล์กลับ
  - รูปส่ง header `Cache-Control: private, max-age=300` เอกสารส่ง `no-store` และ `Content-Disposition: attachment`
  - การดาวน์โหลดเอกสารทุกครั้งถูกบันทึกใน Audit
- Cloudflare ไม่ cache ไฟล์ใดๆ ข้างต้น เพราะทุกไฟล์ต้องผ่านการยืนยันตัวตน

## 9. Background jobs

ไม่เพิ่มบริการใหม่ ใช้ตารางใน PostgreSQL กับ worker ที่รันใน process ของ Rust

| Job | กลไก |
|---|---|
| ตรวจสอบและบันทึกข้อมูล Import | worker รับงานจาก `import_jobs` ด้วย `UPDATE … WHERE id = (SELECT … FOR UPDATE SKIP LOCKED)` (skill `lock-skip-locked`) |
| ล้างข้อมูลตามรอบ retention | ลบ `import_job_rows` และไฟล์ Import ที่เลยกำหนด, ลบ session ที่หมดอายุ และเอกสารที่ soft-delete แล้วเกินกำหนด |
| ดูแล partition ของ Audit | สร้าง partition รายเดือนล่วงหน้า 3 เดือน |

ถ้ามีหลาย instance งานตามรอบจะใช้ `pg_try_advisory_lock` เพื่อให้มี instance เดียวเท่านั้นที่ทำงาน (skill `lock-advisory`)

## 10. Observability

- ใช้ `tracing` เขียน log แบบ JSON ทุกบรรทัดมี `request_id`, `user_id` และ `route`
- **ห้ามบันทึกลง log:** token, password, ชื่อบุคคล และข้อมูล D3–D4 ให้ log เฉพาะ ID
- `GET /health/live` และ `GET /health/ready` (ตรวจ DB และ Redis) เข้าได้เฉพาะเครือข่ายภายใน
- Metrics พื้นฐานของ request, latency, error และ pool usage ให้เลือกเครื่องมือใน Phase 10

## 11. สภาพแวดล้อม

| Env | ฐานข้อมูล | หมายเหตุ |
|---|---|---|
| Local | Supabase local ผ่าน Supabase CLI กับ Docker และ Redis ใน Docker | เครื่องนี้ยังไม่ได้ติดตั้ง Rust toolchain, Docker และ Supabase CLI ต้องติดตั้งก่อน Phase 2–3 |
| Staging | โปรเจกต์ Supabase แยกต่างหาก | ใช้ข้อมูลสมมติเท่านั้น |
| Production | ตามคำตอบ Q-09 | Secret แยกต่อ env |

## 12. ทางเลือกการ deploy (ตัดสินใน Phase 10 ตาม Q-09)

> 2026-12-20: ผู้ใช้เลือก deploy บน Cloudflare จึงใช้ทางเลือก C กับทั้ง Next.js และ Rust ฐานข้อมูลอยู่บน Supabase Cloud ใช้ได้เฉพาะข้อมูลสมมติจนกว่า DPO จะยืนยันที่ตั้งข้อมูล วิธีทำอยู่ใน [deploy/cloudflare](../../deploy/cloudflare/README.md)

| ทางเลือก | ข้อดี | ข้อพิจารณา |
|---|---|---|
| **A. Server หรือ VM ในโรงพยาบาลด้วย Docker Compose + Cloudflare Tunnel (แนะนำ)** | ข้อมูลบน server อยู่ในโรงพยาบาล origin ไม่มี port เปิดรับจากภายนอก และคุมต้นทุนได้ | โรงพยาบาลต้องดูแล server, backup และ patch เอง |
| B. VM บน cloud ในประเทศไทย + Tunnel | ไม่ต้องดูแล hardware | ต้องเลือกผู้ให้บริการที่สอดคล้องกับ PDPA |
| C. Cloudflare Containers สำหรับ Rust | ใช้ Cloudflare ครบชุด | เกินขอบเขตที่ v2 กำหนดให้ Cloudflare และต้องตรวจข้อจำกัดของ container lifecycle ก่อน (skill containers) |

ถ้าเลือก Supabase Cloud ไม่ว่าจะทางเลือกใด ข้อมูลบุคลากรจะอยู่ใน region ของ Supabase ต้องให้ DPO ตรวจเรื่องการส่งข้อมูลข้ามประเทศ (Q-09)

## 13. ความเสี่ยงทางเทคนิค

| ความเสี่ยง | ผลกระทบ | การลดความเสี่ยง | ตรวจใน |
|---|---|---|---|
| pg_trgm อาจตัดสระหรือวรรณยุกต์ไทยทิ้ง (V-03) | ค้นหาช้าลงหรือ index คัดกรองได้น้อย แต่ผลลัพธ์ยังถูกต้องเพราะ LIKE ตรวจซ้ำ | ทดสอบด้วย `show_trgm` และ EXPLAIN ANALYZE กับข้อมูลสมมติ 20k และ 100k แถว พร้อมมีแผนสำรอง ([02 §6.5](02-database-design.md)) | Phase 2–3 |
| การเรียงชื่อไทยผิดลำดับ โดยเฉพาะชื่อที่ขึ้นต้นด้วยสระ เ แ โ ใ ไ | ผู้ใช้หาชื่อในรายการไม่เจอ | ใช้ ICU collation ภาษาไทย (V-02) | Phase 2 |
| SQLx prepared statements ใช้กับ pooler ไม่ได้ (V-04) | connection error | ใช้ direct connection หรือ session mode | Phase 2–4 |
| ไฟล์ CSV ภาษาไทยที่ Excel บันทึกเป็น Windows-874 | ภาษาไทยในไฟล์เพี้ยน | ตรวจ encoding แล้วแปลงก่อนอ่าน | Phase 7 |
| ปีพ.ศ. ปนกับค.ศ. ในไฟล์ Import | วันที่คลาดไป 543 ปี | กฎแปลงปีที่ชัดเจน และแสดง Preview ให้ผู้ดูแลยืนยัน | Phase 7 |
| การส่งข้อมูลข้ามประเทศตาม PDPA | ความเสี่ยงทางกฎหมาย | DPO ตรวจก่อนเลือกที่ตั้งระบบ (Q-09) | ก่อน Phase 10 |
