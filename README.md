# NZN Photo Studio V1

โปรแกรมเดสก์ท็อปสำหรับใส่กรอบรูปถ่ายและแสดงข้อมูล EXIF บนรูป ใช้งานบนเครื่องและส่งออกหลายรูปในครั้งเดียว เหมาะกับการจัดชุดภาพที่ต้องการรูปแบบกรอบและตัวอักษรเดียวกัน

## ใช้งาน

1. กด **Import photos** หรือวางไฟล์ JPEG และ PNG ลงบนหน้าต่าง เลือกแถวใน Gallery เพื่อดูภาพและติ๊กช่องของรูปที่จะส่งออก
2. เลือก **Minimal White**, **Minimal Black**, **Polaroid** หรือ **Custom Frame** จากนั้นปรับความกว้าง สี ฟอนต์ และตำแหน่งข้อความ ค่ากรอบชุดปัจจุบันใช้ร่วมกับภาพที่เลือกสำหรับ Export
3. ใน **Photo text** ให้เปิดหรือปิด EXIF ทีละรายการและแก้ไขค่าเฉพาะรูปได้ **Caption** เป็นข้อความร่วมสำหรับทั้งชุด ส่วน **Reset text** คืนค่า EXIF ของภาพที่กำลังดู
4. ใน **Presets** ให้ตั้งชื่อและกด **Save preset** เลือกชื่อแล้วกด **Apply** เพื่อใช้ซ้ำ การบันทึกชื่อเดิมจะอัปเดตค่ากรอบของชื่อนั้น
5. กด **Export** เลือก JPEG หรือ PNG เลือกความละเอียด แล้วเลือกโฟลเดอร์ปลายทาง ค่า JPEG quality อยู่ในช่วง 1–100 กด **Cancel export** เมื่อต้องการหยุด ไฟล์ที่ส่งออกเสร็จแล้วจะอยู่ในโฟลเดอร์เดิม

## เทมเพลตจากภาพอ้างอิง

- เลือก **EXIF → Signature Strip** เพื่อทำภาพเต็มขอบพร้อมแถบข้อมูลข้างล่าง ชื่อผู้ผลิตอยู่ซ้าย รุ่นกล้องกับค่าถ่ายอยู่กลาง ทางยาวโฟกัสใช้ตัวใหญ่ เครดิตและวันเวลาอยู่ขวา ค่าเริ่มต้นของชื่อผู้ผลิตและวันเวลามาจาก EXIF ของแต่ละภาพและแก้ได้ใน Photo text
- หมวด **EXIF** ยังมี Split Strip, Studio Print, Date Card, Exposure Cards, Camera Header, Field Notes, Ambient Print, EXIF Overlay และ Photo Credit
- หมวด **Frames** เพิ่ม Gallery Mat, Soft Print, Warm Paper และ Film Negative ส่วน **Covers** มี Watermark, Editorial, Vertical Title และ Corner Title ให้กรอก **Title**, **Photographer**, **Location** และ **Caption** ตามต้องการ
- หมวด **Collage** มี Triptych, Color & Mono และ Diptych ติ๊กภาพใน Gallery เพื่อรวมตามลำดับแถว Triptych ใช้ได้สูงสุด 3 รูปต่อไฟล์ ส่วนคู่ใช้ 2 รูปต่อไฟล์ หากชุดคู่เหลือรูปเดียว จะใช้รูปนั้นทั้งสองช่อง ข้อมูล EXIF ของชุดมาจากรูปแรก

ในเทมเพลตที่มีตำแหน่งโลโก้ ให้เปิด **Photo text → Camera logo** แล้วเลือก **Auto from EXIF**, ชื่อแบรนด์, **Hide logo** หรือ **Choose logo file** รูปที่ล้าง EXIF มาแล้วสามารถเลือกแบรนด์เองได้ โลโก้ที่นำเข้าแบบกำหนดเองจะติดไปกับ Preset ที่บันทึกไว้ [ที่มาของไฟล์โลโก้](src-tauri/assets/brands/SOURCES.md)

ดูชื่อเทมเพลตที่ใช้กับภาพอ้างอิงแต่ละกลุ่มใน [ตารางเทียบภาพอ้างอิง](docs/reference-frames.md)

แอปจะตั้งชื่อไฟล์ผลลัพธ์เป็น `ชื่อเดิม-framed.jpg` หรือ `ชื่อเดิม-framed.png` และเพิ่มเลขเมื่อชื่อซ้ำ **Full resolution** เก็บขนาดพิกเซลของภาพต้นฉบับหลังปรับ EXIF orientation แล้วเพิ่มพื้นที่กรอบ ตัวเลือก longest edge จำกัดขนาดของทั้งภาพรวมกรอบโดยคงอัตราส่วนและจำกัดการขยายไว้ที่ขนาดเต็มของต้นฉบับ

## ติดตั้งและรันบน Windows

ใช้ตัวติดตั้ง x64 ใน `src-tauri/target/release/bundle/nsis/` หรือเปิด `src-tauri/target/release/nzn-photo-studio.exe` จากผลการ build เครื่องต้องมี Microsoft Edge WebView2 Runtime ติดตั้งอยู่แล้ว ตัวติดตั้งแอปไม่ดาวน์โหลด Runtime ระหว่างติดตั้ง [ข้อกำหนดของ Tauri สำหรับ Windows](https://v2.tauri.app/start/prerequisites/#windows)

ไฟล์ Windows รุ่น 1.2.0 ที่สร้างใน workspace นี้อยู่ใน `src-tauri/target/release/` และตัวติดตั้งอยู่ในโฟลเดอร์ `bundle/nsis/` ภายใต้ตำแหน่งเดียวกัน

## พัฒนาและ build

- Node.js 22.12 ขึ้นไปในสาย 22 หรือ 24 ขึ้นไป และ npm
- Rust และ Cargo เวอร์ชัน 1.94 ขึ้นไป
- Windows ใช้ MSVC Build Tools กับ Windows SDK และ WebView2
- macOS ใช้ Xcode Command Line Tools ส่วน Linux ใช้ GTK และ WebKitGTK รวมถึงแพ็กเกจสำหรับ build ตามดิสทริบิวชัน [ข้อกำหนดแยกตามระบบ](https://v2.tauri.app/start/prerequisites/)

```sh
npm ci
npm run tauri -- dev
npm run check
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings
```

| ระบบ | คำสั่ง build บนระบบนั้น |
| --- | --- |
| Windows | `npm run tauri -- build --bundles nsis -- --locked` |
| macOS | `npm run tauri -- build --bundles dmg -- --locked` |
| Linux | `npm run tauri -- build --bundles appimage,deb -- --locked` |

ครั้งแรก npm, Cargo และตัวสร้าง installer จะดาวน์โหลดเครื่องมือสำหรับ build ตัวแอป Release บรรจุ UI และฟอนต์ไว้ในโปรแกรม การเปิด Gallery การเรนเดอร์ และการ Export ทำงานในเครื่อง

## โครงสร้างและข้อมูล

ซอร์ส UI อยู่ใน `src/` และ Rust อยู่ใน `src-tauri/src/` แอปเก็บ Preset ใน `presets.json` ใต้ Tauri app data directory ของบัญชีผู้ใช้ บน Windows คือ `%APPDATA%\studio.nzn.photo\presets.json` ส่วนโหมด Light และ Dark บันทึกใน local storage ของ WebView สถานะ Gallery อยู่ในหน่วยความจำของเซสชัน

รายละเอียดข้อกำหนด ข้อจำกัด และการทดสอบอยู่ใน [requirements](docs/requirements.md) และ [testing](docs/testing.md) ดูการไหลของข้อมูลใน [ARCHITECTURE.md](ARCHITECTURE.md) และแนวทาง UI ใน [DESIGN.md](DESIGN.md)

ฟอนต์กรอบมาจาก Noto Sans Thai และ Noto Serif Thai ภายใต้ SIL Open Font License [Noto Sans Thai](https://github.com/google/fonts/tree/main/ofl/notosansthai) · [Noto Serif Thai](https://github.com/google/fonts/tree/main/ofl/notoserifthai)
