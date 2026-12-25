# Testing

## README screenshot and download links

Verified on Windows 11 Pro x64 (build 26300), Node.js 26.13.1, and Cargo 1.100.1.

- Passed `npm run build`, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`, and `cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings`.
- Passed `node scripts/windows-smoke.mjs ".test-output/releases/v1.3.1/portable/NZN Photo Studio.exe"`. See `.test-output/windows-3XPq84/results.json`. The README uses this run's `theme-dark.png`, which shows v1.3.1, blue accents, and the Signature Strip preview.
- The GitHub Releases API returned v1.3.1 as the latest release with both Windows x64 assets.

### Bilingual README

On Windows 11 Pro x64 (build 26300) with Node.js 26.13.1 and Cargo 1.100.1, `npm run build`, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`, and `cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings` passed.

Checked both README files for working local paths and reciprocal language links. The GitHub Releases API confirmed that both README files reference the published v1.3.1 Installer, Portable ZIP, and checksum file. The cover and three screenshots reuse app captures from the Windows smoke test cited above.

## คำสั่ง

```powershell
npm ci
npm run check
npm run tauri -- build --target x86_64-pc-windows-msvc --bundles nsis -- --locked
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings
node scripts/windows-smoke.mjs src-tauri/target/x86_64-pc-windows-msvc/release/nzn-photo-studio.exe
```

Smoke test ใช้ Node.js, Windows PowerShell 5.1, WebView2 DevTools Protocol และ UI Automation ของ Windows ตัวทดสอบเปิดไฟล์ Release สร้าง fixture และเขียนภาพทดสอบกับผล JSON ใน `.test-output/windows-*` โปรแกรมใช้ native file และ folder dialogs จริง ส่วนเส้นทาง Drop ใช้ Tauri event จำลองจนถึง Gallery หากตั้ง `$env:NZN_NATIVE_DROP = '1'` สคริปต์จะพยายามลากไฟล์ผ่าน Windows OLE จากหน้าต่างทดสอบและใช้เคอร์เซอร์ชั่วคราว

## สิ่งที่ตรวจ

| การทดสอบ | สิ่งที่ยืนยัน |
| --- | --- |
| Native file dialog | เลือก JPEG และ PNG หลายไฟล์และเพิ่มใน Gallery |
| Tauri drop event จำลอง | ส่งหก path ใน event เดียวและตรวจว่าทุกรูปปรากฏใน Gallery |
| EXIF + orientation | อ่านค่าครบ 6 ช่อง หมุน JPEG จาก 6,000 × 4,000 เป็น 4,000 × 6,000 และ Preview ลดขนาด |
| รายการและค่ากรอบ | เลือกทั้งชุด สลับธีม เปลี่ยน Template และแก้ข้อความ EXIF พร้อม Reset |
| PNG และไฟล์เสีย | เปิด PNG โปร่งใสที่ไม่มี EXIF และแสดงรายละเอียดเมื่อข้าม JPEG เสีย |
| Preset | บันทึก Apply สลับกรอบ เปิดใหม่แล้วยังมีค่าเดิม และลบได้ |
| JPEG และ PNG Export | ใช้ native folder dialog ตรวจ JPEG ขนาดเต็มและตรวจ PNG ด้านยาวที่กำหนด |
| Export ชื่อซ้ำ | ใช้ชื่อที่มีเลขต่อท้ายและตรวจผลลัพธ์เดิมด้วยการเปรียบเทียบไบต์ |
| Cancel และ UI | สลับธีมระหว่างทำงานได้ ยกเลิกงานแล้วตรวจไฟล์ที่เสร็จและไฟล์ชั่วคราว |
| ต้นฉบับ | ตรวจ SHA-256 ก่อนและหลัง Export/Cancel |
| Network | ตรวจ request ที่มาจากหน้า WebView ระหว่าง smoke test |

## วิธีวัดประสิทธิภาพ

วัดบน Windows 11 Pro x64 build 26300, Intel Core Ultra 9 275HX (24 logical processors), RAM 63.4 GiB และ WebView2 159.0.4402.72 ใช้ Release binary ไม่มี dev server ชุด Export มี JPEG 24 MP จำนวน 7 ภาพและ PNG 1200 × 900 จำนวน 1 ภาพ ส่งออก PNG ขนาดเต็มทีละภาพ

Startup วัดตั้งแต่ Node spawn EXE จน DOM พร้อมรับคำสั่งผ่าน CDP สองครั้งโดยใช้โปรไฟล์ WebView2 ของการทดสอบเจาะจง Export wall time วัดจากที่แถบ Progress เปิดจนปิด หลังเลือกโฟลเดอร์ CPU เป็น CPU-seconds จาก sample ก่อนและหลังงาน RAM เป็น working set ที่ sample ได้ของตัวแอป และผลรวม working set ของ process tree ของตัวแอปรวม WebView2 ค่าผลรวมอาจนับ shared pages ซ้ำและรวม overhead ของการวัดผ่าน DevTools

## ผลจริง 21 ธันวาคม 2026

| ตัวชี้วัด | ผล |
| --- | --- |
| Startup 2 ครั้ง | 714 และ 560 ms |
| RAM ขณะเปิดแอปว่าง | แอป 27 MiB, รวม WebView2 395–403 MiB |
| Export PNG 8 รูป | 2.609 วินาที |
| CPU ระหว่าง Export | แอป 2.48 CPU-seconds, รวม WebView2 2.52 CPU-seconds |
| RAM สูงสุดที่ sample ได้ขณะ Export | แอป 250 MiB, รวม WebView2 699 MiB |
| Cancel | จบภายใน 290 ms ในการรันครั้งนี้ ไม่มีไฟล์ผลลัพธ์หรือไฟล์ชั่วคราวในโฟลเดอร์ Cancel |
| ขนาด | EXE 11.37 MiB, ตัวติดตั้ง NSIS 2.81 MiB |

ผลทดสอบไฟล์ EXIF ที่หมุนเป็นแนวตั้งได้ Preview 807 × 1261 px และ JPEG ขนาดเต็มพร้อมกรอบ 4400 × 7033 px ชุดทดสอบตรวจ SHA-256 ของต้นฉบับผ่านทั้งหมด และพบ 0 request ไปยังโฮสต์ภายนอกจากหน้า WebView ระหว่าง smoke test

## ขอบเขตการยืนยัน

ทดสอบ Release binary บน Windows x64 และสร้าง NSIS installer ได้ การลากผ่าน Windows OLE ยังยืนยันไม่ได้ เนื่องจากหน้าต่างแหล่งลากในการทดสอบถูกหน้าต่างอื่นบัง macOS และ Linux มีคำสั่ง build สำหรับเครื่องของแต่ละระบบ การรันบนสองระบบและขั้นตอนติดตั้งด้วยตัว installer ยังไม่มีผลทดสอบในรอบนี้ การตรวจ network ครอบคลุม request จาก WebView ของแอป ส่วนการสื่อสารพื้นหลังของ WebView2 runtime อยู่นอกขอบเขตการวัด

## ผลทดสอบ 1.1.0

รัน `node scripts/windows-smoke.mjs src-tauri/target/v1.1/release/nzn-photo-studio.exe` บน Windows x64 ผ่าน เปิด Preview ของเทมเพลตใหม่ครบ 21 แบบ ตรวจการอ่านชื่อผู้ผลิตและวันเวลาถ่ายจาก EXIF และส่งออก Signature Strip เป็น JPEG 4,000 × 6,400 px จากภาพ 4,000 × 6,000 px ตรวจว่า Triptych รวมสองภาพเป็น PNG หนึ่งไฟล์ ด้านยาว 719 px ภายใต้ขีดจำกัด 721 px ชุดทดสอบเดิมยังตรวจ JPEG/PNG, Preset หลังเปิดแอปใหม่, Cancel, SHA-256 ของต้นฉบับ และการป้องกันชื่อไฟล์ชนกันผ่าน

การรันนี้ส่งออก PNG ขนาดเต็ม 8 รูปใน 2.561 วินาที ใช้ 2.58 CPU-seconds และ peak working set ของตัวแอปอยู่ที่ 251 MiB สำหรับ process tree รวม WebView2 วัดได้ 854 MiB หลังเปิด Preview 21 แบบในเซสชันเดียวกัน

## ผลทดสอบ 1.2.0

Windows x64 Release ผ่าน smoke test ของกรอบอ้างอิง 28 แบบ มีการตรวจพิกเซลสีน้ำเงินของโลโก้ Samsung ที่เลือกจาก EXIF ตรวจว่า **Hide logo** เอาภาพออก และตรวจพิกเซลสีแดงเมื่อเลือก Leica เอง ตัวเลือกไฟล์จริงเปิด PNG เป็นโลโก้กำหนดเองและแสดงตัวอย่างสำเร็จ การส่งออก Signature Strip แบบเต็มความละเอียดเป็น JPEG และ Triptych เป็น PNG ยังคงผ่าน พร้อมการตรวจว่าไฟล์ต้นฉบับคงเดิม

ตั้ง `NZN_REFERENCE_PHOTO` เป็น path ของ `27312.jpg` ก่อนรัน smoke test เพื่อสร้างภาพเทียบ **reference-frames.png** จาก Preview ของแอป ภาพต้นฉบับจะถูกอ่านเพียงอย่างเดียว สคริปต์ทำสำเนาสำหรับทดสอบโดยตัดแถบกรอบเดิมออกจากสำเนา

ส่งออก PNG ขนาดเต็ม 8 รูปใน 2.496 วินาที ใช้ 2.55 CPU-seconds ในตัวแอป ตัวแอปมี peak working set 232 MiB ส่วนผลรวม process tree หลังเปิด Preview 28 แบบคือ 1129 MiB การติดตั้งผ่าน NSIS ยังไม่ได้รันในรอบนี้

## ตรวจโลโก้ NZN ใน 1.2.1

ตรวจ [ตรานกฮูก PNG พื้นโปร่งใส](images/nzn-owl-mark-transparent.png) ขนาด 1,254 × 1,254 px ทั้งสี่มุมมีค่า alpha 0 ส่วนสีดำภายในตรายังคงทึบ ตรวจ Windows x64 Release ด้วย `node scripts/windows-smoke.mjs` ผ่าน รวมการอ่าน alpha 0 จากรูปขนาด 128 × 128 px ที่โหลดในหัวหน้าต่างจริง

ตรวจไอคอนที่ฝังใน Portable EXE และตัวติดตั้ง NSIS ทั้งสองไฟล์มีสีม่วงและมุมโปร่งใส ขั้นตอนติดตั้งยังไม่ได้รัน การ build ฝั่งเว็บผ่านคำสั่ง Tauri, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` และ `cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings` ผ่าน

ตรวจ README บน Windows x64 โดยเทียบรุ่น 1.2.1 กับ Tauri config เทียบภาพหน้าจอกับผล smoke test และยืนยันว่าลิงก์ดาวน์โหลดระบุไฟล์ที่มีอยู่ใน GitHub Release v1.2.0

หลังเพิ่มไฟล์ MIT License และประกาศสิทธิ์ของทรัพยากรใน README ตรวจบน Windows x64 ด้วย `npm run build`, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` และ `cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings` ผ่าน

## ตรวจธีม NZN ใน 1.2.2

Windows x64 Release ผ่าน `node scripts/windows-smoke.mjs` สลับ Light และ Dark ได้จริง ภาพหน้าจอทั้งสองธีมถูกบันทึกเป็น `theme-light.png` และ `theme-dark.png` ในโฟลเดอร์ผลทดสอบ การตรวจสีจาก WebView ยืนยันว่าข้อความบนปุ่มหลัก ข้อความในตัวเลือกที่ไฮไลต์ และข้อความรองมีอัตราส่วนคอนทราสต์อย่างน้อย 4.5:1 ในทั้งสองธีม การส่งออก JPEG และ PNG ชุดทดสอบเดิมผ่านด้วย

`npm run build` ที่เรียกจาก Tauri, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` และ `cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings` ผ่าน สร้าง NSIS สำหรับ Windows x64 แล้ว

หลังเปลี่ยนชื่อเป็น NZN Photo Studio ตรวจชื่อหน้าต่างจากโปรเซสจริงบน Windows x64 และตรวจชื่อในเอกสารเว็บกับหัวหน้าต่างผ่าน smoke test ไฟล์ติดตั้งที่สร้างคือ `NZN Photo Studio_1.2.2_x64-setup.exe` การติดตั้งยังไม่ได้รัน

ตรวจ README เทียบชื่อและเลขรุ่นกับ Tauri config เทียบภาพ Dark mode กับภาพที่บันทึกจาก smoke test และยืนยันว่าลิงก์ดาวน์โหลดทั้งสองไฟล์ตรงกับรายการไฟล์ใน GitHub Release v1.2.0

## ตรวจเอกสารสำหรับโอเพนซอร์ส

ตรวจลิงก์ไฟล์และหัวข้อภายใน README บน Windows x64 build 26300 ผ่าน ใช้ Node.js 26.13.1 และ Rust 1.100.1 รัน `npm run build`, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` และ `cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings` ผ่านทั้งหมด

## ผลทดสอบ 1.2.3 วันที่ 23 ธันวาคม 2026

ทดสอบบน Windows 11 Pro x64 build 26300 ด้วย Node.js 26.13.1, Rust 1.100.1 และ WebView2 159.0.4402.78 สร้างแอปสำหรับ `x86_64-pc-windows-msvc` และตัวติดตั้ง NSIS สำเร็จ `npm run build` ที่เรียกจาก Tauri, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` และ `cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings` ผ่าน `cargo test --locked --release --manifest-path src-tauri/Cargo.toml` รันสำเร็จและรายงาน 0 เทสต์

ตรวจว่า EXE ใน Portable ZIP ตรงกับ Release EXE ด้วย SHA-256 และไอคอน Windows ขนาด 32 × 32 px ที่อ่านจาก EXE กับตัวติดตั้งตรงกันทุกพิกเซล Smoke test จาก EXE ที่แตก ZIP ผ่านทั้ง Light และ Dark, Preview 28 แบบ, Native file/folder dialogs, การนำเข้าโลโก้กล้อง, Preset หลังเปิดแอปใหม่, Export JPEG/PNG, Cancel และ SHA-256 ของต้นฉบับ ภาพใน README บันทึกจาก Dark mode ของแอปที่รันระหว่างการทดสอบนี้

รอบนี้ Export PNG ขนาดเต็ม 8 รูปใน 2.307 วินาที ยกเลิก Export ภายใน 259 ms และไม่มีไฟล์ตกค้าง ไม่พบ request ไปยังโฮสต์ภายนอกจาก WebView ระหว่างทดสอบ รอบนี้ครอบคลุมการเปิด EXE จาก Portable ZIP และการสร้างตัวติดตั้ง NSIS ส่วนการติดตั้งด้วย NSIS, การลากผ่าน Windows OLE และการรันบน macOS/Linux ยังไม่ได้ทดสอบ

## ผลทดสอบ 1.2.4 วันที่ 24 ธันวาคม 2026

ทดสอบบน Windows x64 build 26300 ด้วย Node.js 26.13.1 และ Rust 1.100.1 โดย `npm run build`, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` และ `cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings` ผ่าน สร้างตัวติดตั้ง NSIS สำหรับ Windows x64 และตรวจว่า EXE ใน Portable ZIP ตรงกับ Release EXE ทุกไบต์

Smoke test จาก Release EXE ผ่านทั้ง Light และ Dark รวมการตรวจคอนทราสต์ 4.5:1 ของข้อความบนปุ่มหลัก ตัวเลือกที่ไฮไลต์ และข้อความรอง ตรวจ Preview 28 แบบ, JPEG/PNG Export, Cancel และ SHA-256 ของไฟล์ต้นฉบับผ่าน บันทึกภาพทั้งสองธีมในโฟลเดอร์ผลทดสอบ ตรวจว่าไฟล์ไอคอนทั้งสี่มีมุมโปร่งใส รอบนี้รันแอปจาก Release EXE โดยตรง การติดตั้งผ่าน NSIS และการเปิดจาก Portable ZIP ยังไม่ได้ทดสอบ

## 1.3.0 Windows x64 Update

ทดสอบบน Windows 11 Pro x64 build 26300, Node.js 26.13.1 และ Rust 1.100.1 ผ่าน `npm run build`, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`, `cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings` และ `cargo test --locked --release --manifest-path src-tauri/Cargo.toml` เทสต์ Rust ผ่าน 4 รายการ ครอบคลุม SemVer และการเลือกแพ็กเกจ การปฏิเสธ Release ที่ขาดไฟล์หรือ digest การตรวจขนาดและ SHA-256 และการคืน EXE เดิมเมื่อไฟล์ใหม่เปิดไม่ได้

บิลด์ NSIS และแพ็ก Portable ZIP ด้วย `scripts/package-windows-release.ps1` ผ่าน ตรวจ SHA-256 ของ EXE ใน ZIP ตรงกับ EXE ที่บิลด์ รัน `node scripts/windows-smoke.mjs` โดยระบุ EXE จาก ZIP ที่แตกแล้ว ผ่านทั้ง Light และ Dark, Preview 28 แบบ, Native file/folder dialogs, Preset หลังเปิดใหม่, Export JPEG/PNG, Cancel และความคงเดิมของต้นฉบับ

แอป 1.3.0 ที่บิลด์แสดงเลขรุ่นบนหน้าหลักและกด **Check for updates** ผ่านกับ GitHub Releases จริง โดยรุ่นที่เผยแพร่ล่าสุดขณะทดสอบคือ 1.2.3 รันตัวช่วยอัปเดต Portable ในโฟลเดอร์ทดสอบที่มีช่องว่างสำเร็จทั้งกรณี EXE ใหม่เปิดหน้าหลักและล้างไฟล์ staging และกรณี EXE ใหม่เปิดไม่ได้ คืนไฟล์เดิมทุกไบต์ แล้วเปิดรุ่นเดิมพร้อมข้อความแจ้งผล

ทดสอบเส้นทางพบอัปเดตด้วยบิลด์เฉพาะกิจที่ใช้โค้ดตัวอัปเดตเดียวกับ 1.3.0 และตั้งเวอร์ชันเป็น 1.2.2 โมดัลแสดง 1.2.2 → 1.2.3 จาก GitHub จริงและเลือกชื่อไฟล์ถูกต้องทั้งโฟลเดอร์จำลอง Installer และ Portable ตรวจขนาดโมดัลและการคืนโฟกัสเมื่อกด **Later** ผ่าน ฝั่ง Portable กด **Update & restart** แล้วดาวน์โหลด ZIP จริง ตรวจ SHA-256 และแทนที่ EXE ที่พาธเดิมสำเร็จ รุ่น 1.2.3 ส่งสัญญาณพร้อมใช้งานไม่ได้เพราะยังไม่มีตัวอัปเดต หลังครบกำหนดตัวช่วยคืน EXE ทดสอบเดิมทุกไบต์และเปิดกลับสำเร็จ

ไฟล์ 1.3.0 อยู่ในเครื่อง รอบนี้ยังไม่ได้เผยแพร่ Release และไม่ได้รันตัวติดตั้งจริงในบัญชีที่มี 1.2.4 ติดตั้งอยู่ การทดสอบอัปเดตจากแอป Release รุ่นก่อนหน้าจะเริ่มได้เมื่อ 1.3.0 มีรุ่นถัดไปบน GitHub Releases

## 1.3.1 NZN-Frame

ทดสอบบน Windows 11 Pro x64 (build 26300) ด้วย Node.js 26.13.1 และ Rust 1.100.1 คำสั่ง `npm ci`, `npm run build`, `cargo check --manifest-path src-tauri/Cargo.toml`, `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` และ `cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings` ผ่าน

`cargo test --locked --release --manifest-path src-tauri/Cargo.toml` ผ่าน 4 tests รวมการเลือกแพ็กเกจและการคืน EXE เดิมของ Portable เมื่อเปิดรุ่นใหม่ไม่ได้

บิลด์ NSIS ได้ `NZN-Frame_1.3.1_x64-setup.exe` สคริปต์แพ็ก Windows สร้าง Installer, Portable ZIP และ `SHA256SUMS.txt` ใน `.test-output/releases/v1.3.1/` และตรวจว่า SHA-256 ของ EXE ใน ZIP ตรงกับ EXE ที่บิลด์

รัน Windows smoke test จาก `.test-output/releases/v1.3.1/verification/NZN Photo Studio.exe` ผ่าน ตรวจชื่อ NZN-Frame ในหัวแอปและ document title เลขรุ่น v1.3.1 และการเปิดแอปซ้ำพร้อม Preset ที่บันทึกไว้ ผลอยู่ที่ `.test-output/windows-oFMzI0/results.json`

รอบนี้ยังไม่ได้รัน Installer หรือทดสอบอัปเดตผ่าน GitHub Releases
