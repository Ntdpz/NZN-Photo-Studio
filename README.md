<div align="center">
  <p><strong>English</strong> · <a href="README.th.md" lang="th">ภาษาไทย</a></p>
  <img src="assets/cover.png" alt="NZN-Frame owl logo beside the app’s Signature Strip preview" width="100%" />
  <br /><br />
  <h1>NZN-Frame</h1>
  <p><b>Offline photo framing, collages, and EXIF captions</b></p>
  <p>
    <a href="https://github.com/Ntdpz/NZN-Photo-Studio/releases/latest"><img src="https://img.shields.io/github/v/release/Ntdpz/NZN-Photo-Studio?style=for-the-badge&amp;label=Version&amp;color=ff6b6b" alt="Latest version" /></a>
    <a href="https://github.com/Ntdpz/NZN-Photo-Studio/releases"><img src="https://img.shields.io/github/downloads/Ntdpz/NZN-Photo-Studio/total?style=for-the-badge&amp;label=Downloads&amp;color=1dd1a1" alt="Total downloads" /></a>
    <img src="https://img.shields.io/badge/Free-MIT_Source-48dbfb?style=for-the-badge" alt="Free to use, project source under the MIT License" />
  </p>
  <br />
  <a href="https://github.com/Ntdpz/NZN-Photo-Studio/releases/latest"><img src="assets/btn-download-nzn.png" height="80" alt="Download the latest version" /></a>
  <p><sub>Windows x64 · <a href="https://github.com/Ntdpz/NZN-Photo-Studio/releases">All releases</a></sub></p>
</div>

---

## Screenshots

<div align="center">
  <a href="docs/images/nzn-frame-v1.3.1-windows.png"><img src="docs/images/nzn-frame-v1.3.1-windows.png" width="240" alt="Dark theme with a Signature Strip preview and Samsung logo" /></a>
  &nbsp;
  <a href="assets/screen-2.png"><img src="assets/screen-2.png" width="240" alt="Light theme with the Signature Strip preview and EXIF templates" /></a>
  &nbsp;
  <a href="assets/screen-3.png"><img src="assets/screen-3.png" width="240" alt="Polaroid preview with frame appearance controls" /></a>
</div>

---

## Features

- **32 templates** cover photo frames, EXIF strips, text covers, and collages. Preview your settings and save them as presets.
- **Editable EXIF captions** display camera and shooting settings alongside a credit. Choose from 10 bundled camera logos, select one from EXIF, or import your own.
- **Batch JPEG and PNG export** runs locally. The app opens source photos read-only and saves rendered copies to a folder you choose.

---

## Download for Windows

Both Windows x64 editions require the Microsoft Edge WebView2 Runtime and store presets in the Windows app data directory. [Windows prerequisites](https://v2.tauri.app/start/prerequisites/#windows)

| Edition | How to start |
| --- | --- |
| Installer | Download and run [`NZN-Photo-Studio-v1.3.1-windows-x64-setup.exe`](https://github.com/Ntdpz/NZN-Photo-Studio/releases/download/v1.3.1/NZN-Photo-Studio-v1.3.1-windows-x64-setup.exe). |
| Portable | Download and extract [`NZN-Photo-Studio-v1.3.1-windows-x64-portable.zip`](https://github.com/Ntdpz/NZN-Photo-Studio/releases/download/v1.3.1/NZN-Photo-Studio-v1.3.1-windows-x64-portable.zip), then run `NZN Photo Studio.exe` from the extracted folder. |

[SHA-256 checksums](https://github.com/Ntdpz/NZN-Photo-Studio/releases/download/v1.3.1/SHA256SUMS.txt) · [Changelog](CHANGELOG.md)

Starting with version 1.3.0, Windows x64 builds show the current version in the header. Use **Check for updates** to compare versions, then **Update & restart** to verify and install the matching GitHub Release package. Portable builds keep a backup until the new app opens. To upgrade from a version earlier than 1.3.0, download and run the newer installer or extract the newer Portable ZIP manually. Windows release filenames and the executable inside the Portable ZIP use the original name for compatibility with the 1.3.0 updater.

## Quick start

1. Click **Import photos** and select JPEG or PNG files. Click a photo in the **Gallery** to preview it, then tick the photos you want to export.
2. In **Frame settings**, choose **EXIF → Signature Strip** for a full-bleed photo with a footer. The footer places the logo at the left, the camera and shooting settings in the middle, and the credit and capture time at the right.
3. Open **Photo text → Camera logo** to use **Auto from EXIF** or select a brand. Fill in **Photographer**, **Location**, or **Caption** as needed.
4. Click **Export**, choose JPEG or PNG and the output size, then click **Choose folder & export**.

Use the sun or moon button in the header to switch between Light and Dark. Frame colors follow the selected template and appearance settings. [Reference-frame map](docs/reference-frames.md)

## Templates and controls

| Category | Templates |
| --- | --- |
| **Frames** | Minimal White, Minimal Black, Polaroid, Custom Frame, Gallery Mat, Soft Print, Glass Print, Warm Paper, Film Negative |
| **EXIF** | Signature Strip, Split Strip, Credit Strip, Badge Strip, Studio Print, Date Card, Exposure Cards, Camera Header, Field Notes, Ambient Print, EXIF Overlay, Lower Third, Inset Overlay, Photo Credit |
| **Covers** | Watermark, Brand Cover, Center Stamp, Editorial, Vertical Title, Corner Title |
| **Collage** | Triptych, Color & Mono, Diptych |

**Appearance** controls the frame width, background and text colors, typeface, text size, and placement. In **Field Notes** and **Editorial**, **Placement** moves the text panel between the left and right edges.

**Photo text** controls which EXIF fields appear. The app reads the camera make and model, lens model, focal length, aperture, shutter speed, ISO, and capture date. Edits to EXIF text apply to the current photo. **Reset text** restores that photo’s imported values. **Title**, **Photographer**, **Location**, and **Caption** are shared across the selected batch and displayed according to the template.

### Camera logos

- **Auto from EXIF** selects a logo using the camera make and model. You can choose Samsung, Sony wordmark, Sony Alpha, Canon, Nikon, Fujifilm, Leica, LUMIX, DJI, or Hasselblad manually.
- **Choose logo file** imports a PNG or JPEG and stores a copy up to 256 pixels on its longest side in saved presets. Transparent PNG logos retain their transparency when composited.
- **Hide logo** turns off the logo. The control appears in templates with a logo position.

See the [logo sources and credits](src-tauri/assets/brands/SOURCES.md).

### Collages

Selected photos are grouped in Gallery order. **Triptych** uses up to three photos per output, while **Color & Mono** and **Diptych** use two. If one photo remains in a two-photo layout, the app fills both slots with it. Color & Mono converts the second slot to grayscale. Collage text uses EXIF from the first photo, and photos may be cropped to fit their slots.

### Presets and export

Name a preset and click **Save preset** to keep the frame settings, shared text, and logo. Select a saved preset and click **Apply** to reuse it. Saving under an existing name updates that preset. Per-photo EXIF edits last for the Gallery session.

| Export option | Behavior |
| --- | --- |
| **JPEG** | Sets output quality from 1 to 100 and recompresses the rendered image. |
| **PNG** | Saves the rendered image as lossless 8-bit RGB. |
| **Full resolution** | A single-photo frame keeps the photo’s pixel dimensions after applying EXIF orientation and adds space for the frame. |
| **Longest edge** | Caps the longest side of the entire output, including the frame. Use a preset or enter 64–20,000 px. |
| **Cancel export** | Stops at a processing checkpoint and keeps files already written. |

Exports use names such as `photo-framed.jpg` or `photo-framed.png`. The app adds a suffix such as `-2` when a name is taken. A collage uses the first photo’s filename. Transparent input PNGs are composited onto the frame background. Exported files omit the source EXIF, GPS data, and ICC color profile.

## Develop and build

The desktop app uses **Tauri 2**, **TypeScript**, **Vite**, **CSS**, and **Rust**. Rust handles JPEG and PNG processing with `image`, camera metadata with `kamadak-exif`, and text shaping and rendering with `rustybuzz` and `ab_glyph`.

Use Node.js 22.12 or later in the 22.x line, or Node.js 24 or later, with npm and Rust/Cargo 1.94 or later. Windows development requires MSVC Build Tools, the Windows SDK, and WebView2. macOS uses Xcode Command Line Tools, while Linux requires distribution-specific build packages including GTK and WebKitGTK. [Tauri prerequisites by platform](https://v2.tauri.app/start/prerequisites/)

```sh
git clone https://github.com/Ntdpz/NZN-Photo-Studio.git
cd NZN-Photo-Studio
npm ci
npm run tauri -- dev
```

The development command starts Vite at `127.0.0.1:1420` and opens the desktop window for testing native file import and export.

| Target | Command to run on that platform |
| --- | --- |
| Windows x64 | `npm run tauri -- build --target x86_64-pc-windows-msvc --bundles nsis -- --locked` |
| macOS | `npm run tauri -- build --bundles dmg -- --locked` |
| Linux | `npm run tauri -- build --bundles appimage,deb -- --locked` |

Build tools fetch dependencies and packaging tools as needed. Release builds bundle the UI, fonts, and logos so the app can open, render, and export images offline. The Windows x64 command places the executable in `src-tauri/target/x86_64-pc-windows-msvc/release/` and the installer in its `bundle/nsis/` subdirectory.

## Project layout and local data

| Path | Purpose |
| --- | --- |
| [`src/`](src/) | UI, Gallery, template controls, design tokens, and Tauri IPC |
| [`src-tauri/src/`](src-tauri/src/) | Image loading, EXIF, rendering, collage assembly, presets, and export |
| [`src-tauri/assets/`](src-tauri/assets/) | Bundled fonts and camera logos |
| [`scripts/`](scripts/) | Windows smoke tests and performance tools |

Preview and export share the same renderer. The app uses a reduced image for preview and reopens the source for export. Rust processes full-resolution inputs one at a time. Import supports up to 80 megapixels and 20,000 pixels per side. [Architecture](ARCHITECTURE.md)

Presets are stored in `presets.json` under the user’s Tauri app data directory. On Windows the path is `%APPDATA%\studio.nzn.photo\presets.json`. The light or dark theme is saved in WebView local storage. The Gallery lasts for the current session.

## Testing

```sh
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --locked --release --manifest-path src-tauri/Cargo.toml -- -D warnings
```

After building the Windows x64 release, run `node scripts/windows-smoke.mjs src-tauri/target/x86_64-pc-windows-msvc/release/nzn-photo-studio.exe`. The script writes results to `.test-output/windows-*/results.json`.

See the [testing guide](docs/testing.md) for the Windows x64 checks, measured results, and coverage.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| The Windows EXE opens without a window | Check that WebView2 Runtime is installed and that the computer supports Windows x64 binaries. |
| Camera settings or capture time are blank | Check the source EXIF or enter values for that photo in **Photo text**. |
| **Auto from EXIF** shows no logo | Check that the template has a logo position and the photo has a recognized camera make. You can also select a brand manually. |
| Export reports that the output is too large | Choose a smaller **Longest edge** so the frame or collage fits within the output limit. |
| The preset file cannot be read | Back up `presets.json` before inspecting it. The app preserves the original file when it cannot read it. |

## Documentation

[Requirements and limits](docs/requirements.md) · [UI design](DESIGN.md) · [Roadmap](ROADMAP.md)

## Contributing

- [Open a bug report](https://github.com/Ntdpz/NZN-Photo-Studio/issues/new) with the app version, operating system, steps to reproduce, and what you expected to happen. For image-specific bugs, include the file format and dimensions and share a sample you have permission to publish.
- [Discuss a feature or larger change](https://github.com/Ntdpz/NZN-Photo-Studio/issues) in an issue so others can weigh in on the proposed behavior.
- To submit a change, fork the repository, create a branch, and open a pull request describing the change and the checks you ran. For UI changes, include screenshots of the affected Light and Dark views when applicable.

Read the [project guidelines](AGENTS.md), [architecture](ARCHITECTURE.md), and [testing guide](docs/testing.md) before submitting a pull request.

## License

The original project source code and documentation are released under the [MIT License](LICENSE). The NZN name and angular owl mark are project branding. The license grants no trademark rights.

Bundled typefaces are distributed under their own SIL Open Font License notices. [Noto Sans Thai](src-tauri/assets/OFL-Sans.txt) · [Noto Serif Thai](src-tauri/assets/OFL-Serif.txt)

Bundled camera logos have separate provenance and terms. [Camera logo sources and notices](src-tauri/assets/brands/SOURCES.md)

---

<div align="center">
  <br />
  <a href="https://github.com/Ntdpz"><img src="assets/signature-nzn.png" height="65" alt="Created by NZN" /></a>
  <p><b>Developed by NZN</b><br />
    <sub><a href="https://github.com/Ntdpz?tab=repositories">More projects by NZN</a> · <a href="LICENSE">MIT License</a></sub>
  </p>
</div>
