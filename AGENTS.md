# Working on NZN Photo Studio

- เก็บโครงสร้าง Modular Monolith โดยให้ TypeScript จัดการ UI และ IPC ส่วน Rust จัดการไฟล์ รูปภาพ EXIF กรอบ งาน Export และ Preset
- ทำงานรูปภาพผ่าน blocking worker และรักษาขีดจำกัดครั้งละหนึ่งภาพ หลีกเลี่ยงการเก็บพิกเซลความละเอียดเต็มในแคชหรือส่งเข้า WebView
- เปิดต้นฉบับแบบอ่านอย่างเดียว ใช้ไฟล์ชั่วคราวในโฟลเดอร์ปลายทางและ publish แบบไม่เขียนทับ เก็บการตรวจ Cancel ที่ขอบเขตสำคัญของแต่ละภาพ
- ใช้ renderer เดียวกันสำหรับ Preview และ Export รักษาการแสดง EXIF orientation และค่าเดิมเมื่อเพิ่ม field ใน Preset schema
- ใช้ Design Tokens จาก `src/tokens.css` รองรับ Light และ Dark รักษาการใช้งานด้วยคีย์บอร์ดและ focus ที่มองเห็นได้
- ใช้ Tauri, Rust, TypeScript, Vite, CSS และ local JSON เพิ่ม dependency เมื่อมีเหตุผลที่ผูกกับพฤติกรรมที่ต้องรองรับ
- ก่อนส่งงานให้รัน `npm run build`, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` และ `cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings` อัปเดต `docs/testing.md` ด้วยระบบและผลเฉพาะที่รันจริง
