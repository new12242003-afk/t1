# Deploy บน Cloudflare

```
เบราว์เซอร์ → Cloudflare Access → Worker → container เว็บ (Next.js) → container API (Rust) → Supabase
```

- container เว็บออกอินเทอร์เน็ตไม่ได้และไม่มีรหัสฐานข้อมูล ติดต่อได้เฉพาะ API
- container API ไม่มี URL สาธารณะ
- ถ้ายังไม่เปิด Access ระบบตอบ 403 ทุกหน้า

**ใช้ได้เฉพาะข้อมูลสมมติ** จนกว่าจะทำรายการ "ก่อนใช้กับข้อมูลจริง" ใน [docs/phase-3](../../docs/phase-3/README.md) ครบ ฐานข้อมูลปัจจุบันอยู่ที่ลอนดอน (`eu-west-2`) จึงต้องให้ DPO ยืนยันก่อน (Q-09)

## สิ่งที่ต้องมี

| บริการ | แพ็กเกจ |
|---|---|
| Cloudflare | Workers Paid เริ่มที่ 5 ดอลลาร์ต่อเดือน บวกค่า container ตามเวลาที่เปิดใช้ |
| Supabase | Free ใช้ทดลองได้ แต่หยุดเองเมื่อไม่ใช้ 1 สัปดาห์และไม่มี backup ส่วน Pro เริ่มที่ 25 ดอลลาร์ต่อเดือน |

deploy จากเครื่องนี้ต้องเปิด Docker Desktop เพราะ image ถูก build บนเครื่อง

## ครั้งแรก

1. สร้างโปรเจกต์ที่ [supabase.com](https://supabase.com/dashboard) region เปลี่ยนทีหลังไม่ได้ และต้องตรงกับ `NEARBY` ใน `src/index.ts` (ลอนดอนใช้ `weur` สิงคโปร์ใช้ `apac-se`)
2. ที่หน้าโปรเจกต์กด **Connect** แล้วคัดลอก connection string ของ **Session pooler** (port 5432)
3. สร้างฐานข้อมูล คำสั่งจะถามรหัสผ่านของ `admin` ซึ่งต้องยาว 12 ตัวอักษรขึ้นไป

   ```bash
   npx supabase login
   npm run db:setup -- --demo --cloud "<connection string>"
   ```

4. deploy

   ```bash
   cd deploy/cloudflare
   npm install
   npx cf auth login
   npm run deploy
   ```

5. เปิดเว็บดูก่อนหนึ่งครั้ง ต้องได้ข้อความว่าต้องเข้าผ่าน Cloudflare Access ถ้าเห็นหน้า login แทน ให้ปิดเว็บด้วย `npx cf workers delete personnel` แล้วตรวจหาสาเหตุ
6. เปิด Access: Cloudflare dashboard > **Workers & Pages** > **personnel** > แท็บ **Access** > **Protect this Worker behind Access** > **All traffic** แล้วเลือกว่าใครเข้าได้
7. รอสักครู่แล้วเปิด `https://personnel.<ชื่อบัญชี>.workers.dev`

## ครั้งถัดไป

- แก้โค้ดแล้วรัน `npm run deploy` container เดิมถูกแทนที่เมื่อมีคำขอแรกหลัง deploy
- ถ้าเพิ่ม migration ให้รัน `npx supabase db push --remote=<project ref>` ก่อน deploy
- `db:setup --cloud` ตั้งรหัสผ่านของ `admin` และของ API ใหม่ทุกครั้ง จึงต้อง deploy ตาม ถ้าแค่ลืมรหัส `admin` ให้เพิ่ม `--only-admin` ซึ่งไม่ต้อง deploy

container หยุดเองเมื่อไม่มีคนใช้ 15 นาที คนแรกหลังจากนั้นต้องรอให้ระบบเริ่มใหม่

## Deploy จาก GitHub (Workers Builds)

ตั้งค่าที่ Cloudflare dashboard > โปรเจกต์ที่เชื่อม GitHub > **Settings** > **Build**

| ช่อง | ค่า |
|---|---|
| Root directory | เว้นว่าง หรือ `/` |
| Build command | `npm run build` (บน Cloudflare คำสั่งนี้ไม่ build อะไร เพราะขั้น deploy build image ให้) |
| Deploy command | `npm run deploy` |
| Build variables and secrets | `DATABASE_URL` แบบ Secret ใช้ค่าจาก `deploy/cloudflare/.env.cloud` |
| API token | token ที่มีสิทธิ์ **Containers: Edit** ด้วย เพราะ token ที่ Cloudflare สร้างให้ไม่มีสิทธิ์นี้ในรายการ |

- ชื่อเว็บจะเป็นชื่อโปรเจกต์นั้น ไม่ใช่ `personnel` และต้องเปิด Access ที่โปรเจกต์นั้น
- ทุกครั้งที่ push เข้า `main` ระบบจะ deploy ทันที
- ถ้ารัน `db:setup --cloud` แบบไม่มี `--only-admin` ต้องแก้ `DATABASE_URL` ในหน้านี้ตาม

## ลองบนเครื่องนี้

`npm run dev` ใช้ได้เฉพาะบน Linux, macOS หรือ WSL เพราะเครื่องมือของ Cloudflare ไม่รองรับ container บน Windows โดยตรง ใส่ `DATABASE_URL` ที่ชี้ไป `host.docker.internal:54322` ใน `.dev.vars` ก่อนรัน
