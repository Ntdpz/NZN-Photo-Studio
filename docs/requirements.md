# Requirements

| ด้าน | ขอบเขต V1 |
| --- | --- |
| Import | JPEG และ PNG ผ่านตัวเลือกไฟล์หรือ Drag & Drop หลายไฟล์ รูปเสียหรือประเภทอื่นจะถูกข้ามพร้อมข้อความ |
| Gallery | Preview หนึ่งรูปและเลือกหลายรูปสำหรับ Export โดยแยกสองสถานะออกจากกัน |
| EXIF | Camera Model, Lens Model, Focal Length, Aperture, Shutter Speed, ISO และ orientation ค่าที่ขาดเริ่มเป็นช่องว่าง |
| Frame | Minimal White, Minimal Black, Polaroid, Custom Frame ปรับความกว้าง สีพื้น สีข้อความ ฟอนต์ ขนาด ตำแหน่ง และ alignment |
| Photo text | สลับ EXIF ทีละช่อง แก้ EXIF เฉพาะรูปและตั้ง Caption ร่วม |
| Preset | บันทึก เรียกใช้ อัปเดต และลบค่ากรอบใน Local JSON |
| Export | JPEG พร้อม quality 1–100, PNG แบบ lossless สำหรับ canvas RGB 8 บิต, Full resolution หรือ longest edge |
| Progress | แสดงไฟล์ที่กำลังประมวลผล จำนวนรูปที่จบ ข้อผิดพลาด และ Cancel แบบตรวจตามจุดใน pipeline |
| การใช้งาน | Tauri 2 desktop, Light/Dark, ทุกขั้นตอนทำงานในเครื่อง และเปิดต้นฉบับแบบอ่านอย่างเดียว |

ผลลัพธ์เป็นภาพ RGB 8 บิตพร้อมกรอบทึบ ความโปร่งใสของ PNG จะถูกประกอบกับสีพื้นหลังกรอบ การ Export ใช้พิกเซลต้นฉบับและใช้ Lanczos3 เมื่อลดขนาด JPEG ถูกบีบอัดใหม่ ผลลัพธ์ไม่มี EXIF/GPS เดิมหรือโปรไฟล์ ICC ของต้นฉบับ ภาพ wide gamut จึงอาจให้สีต่างจากโปรแกรมที่จัดการสีเต็มรูปแบบ

เพื่อจำกัดหน่วยความจำ Input รองรับไม่เกิน 80 ล้านพิกเซลและ 20,000 px ต่อด้าน ส่วน canvas รองรับไม่เกิน 80 ล้านพิกเซล ตัวเลือก Custom longest edge รับ 64–20,000 px รูปย่อและ Preview ลดขนาดหลัง Decode และคิวประมวลผลเปิดพิกเซลเต็มทีละภาพ
