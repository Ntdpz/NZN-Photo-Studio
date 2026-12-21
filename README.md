# NZN Photo Studio V1

โปรแกรมเดสก์ท็อปสำหรับใส่กรอบรูป จัดคอลลาจ และพิมพ์ข้อมูล EXIF บนภาพ เหมาะกับงานที่ต้องใช้กรอบเดียวกันกับรูปหลายใบ ตั้งแต่ภาพเดี่ยวพร้อมแถบข้อมูลกล้องไปจนถึงชุดภาพสำหรับโพสต์ แอปทำงานบนเครื่องและเปิดไฟล์ต้นฉบับแบบอ่านอย่างเดียว

รุ่น **1.2.0** มีเทมเพลต **32 แบบ** และโลโก้กล้อง **10 แบบ** ให้เลือกตาม EXIF หรือเลือกด้วยตัวเอง

## เริ่มใช้งานบน Windows

| ไฟล์ Windows x64 | วิธีใช้ |
| --- | --- |
| `src-tauri/target/release/nzn-photo-studio.exe` · 11.99 MiB | เปิดไฟล์ Portable ได้โดยตรง |
| `src-tauri/target/release/bundle/nsis/NZN Photo Studio V1_1.2.0_x64-setup.exe` · 3.03 MiB | เปิดตัวติดตั้ง NSIS แล้วทำตามขั้นตอน |

ไฟล์ทั้งสองเป็นผลลัพธ์จาก Release build และต้องใช้ **Microsoft Edge WebView2 Runtime** ที่มีอยู่ในเครื่อง ตัวติดตั้งตั้งค่าให้ข้ามการดาวน์โหลด Runtime ส่วนผู้ที่เปิดจากซอร์สสามารถสร้างไฟล์ตามขั้นตอนในหัวข้อพัฒนาและ Build [ข้อกำหนดของ Tauri บน Windows](https://v2.tauri.app/start/prerequisites/#windows)

### ใส่กรอบแบบภาพอ้างอิง

1. เปิดแอป กด **Import photos** แล้วเลือก JPEG หรือ PNG คลิกรูปใน Gallery เพื่อดู Preview และติ๊กช่องของรูปที่ต้องการส่งออก
2. ใน **Frame settings** เลือก **EXIF → Signature Strip** เพื่อทำภาพเต็มขอบพร้อมแถบล่าง โลโก้อยู่ซ้าย รุ่นกล้องและค่าถ่ายอยู่กลาง ทางยาวโฟกัสแสดงด้วยตัวใหญ่ ส่วนเครดิตกับวันเวลาอยู่ขวา
3. เปิด **Photo text → Camera logo** แล้วใช้ **Auto from EXIF** หรือเลือกแบรนด์จากรายการ กรอก **Photographer**, **Location** หรือ **Caption** ตามที่ต้องการ
4. กด **Export** เลือก JPEG หรือ PNG กำหนดความละเอียด แล้วกด **Choose folder & export** เพื่อเลือกโฟลเดอร์ปลายทาง

ใช้ [ตารางเทียบภาพอ้างอิง](docs/reference-frames.md) เพื่อหาเทมเพลตจากชื่อไฟล์ตัวอย่าง เช่น `27312.jpg` ใช้ **Signature Strip** และ `27299_0.jpg` ใช้ **Field Notes**

## เทมเพลตและการปรับภาพ

| หมวด | เทมเพลต |
| --- | --- |
| **Frames** | Minimal White, Minimal Black, Polaroid, Custom Frame, Gallery Mat, Soft Print, Glass Print, Warm Paper, Film Negative |
| **EXIF** | Signature Strip, Split Strip, Credit Strip, Badge Strip, Studio Print, Date Card, Exposure Cards, Camera Header, Field Notes, Ambient Print, EXIF Overlay, Lower Third, Inset Overlay, Photo Credit |
| **Covers** | Watermark, Brand Cover, Center Stamp, Editorial, Vertical Title, Corner Title |
| **Collage** | Triptych, Color & Mono, Diptych |

ส่วน **Appearance** ใช้ปรับความกว้างกรอบ สีพื้น สีข้อความ ฟอนต์ ขนาดข้อความ และการวางตำแหน่งตามเทมเพลต สำหรับ **Field Notes** และ **Editorial** ตัวเลือก **Placement** ใช้สลับแถบข้อความระหว่างขอบซ้ายและขวา

ใน **Photo text** คุณเปิดหรือปิดข้อมูล EXIF ทีละรายการได้ ข้อมูลที่รองรับคือรุ่นกล้อง รุ่นเลนส์ ทางยาวโฟกัส รูรับแสง ความเร็วชัตเตอร์ ISO ชื่อผู้ผลิต และวันเวลาถ่าย ช่อง EXIF ที่แก้จะมีผลกับภาพที่กำลังดู ส่วน **Title**, **Photographer**, **Location** และ **Caption** ใช้กับชุดที่ส่งออกตามเลย์เอาต์ของเทมเพลต กด **Reset text** เพื่อคืนค่า EXIF ของรูปที่กำลังดู

### โลโก้กล้อง

เทมเพลตที่มีตำแหน่งโลโก้จะแสดงตัวเลือก **Camera logo** ใน **Photo text**

- **Auto from EXIF** ใช้ชื่อผู้ผลิตและรุ่นกล้องของแต่ละภาพเพื่อเลือกโลโก้
- เลือก Samsung, Sony wordmark, Sony Alpha, Canon, Nikon, Fujifilm, Leica, LUMIX, DJI หรือ Hasselblad ได้เอง เหมาะกับไฟล์ที่ไม่มี EXIF
- **Choose logo file** รองรับ PNG และ JPEG แอปฝังสำเนาโลโก้ด้านยาวสูงสุด 256 พิกเซลไว้ใน Preset ที่บันทึก โลโก้ PNG โปร่งใสจะคงความโปร่งใสไว้ตอนวางบนกรอบ
- **Hide logo** ซ่อนโลโก้ในกรอบ

ดู [ที่มาของไฟล์โลโก้](src-tauri/assets/brands/SOURCES.md)

### คอลลาจ

รูปที่ติ๊กจะถูกจัดกลุ่มตามลำดับแถวใน Gallery **Triptych** ใช้สูงสุดสามรูปต่อไฟล์ ส่วน **Color & Mono** และ **Diptych** ใช้สองรูป หากชุดสุดท้ายของเทมเพลตแบบคู่เหลือรูปเดียว แอปจะใช้รูปนั้นทั้งสองช่อง **Color & Mono** แปลงช่องที่สองเป็นขาวดำ ข้อมูล EXIF ของคอลลาจมาจากรูปแรก และภาพในช่องอาจถูกครอปให้พอดีกับเลย์เอาต์

### Preset และการส่งออก

ตั้งชื่อใน **Presets** แล้วกด **Save preset** เพื่อเก็บค่ากรอบ ข้อความร่วม และโลโก้ เลือกชื่อแล้วกด **Apply** เพื่อใช้ซ้ำ การบันทึกชื่อเดิมจะอัปเดต Preset นั้น ข้อความ EXIF ที่แก้เฉพาะรูปจะอยู่ในเซสชัน Gallery

| ตัวเลือก | พฤติกรรม |
| --- | --- |
| JPEG | เลือกคุณภาพ 1–100 ภาพผลลัพธ์ถูกบีบอัดใหม่ |
| PNG | เก็บภาพที่เรนเดอร์แล้วแบบ lossless ใน RGB 8 บิต |
| Full resolution | กรอบภาพเดี่ยวใช้ขนาดพิกเซลหลังปรับ EXIF orientation แล้วเพิ่มพื้นที่กรอบ |
| Longest edge | จำกัดด้านยาวของไฟล์ผลลัพธ์ทั้งชิ้น รวมกรอบและคอลลาจ เลือกค่าที่กำหนดไว้หรือป้อน 64–20,000 px |
| Cancel export | หยุดที่จุดตรวจของงานปัจจุบันและเก็บไฟล์ที่ส่งออกเสร็จแล้ว |

ผลลัพธ์ใช้ชื่อ `ชื่อเดิม-framed.jpg` หรือ `ชื่อเดิม-framed.png` หากชื่อซ้ำจะเพิ่มเลข เช่น `ชื่อเดิม-framed-2.jpg` คอลลาจใช้ชื่อรูปแรกของชุด แอปประกอบ PNG โปร่งใสเข้ากับสีพื้นกรอบ และไฟล์ผลลัพธ์ไม่มี EXIF/GPS หรือโปรไฟล์ ICC เดิม

## พัฒนาและ Build

โครงการใช้ **Tauri 2**, **TypeScript**, **Vite**, **CSS** และ **Rust** โค้ด Rust ใช้ `image` สำหรับ JPEG/PNG, `kamadak-exif` สำหรับข้อมูลกล้อง และ `rustybuzz` กับ `ab_glyph` สำหรับจัดรูปและวาดตัวอักษร

เตรียม Node.js 22.12 ขึ้นไปในสาย 22 หรือ Node.js 24 ขึ้นไป พร้อม npm และ Rust/Cargo 1.94 ขึ้นไป Windows ต้องมี MSVC Build Tools, Windows SDK และ WebView2 ส่วน macOS ต้องมี Xcode Command Line Tools และ Linux ต้องมีชุดเครื่องมือของดิสทริบิวชันรวมถึง GTK และ WebKitGTK [ข้อกำหนดของ Tauri แยกตามระบบ](https://v2.tauri.app/start/prerequisites/)

รันจากโฟลเดอร์โครงการ

```sh
npm ci
npm run tauri -- dev
```

`npm run tauri -- dev` เปิด Vite บน `127.0.0.1:1420` และเปิดหน้าต่าง Desktop สำหรับทดสอบ Import และ Export ผ่าน Tauri

| ระบบ | คำสั่ง Build บนระบบนั้น |
| --- | --- |
| Windows | `npm run tauri -- build --bundles nsis -- --locked` |
| macOS | `npm run tauri -- build --bundles dmg -- --locked` |
| Linux | `npm run tauri -- build --bundles appimage,deb -- --locked` |

เครื่องมือ Build จะดาวน์โหลด dependencies และเครื่องมือแพ็กเกจตามที่จำเป็น แอป Release บรรจุ UI ฟอนต์ และโลโก้ไว้กับตัวโปรแกรม การเปิดรูป เรนเดอร์ และส่งออกทำงานบนเครื่อง

## โครงสร้างและข้อมูลในเครื่อง

| ตำแหน่ง | หน้าที่ |
| --- | --- |
| [`src/`](src/) | UI, Gallery, ตัวเลือกเทมเพลต, Design Tokens และ Tauri IPC |
| [`src-tauri/src/`](src-tauri/src/) | อ่านรูปและ EXIF, เรนเดอร์, จัดคอลลาจ, บันทึก Preset และส่งออก |
| [`src-tauri/assets/`](src-tauri/assets/) | ฟอนต์และไฟล์โลโก้ที่บรรจุมากับแอป |
| [`scripts/`](scripts/) | Windows smoke test และเครื่องมือวัดผล |

ตัวแอปใช้ renderer เดียวกันกับ Preview และ Export โดยใช้ภาพย่อระหว่างปรับกรอบและอ่านต้นฉบับใหม่ตอน Export งานพิกเซลทำทีละชุดบน Rust worker ภาพนำเข้ารองรับสูงสุด 80 ล้านพิกเซลและ 20,000 px ต่อด้าน [สถาปัตยกรรม](ARCHITECTURE.md)

Preset เก็บใน `presets.json` ใต้ Tauri app data directory ของผู้ใช้ บน Windows คือ `%APPDATA%\studio.nzn.photo\presets.json` ตัวเลือก Light/Dark อยู่ใน local storage ของ WebView ส่วน Gallery อยู่ในหน่วยความจำของเซสชัน

## ทดสอบ

```sh
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings
```

หลัง Build Windows Release ใช้ `node scripts/windows-smoke.mjs` เพื่อรันทดสอบ โดยดูผลใน `.test-output/windows-*/results.json`

รุ่น 1.2.0 ผ่าน Windows smoke test สำหรับ Preview ของกรอบอ้างอิง 28 แบบ การเลือกและนำเข้าโลโก้ การส่งออก JPEG/PNG, Preset และ Cancel พร้อมตรวจ SHA-256 ของต้นฉบับ ผลทดสอบนี้ครอบคลุม Release EXE บน Windows x64 ส่วนการติดตั้งผ่าน NSIS การลากไฟล์ผ่าน Windows OLE และการรันบน macOS/Linux ยังไม่มีผลยืนยัน [วิธีทดสอบซ้ำและผลวัดจริง](docs/testing.md)

## แก้ปัญหาเบื้องต้น

| อาการ | วิธีตรวจ |
| --- | --- |
| เปิด EXE บน Windows แล้วหน้าต่างไม่ขึ้น | ตรวจว่าเครื่องมี Edge WebView2 Runtime และใช้ตัวโปรแกรมตรงกับสถาปัตยกรรม x64 |
| ข้อมูลกล้องหรือวันเวลาว่าง | ตรวจ EXIF ของไฟล์หรือกรอกค่าใน **Photo text** สำหรับภาพนั้น |
| เลือก **Auto from EXIF** แล้วโลโก้ไม่ขึ้น | ตรวจว่าเทมเพลตมีตัวเลือก **Camera logo** และข้อมูล Camera brand มีค่า จากนั้นลองเลือกแบรนด์เอง |
| Export แล้วแจ้งว่าภาพใหญ่เกินกำหนด | เลือก **Longest edge** ให้เล็กลงเพื่อเผื่อพื้นที่กรอบหรือคอลลาจ |
| เปิด Preset แล้วแจ้งว่าอ่าน JSON ไม่ได้ | สำรอง `presets.json` และตรวจความสมบูรณ์ของไฟล์ก่อนแก้ไข แอปเก็บไฟล์เดิมไว้เมื่ออ่านไม่ได้ |

## เอกสารประกอบและเครดิต

[ข้อกำหนดและข้อจำกัด](docs/requirements.md) · [แนวทางออกแบบ UI](DESIGN.md) · [ประวัติการเปลี่ยนแปลง](CHANGELOG.md) · [Roadmap](ROADMAP.md)

ฟอนต์กรอบใช้ Noto Sans Thai และ Noto Serif Thai ภายใต้ SIL Open Font License [Noto Sans Thai](https://github.com/google/fonts/tree/main/ofl/notosansthai) · [Noto Serif Thai](https://github.com/google/fonts/tree/main/ofl/notoserifthai)
