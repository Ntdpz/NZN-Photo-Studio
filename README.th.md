<div align="center">
  <p><a href="README.md" lang="en">English</a> · <strong>ภาษาไทย</strong></p>
  <img src="assets/cover.png" alt="โลโก้นกฮูก NZN-Frame คู่กับภาพตัวอย่าง Signature Strip ในแอป" width="100%" />
  <br /><br />
  <h1>NZN-Frame</h1>
  <p><b>ใส่กรอบรูป จัดคอลลาจ และแสดงข้อมูล EXIF แบบออฟไลน์</b></p>
  <p>
    <a href="https://github.com/Ntdpz/NZN-Photo-Studio/releases/latest"><img src="https://img.shields.io/github/v/release/Ntdpz/NZN-Photo-Studio?style=for-the-badge&amp;label=Version&amp;color=ff6b6b" alt="เวอร์ชันล่าสุด" /></a>
    <a href="https://github.com/Ntdpz/NZN-Photo-Studio/releases"><img src="https://img.shields.io/github/downloads/Ntdpz/NZN-Photo-Studio/total?style=for-the-badge&amp;label=Downloads&amp;color=1dd1a1" alt="ยอดดาวน์โหลดทั้งหมด" /></a>
    <img src="https://img.shields.io/badge/Free-MIT_Source-48dbfb?style=for-the-badge" alt="ใช้งานฟรี และเผยแพร่ซอร์สโค้ดของโปรเจกต์ภายใต้ MIT License" />
  </p>
  <br />
  <a href="https://github.com/Ntdpz/NZN-Photo-Studio/releases/latest"><img src="assets/btn-download-nzn.png" height="80" alt="ดาวน์โหลดเวอร์ชันล่าสุด" /></a>
  <p><sub>Windows x64 · <a href="https://github.com/Ntdpz/NZN-Photo-Studio/releases">ดูทุกรุ่น</a></sub></p>
</div>

---

## ภาพหน้าจอ

<div align="center">
  <a href="docs/images/nzn-frame-v1.3.1-windows.png"><img src="docs/images/nzn-frame-v1.3.1-windows.png" width="240" alt="ธีมมืดแสดงตัวอย่าง Signature Strip พร้อมโลโก้ Samsung" /></a>
  &nbsp;
  <a href="assets/screen-2.png"><img src="assets/screen-2.png" width="240" alt="ธีมสว่างแสดงตัวอย่าง Signature Strip และตัวเลือกเทมเพลต EXIF" /></a>
  &nbsp;
  <a href="assets/screen-3.png"><img src="assets/screen-3.png" width="240" alt="ตัวอย่างกรอบ Polaroid พร้อมตัวเลือกปรับหน้าตากรอบ" /></a>
</div>

---

## ฟีเจอร์

- **32 เทมเพลต** สำหรับกรอบรูป แถบ EXIF ปกตัวอักษร และคอลลาจ ดูตัวอย่างก่อนส่งออกและบันทึกค่าที่ใช้เป็น Preset ได้
- **แก้ไขข้อความ EXIF ได้** แสดงข้อมูลกล้อง ค่าการถ่าย และเครดิตภาพ เลือกโลโก้กล้องจาก 10 แบบที่มากับแอป ให้แอปเลือกจาก EXIF หรือนำเข้าไฟล์โลโก้เองได้
- **ส่งออก JPEG และ PNG หลายรูปพร้อมกัน** ประมวลผลในเครื่อง เปิดต้นฉบับแบบอ่านอย่างเดียว และบันทึกผลลัพธ์ลงโฟลเดอร์ที่เลือก

---

## ดาวน์โหลดสำหรับ Windows

ทั้งสองแบบใช้ Microsoft Edge WebView2 Runtime และบันทึก Preset ลงในโฟลเดอร์ข้อมูลแอปของ Windows [ข้อกำหนดบน Windows](https://v2.tauri.app/start/prerequisites/#windows)

| รูปแบบ | วิธีเริ่มใช้งาน |
| --- | --- |
| Installer | ดาวน์โหลดและเปิด [`NZN-Photo-Studio-v1.3.1-windows-x64-setup.exe`](https://github.com/Ntdpz/NZN-Photo-Studio/releases/download/v1.3.1/NZN-Photo-Studio-v1.3.1-windows-x64-setup.exe) |
| Portable | ดาวน์โหลดและแตกไฟล์ [`NZN-Photo-Studio-v1.3.1-windows-x64-portable.zip`](https://github.com/Ntdpz/NZN-Photo-Studio/releases/download/v1.3.1/NZN-Photo-Studio-v1.3.1-windows-x64-portable.zip) แล้วเปิด `NZN Photo Studio.exe` จากโฟลเดอร์ที่แตกไฟล์ |

[ค่า SHA-256 สำหรับตรวจไฟล์](https://github.com/Ntdpz/NZN-Photo-Studio/releases/download/v1.3.1/SHA256SUMS.txt) · [ประวัติการเปลี่ยนแปลง](CHANGELOG.md)

ตั้งแต่ v1.3.0 แอปบน Windows x64 แสดงเลขรุ่นในส่วนหัว กด **Check for updates** เพื่อเทียบรุ่น แล้วกด **Update & restart** เพื่อตรวจสอบและติดตั้งแพ็กเกจจาก GitHub Releases ตามรูปแบบที่ใช้อยู่ รุ่น Portable เก็บสำเนา EXE เดิมไว้จนกว่าแอปรุ่นใหม่จะเปิดสำเร็จ หากใช้รุ่นก่อน v1.3.0 ให้ดาวน์โหลดตัวติดตั้งหรือแตก ZIP รุ่นใหม่ด้วยตนเองหนึ่งครั้ง ชื่อไฟล์ Release และ EXE ใน Portable ZIP ใช้ชื่อเดิมเพื่อให้ตัวอัปเดต v1.3.0 ทำงานได้

## เริ่มใช้งาน

1. กด **Import photos** แล้วเลือกไฟล์ JPEG หรือ PNG คลิกรูปใน **Gallery** เพื่อดูตัวอย่าง แล้วติ๊กรูปที่ต้องการส่งออก
2. ใน **Frame settings** เลือก **EXIF → Signature Strip** เพื่อวางรูปแบบเต็มขอบพร้อมแถบข้อมูลด้านล่าง แถบนี้วางโลโก้ทางซ้าย กล้องและค่าการถ่ายตรงกลาง และเครดิตกับเวลาถ่ายทางขวา
3. เปิด **Photo text → Camera logo** แล้วเลือก **Auto from EXIF** หรือเลือกแบรนด์เอง กรอก **Photographer**, **Location** หรือ **Caption** ตามต้องการ
4. กด **Export** เลือก JPEG หรือ PNG และขนาดผลลัพธ์ จากนั้นกด **Choose folder & export**

กดปุ่มดวงอาทิตย์หรือดวงจันทร์ในส่วนหัวเพื่อสลับธีม Light และ Dark ธีมเปลี่ยนสีหน้าตาแอป ส่วนสีของกรอบขึ้นอยู่กับเทมเพลตและค่าที่เลือก [เทียบภาพอ้างอิงกับเทมเพลต](docs/reference-frames.md)

## เทมเพลตและการตั้งค่า

| หมวด | เทมเพลต |
| --- | --- |
| **Frames** | Minimal White, Minimal Black, Polaroid, Custom Frame, Gallery Mat, Soft Print, Glass Print, Warm Paper, Film Negative |
| **EXIF** | Signature Strip, Split Strip, Credit Strip, Badge Strip, Studio Print, Date Card, Exposure Cards, Camera Header, Field Notes, Ambient Print, EXIF Overlay, Lower Third, Inset Overlay, Photo Credit |
| **Covers** | Watermark, Brand Cover, Center Stamp, Editorial, Vertical Title, Corner Title |
| **Collage** | Triptych, Color & Mono, Diptych |

**Appearance** ใช้ปรับความกว้างกรอบ สีพื้น สีข้อความ แบบอักษร ขนาด และตำแหน่ง ใน **Field Notes** และ **Editorial** ค่า **Placement** ใช้ย้ายแผงข้อความระหว่างขอบซ้ายกับขอบขวา

**Photo text** ใช้เลือกว่าจะแสดงข้อมูล EXIF ช่องใด แอปอ่านผู้ผลิตและรุ่นกล้อง รุ่นเลนส์ ทางยาวโฟกัส รูรับแสง ความเร็วชัตเตอร์ ISO และวันเวลาถ่าย การแก้ข้อความ EXIF มีผลกับรูปที่เปิดอยู่ กด **Reset text** เพื่อคืนค่าที่อ่านมาตอนนำเข้า ส่วน **Title**, **Photographer**, **Location** และ **Caption** ใช้ร่วมกันกับรูปที่เลือกและแสดงตามเทมเพลต

### โลโก้กล้อง

- **Auto from EXIF** เลือกโลโก้จากผู้ผลิตและรุ่นกล้อง หรือเลือก Samsung, Sony wordmark, Sony Alpha, Canon, Nikon, Fujifilm, Leica, LUMIX, DJI หรือ Hasselblad เองได้
- **Choose logo file** นำเข้า PNG หรือ JPEG เมื่อบันทึก Preset แอปจะเก็บสำเนาโลโก้ที่มีด้านยาวไม่เกิน 256 พิกเซล และรักษาพื้นโปร่งใสของโลโก้ PNG ตอนวางบนกรอบ
- **Hide logo** ซ่อนโลโก้ ตัวเลือกนี้แสดงในเทมเพลตที่มีตำแหน่งสำหรับโลโก้

ดู [ที่มาและเครดิตโลโก้](src-tauri/assets/brands/SOURCES.md)

### คอลลาจ

แอปจัดกลุ่มรูปที่เลือกตามลำดับใน Gallery โดย **Triptych** ใช้รูปได้สูงสุดสามรูปต่อคอลลาจ ส่วน **Color & Mono** และ **Diptych** ใช้สองรูป หากเหลือรูปเดียวในเลย์เอาต์สองช่อง แอปจะใช้รูปนั้นทั้งสองช่อง เทมเพลต Color & Mono แปลงรูปในช่องที่สองเป็นขาวดำ คอลลาจใช้ข้อมูล EXIF จากรูปแรกและอาจครอปรูปให้พอดีกับช่อง

### Preset และการส่งออก

ตั้งชื่อแล้วกด **Save preset** เพื่อบันทึกค่ากรอบ ข้อความที่ใช้ร่วมกัน และโลโก้ เลือก Preset ที่บันทึกไว้แล้วกด **Apply** เพื่อเรียกใช้ การบันทึกด้วยชื่อเดิมจะอัปเดต Preset นั้น ส่วนข้อความ EXIF ที่แก้รายรูปจะอยู่ใน Gallery จนจบเซสชัน

| ตัวเลือก | ผลลัพธ์ |
| --- | --- |
| **JPEG** | เรนเดอร์และบีบอัดใหม่ โดยเลือกคุณภาพได้ตั้งแต่ 1 ถึง 100 |
| **PNG** | บันทึกผลลัพธ์แบบไม่สูญเสียข้อมูลเป็น RGB 8 บิต |
| **Full resolution** | กรอบรูปเดี่ยวรักษาขนาดพิกเซลของรูปหลังปรับทิศทางตาม EXIF แล้วเพิ่มพื้นที่กรอบ |
| **Longest edge** | จำกัดด้านยาวของผลลัพธ์รวมกรอบ เลือกขนาดสำเร็จรูปหรือกรอก 64–20,000 พิกเซล |
| **Cancel export** | หยุดเมื่อถึงจุดตรวจระหว่างประมวลผล และเก็บไฟล์ที่เขียนเสร็จแล้ว |

แอปตั้งชื่อผลลัพธ์แบบ `photo-framed.jpg` หรือ `photo-framed.png` และเติมเลข เช่น `-2` หากชื่อซ้ำ คอลลาจใช้ชื่อจากรูปแรก แอปวางส่วนโปร่งใสของภาพต้นฉบับ PNG บนพื้นหลังของกรอบ และส่งออกภาพโดยตัดข้อมูล EXIF, GPS และโปรไฟล์สี ICC ของต้นฉบับออก

## พัฒนาและบิลด์

แอปใช้ **Tauri 2**, **TypeScript**, **Vite**, **CSS** และ **Rust** ฝั่ง Rust ใช้ `image` ประมวลผล JPEG และ PNG, `kamadak-exif` อ่านข้อมูลกล้อง และ `rustybuzz` กับ `ab_glyph` จัดรูปและวาดตัวอักษร

ใช้ Node.js 22.12 ขึ้นไปในสาย 22.x หรือ Node.js 24 ขึ้นไป พร้อม npm และ Rust/Cargo 1.94 ขึ้นไป บน Windows ต้องมี MSVC Build Tools, Windows SDK และ WebView2 บน macOS ใช้ Xcode Command Line Tools ส่วน Linux ใช้แพ็กเกจตามดิสโทร เช่น GTK และ WebKitGTK [ข้อกำหนดของ Tauri แยกตามแพลตฟอร์ม](https://v2.tauri.app/start/prerequisites/)

```sh
git clone https://github.com/Ntdpz/NZN-Photo-Studio.git
cd NZN-Photo-Studio
npm ci
npm run tauri -- dev
```

คำสั่งพัฒนาเปิด Vite ที่ `127.0.0.1:1420` และเปิดหน้าต่างเดสก์ท็อปสำหรับทดสอบการนำเข้าและส่งออกไฟล์

| แพลตฟอร์ม | คำสั่งที่รันบนแพลตฟอร์มนั้น |
| --- | --- |
| Windows x64 | `npm run tauri -- build --target x86_64-pc-windows-msvc --bundles nsis -- --locked` |
| macOS | `npm run tauri -- build --bundles dmg -- --locked` |
| Linux | `npm run tauri -- build --bundles appimage,deb -- --locked` |

เครื่องมือบิลด์ดาวน์โหลด dependencies และเครื่องมือแพ็กไฟล์ตามที่ต้องใช้ ส่วน Release รวม UI ฟอนต์ และโลโก้ไว้ในแอปเพื่อให้เปิด ประมวลผล และส่งออกภาพแบบออฟไลน์ บน Windows x64 ไฟล์ EXE อยู่ที่ `src-tauri/target/x86_64-pc-windows-msvc/release/` และ Installer อยู่ในโฟลเดอร์ย่อย `bundle/nsis/`

## โครงสร้างโปรเจกต์และข้อมูลในเครื่อง

| พาธ | หน้าที่ |
| --- | --- |
| [`src/`](src/) | UI, Gallery, ตัวเลือกเทมเพลต, Design Tokens และ Tauri IPC |
| [`src-tauri/src/`](src-tauri/src/) | โหลดรูป อ่าน EXIF เรนเดอร์ ประกอบคอลลาจ จัดการ Preset และส่งออก |
| [`src-tauri/assets/`](src-tauri/assets/) | ฟอนต์และโลโก้กล้องที่มากับแอป |
| [`scripts/`](scripts/) | Windows smoke test และเครื่องมือวัดประสิทธิภาพ |

ภาพตัวอย่างและการส่งออกใช้ renderer เดียวกัน แอปใช้ภาพลดขนาดสำหรับตัวอย่างแล้วเปิดต้นฉบับใหม่เมื่อต้องส่งออก Rust ประมวลผลต้นฉบับเต็มความละเอียดทีละรูป โดยรองรับภาพสูงสุด 80 ล้านพิกเซลและ 20,000 พิกเซลต่อด้าน [สถาปัตยกรรม](ARCHITECTURE.md)

Preset อยู่ในไฟล์ `presets.json` ภายใต้โฟลเดอร์ข้อมูลแอปของ Tauri สำหรับผู้ใช้แต่ละคน บน Windows ใช้พาธ `%APPDATA%\studio.nzn.photo\presets.json` ธีมบันทึกไว้ใน WebView local storage ส่วน Gallery อยู่ในเซสชันปัจจุบัน

## ทดสอบ

```sh
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings
```

หลังบิลด์ Release สำหรับ Windows x64 ให้รัน `node scripts/windows-smoke.mjs src-tauri/target/x86_64-pc-windows-msvc/release/nzn-photo-studio.exe` สคริปต์บันทึกผลไว้ที่ `.test-output/windows-*/results.json` ดูผลที่วัดได้และขอบเขตการทดสอบใน [คู่มือทดสอบ](docs/testing.md)

## แก้ปัญหาเบื้องต้น

| อาการ | วิธีตรวจ |
| --- | --- |
| เปิด EXE บน Windows แล้วไม่มีหน้าต่าง | ตรวจว่าติดตั้ง WebView2 Runtime แล้วและเครื่องรองรับแอป Windows x64 |
| ค่ากล้องหรือเวลาถ่ายว่าง | ตรวจ EXIF ของต้นฉบับ หรือกรอกค่าของรูปนั้นใน **Photo text** |
| **Auto from EXIF** ไม่แสดงโลโก้ | ตรวจว่าเทมเพลตมีตำแหน่งโลโก้และรูปมีข้อมูลผู้ผลิตกล้องที่รองรับ หรือเลือกแบรนด์เอง |
| แอปแจ้งว่าขนาดส่งออกใหญ่เกินกำหนด | ลดค่า **Longest edge** เพื่อให้กรอบหรือคอลลาจอยู่ในขีดจำกัด |
| แอปอ่านไฟล์ Preset ไม่ได้ | สำรอง `presets.json` ก่อนตรวจไฟล์ แอปเก็บไฟล์เดิมไว้เมื่ออ่านไม่ได้ |

## เอกสาร

[ข้อกำหนดและขีดจำกัด](docs/requirements.md) · [การออกแบบ UI](DESIGN.md) · [แผนพัฒนา](ROADMAP.md)

## แจ้งปัญหาและร่วมพัฒนา

- แจ้งปัญหาโดยระบุรุ่นแอป ระบบปฏิบัติการ ขั้นตอนที่ทำให้เกิดปัญหา และผลที่คาดไว้ หากปัญหาเกิดกับรูปเฉพาะ ให้ระบุชนิดและขนาดไฟล์ พร้อมแนบตัวอย่างที่ได้รับอนุญาตให้เผยแพร่ [เปิด Issue](https://github.com/Ntdpz/NZN-Photo-Studio/issues/new)
- เสนอฟีเจอร์หรือการเปลี่ยนแปลงขนาดใหญ่ผ่าน [GitHub Issues](https://github.com/Ntdpz/NZN-Photo-Studio/issues)
- หากต้องการส่งโค้ด ให้ fork โปรเจกต์ สร้าง branch แล้วเปิด Pull Request พร้อมอธิบายการเปลี่ยนแปลงและผลตรวจ สำหรับการแก้ UI ให้แนบภาพหน้าจอ Light และ Dark ของส่วนที่เกี่ยวข้องตามความเหมาะสม

ก่อนส่ง Pull Request อ่าน [แนวทางของโปรเจกต์](AGENTS.md), [สถาปัตยกรรม](ARCHITECTURE.md) และ [คู่มือทดสอบ](docs/testing.md)

## สัญญาอนุญาต

ซอร์สโค้ดและเอกสารที่จัดทำสำหรับโปรเจกต์เผยแพร่ภายใต้ [MIT License](LICENSE) ชื่อ NZN และตรานกฮูกทรงเหลี่ยมเป็นตราสินค้าของโปรเจกต์ สัญญาอนุญาตนี้ไม่ให้สิทธิ์ในเครื่องหมายการค้า

ฟอนต์ที่มากับแอปใช้ SIL Open Font License ตามประกาศของแต่ละชุด [Noto Sans Thai](src-tauri/assets/OFL-Sans.txt) · [Noto Serif Thai](src-tauri/assets/OFL-Serif.txt)

โลโก้กล้องที่มากับแอปมีที่มาและเงื่อนไขของแต่ละแบรนด์ [ที่มาและประกาศสิทธิ์ของโลโก้กล้อง](src-tauri/assets/brands/SOURCES.md)

---

<div align="center">
  <br />
  <a href="https://github.com/Ntdpz"><img src="assets/signature-nzn.png" height="65" alt="พัฒนาโดย NZN" /></a>
  <p><b>พัฒนาโดย NZN</b><br />
    <sub><a href="https://github.com/Ntdpz?tab=repositories">ดูโปรเจกต์อื่นของ NZN</a> · <a href="LICENSE">MIT License</a></sub>
  </p>
</div>
