# ระบบข้อมูลบุคลากรโรงพยาบาล

ใช้ภายในโรงพยาบาลเท่านั้น ตอนนี้มีเฉพาะข้อมูลสมมติ **ห้ามใส่ข้อมูลบุคลากรจริง** จนกว่าจะทำรายการ "ก่อนใช้กับข้อมูลจริง" ใน [docs/phase-3](docs/phase-3/README.md) ครบ

```
เบราว์เซอร์ → frontend/ (Next.js) → backend/ (Rust) → PostgreSQL (Supabase)
```

## เริ่มใช้งานบนเครื่องนี้

ต้องมี Node.js 24 ขึ้นไป, Docker Desktop และ rustup ไม่ต้องใช้ Visual Studio

```bash
npm install && npm --prefix frontend install
npm run db:setup    # สร้างฐานข้อมูล ข้อมูลสมมติ และบัญชี admin (ถามรหัสผ่าน) รันซ้ำได้
npm run build
npm start           # เปิด http://127.0.0.1:3000 กด Ctrl+C เพื่อปิด
```

ครั้งถัดไปเปิด Docker Desktop แล้วใช้ `npm run db:start` กับ `npm start` เลิกใช้แล้วใช้ `npm run db:stop` ข้อมูลยังอยู่ครบ

`npm run db:setup` ตั้งรหัสผ่านของ `admin` ใหม่ทุกครั้งที่รัน จึงใช้เมื่อลืมรหัสผ่านได้ด้วย

## ขึ้น Cloudflare

ดู [deploy/cloudflare](deploy/cloudflare/README.md)

## ตรวจโค้ด

```bash
npm run test:api    # ทดสอบ backend กับฐานข้อมูลทดสอบที่แยกต่างหาก
npm run lint:api
npm --prefix frontend run lint && npm --prefix frontend run typecheck
```

กฎของโปรเจกต์อยู่ใน [CLAUDE.md](CLAUDE.md) ข้อกำหนดและการออกแบบอยู่ใน [docs/](docs/)
