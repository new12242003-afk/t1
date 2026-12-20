# Deploy บน Cloudflare

```
เบราว์เซอร์ → Cloudflare Access → Worker → container เว็บ (Next.js) → container API (Rust) → Supabase (สิงคโปร์)
```

- container เว็บออกอินเทอร์เน็ตไม่ได้และไม่มีรหัสฐานข้อมูล ติดต่อได้เฉพาะ API
- container API ไม่มี URL สาธารณะ
- ถ้ายังไม่เปิด Access ระบบตอบ 403 ทุกหน้า

**ใช้ได้เฉพาะข้อมูลสมมติ** จนกว่าจะทำรายการ "ก่อนใช้กับข้อมูลจริง" ใน [docs/phase-3](../../docs/phase-3/README.md) ครบ ข้อมูลจะอยู่ที่สิงคโปร์ จึงต้องให้ DPO ยืนยันก่อน (Q-09)

## สิ่งที่ต้องมี

| บริการ | แพ็กเกจ |
|---|---|
| Cloudflare | Workers Paid เริ่มที่ 5 ดอลลาร์ต่อเดือน บวกค่า container ตามเวลาที่เปิดใช้ |
| Supabase | Free ใช้ทดลองได้ แต่หยุดเองเมื่อไม่ใช้ 1 สัปดาห์และไม่มี backup ส่วน Pro เริ่มที่ 25 ดอลลาร์ต่อเดือน |

ต้องเปิด Docker Desktop ตอน deploy เพราะ image ถูก build บนเครื่องนี้

## ครั้งแรก

1. สร้างโปรเจกต์ที่ [supabase.com](https://supabase.com/dashboard) เลือก region **Southeast Asia (Singapore)** เปลี่ยนทีหลังไม่ได้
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

- แก้โค้ดแล้วรัน `npm run deploy` ในโฟลเดอร์นี้ container เดิมถูกแทนที่เมื่อมีคำขอแรกหลัง deploy
- ถ้าเพิ่ม migration ให้รัน `npx supabase db push --remote=<project ref>` ก่อน deploy
- `db:setup --cloud` ตั้งรหัสผ่านของ `admin` และของ API ใหม่ทุกครั้ง จึงต้อง deploy ตาม

container หยุดเองเมื่อไม่มีคนใช้ 15 นาที คนแรกหลังจากนั้นต้องรอให้ระบบเริ่มใหม่

## ลองบนเครื่องนี้

`npm run dev` ใช้ได้เฉพาะบน Linux, macOS หรือ WSL เพราะเครื่องมือของ Cloudflare ไม่รองรับ container บน Windows โดยตรง ใส่ `DATABASE_URL` ที่ชี้ไป `host.docker.internal:54322` ใน `.dev.vars` ก่อนรัน
