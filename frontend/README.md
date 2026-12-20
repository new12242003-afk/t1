# Frontend: ระบบข้อมูลบุคลากรโรงพยาบาล

วิธีติดตั้งและเปิดทั้งระบบอยู่ใน [README หลัก](../README.md)

- หน้าเว็บอ่านข้อมูลผ่าน `src/features/*/queries.ts` ซึ่งเรียก Rust API ด้วย `src/lib/api/client.ts` เบราว์เซอร์ไม่รู้ที่อยู่ของ API และไม่เห็น token
- Session อยู่ใน cookie `__Host-session` แบบ HttpOnly และ Secure เบราว์เซอร์จึงรับเฉพาะ HTTPS หรือเครื่องตัวเอง
- `src/proxy.ts` แค่พาคนที่ยังไม่ login ไปหน้า login ผู้ตัดสินสิทธิ์คือ API

| ตัวแปร | ความหมาย |
|---|---|
| `API_URL` | ที่อยู่ของ Rust API ค่าเริ่มต้น `http://127.0.0.1:8080` |
| `CLIENT_IP_HEADER` | header ที่ proxy ด้านหน้าใส่ IP ของผู้ใช้ไว้ หลัง Cloudflare ใช้ `cf-connecting-ip` ถ้าไม่ตั้งจะไม่เชื่อ header ใดเลย |
