# Architecture

NZN Photo Studio เป็น Modular Monolith มีตัวโปรแกรม Tauri หนึ่งตัวที่รวม UI และบริการ Rust ใช้ WebView ของระบบในการแสดง UI และ Tauri IPC เชื่อมคำสั่งจาก TypeScript

| ส่วน | ความรับผิดชอบ |
| --- | --- |
| `src/layout.ts`, `src/studio.css`, `src/tokens.css` | หน้าต่างสามพาเนล ธีม และ Dialog |
| `src/main.ts`, `src/model.ts` | Gallery, การเลือก, การแก้ข้อความ, Preview scheduling และสถานะ Export |
| `src-tauri/src/lib.rs` | Tauri commands, registry, channel Progress, worker และการประสานงาน |
| `photos.rs` | ตรวจชนิดและขนาด Decode, EXIF orientation, thumbnail และ metadata |
| `frame.rs`, `model.rs` | ตรวจค่ากรอบ จัดวาง วาดข้อความ และ composite |
| `layouts.rs` | วางแถบ EXIF แถบข้าง ตัวอักษรบนภาพ และช่องคอลลาจ โดยใช้ตัววาดข้อความร่วมกับกรอบเดิม |
| `export.rs` | เขียน JPEG/PNG แบบทีละภาพ ตั้งชื่อ ควบคุม Cancel และ publish |
| `presets.rs` | อ่านและเขียน JSON schema version 1 |

## งานรูปภาพ

Import เก็บไฟล์ต้นฉบับด้วย canonical path ใน registry ระดับเซสชัน อ่าน EXIF และสร้างภาพย่อด้านยาวไม่เกิน 128 px การ Decode ตรวจลายเซ็น JPEG/PNG, จำกัดด้านยาวของ input ที่ 20,000 px และจำกัด input กับ canvas ที่ 80 ล้านพิกเซล หากภาพใกล้ขีดจำกัดแล้วกรอบทำให้ผลลัพธ์เกินเพดาน ให้เลือกลด longest edge ตอน Export

Preview ใช้ RGBA cache ของภาพล่าสุดไม่เกิน 1,120 px ต่อด้าน ภาพ preview ที่ประกอบกรอบแล้วมีด้านยาวไม่เกิน 1,280 px และส่งเป็น binary JPEG ผ่าน IPC การเปลี่ยนค่ารัว ๆ จะรวมเป็นคำสั่งล่าสุดและทิ้งผลที่ล้าสมัย Export อ่านต้นฉบับใหม่ทุกภาพและใช้ renderer เดียวกัน

Rust ทำงานหนักบน blocking pool และแชร์ mutex สำหรับงานพิกเซล ทำให้ Import, Preview และ Export มีงาน decode/render ครั้งละหนึ่งภาพ Gallery เก็บภาพย่อกับ metadata ส่วน Export อนุญาตหนึ่ง batch ต่อเซสชันและส่งความคืบหน้าผ่าน Tauri Channel ที่ส่งข้อมูลกลับ WebView โดยไม่บล็อก UI

Export รับ snapshot ของ Frame, ข้อความเฉพาะภาพ และตัวเลือกไฟล์ เมื่อเขียนเสร็จจึง publish ไฟล์ชั่วคราวในโฟลเดอร์เดียวกันด้วย `persist_noclobber` ข้อผิดพลาดเฉพาะไฟล์ถูกแสดงในผลลัพธ์และ batch ทำงานต่อ Cancel ใช้ atomic flag และตรวจระหว่าง Decode, Render, Encode และ publish จึงอาจรอให้ขั้นตอนปัจจุบันเสร็จ และเก็บไฟล์ที่ publish ไปแล้ว

คอลลาจจัดกลุ่มจากลำดับ Gallery และสร้าง canvas ที่ความละเอียดเป้าหมายก่อนถอดรหัสต้นฉบับทีละรูป ตัวเรนเดอร์ครอปตามอัตราส่วนช่องและลดขนาดก่อนวางภาพลงใน canvas ส่วน Progress ใช้จำนวนไฟล์คอลลาจเป็นหน่วย

Preset มี schema version แยกจากเวอร์ชันแอป เก็บค่ากรอบและข้อความร่วม เขียนผ่านไฟล์ชั่วคราวในโฟลเดอร์เดียวกันและ serialize การเขียนในเซสชันเดียว ไฟล์ JSON ที่อ่านไม่ได้จะแสดงข้อผิดพลาดโดยเก็บไฟล์เดิมไว้

## Dependencies

ใช้ `image` ด้วย JPEG และ PNG features, `kamadak-exif` สำหรับอ่านข้อมูลกล้อง, `rustybuzz` กับ `ab_glyph` สำหรับจัดรูปอักษรและ rasterize, `tempfile` สำหรับ publish, และ `serde` กับ `serde_json` สำหรับ IPC และ Preset ภาพย่อ JPEG ขนาดเล็กเดินทางพร้อมผล Import ผ่าน `base64` ส่วน Tauri Dialog Plugin ใช้ระบบเลือกไฟล์ของ OS
