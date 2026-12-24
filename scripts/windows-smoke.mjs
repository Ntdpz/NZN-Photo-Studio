import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFile, writeFile, mkdir, mkdtemp, readdir, copyFile } from "node:fs/promises";
import { basename, join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const exe = resolve(process.argv[2] ?? "src-tauri/target/release/nzn-photo-studio.exe");
const { version } = JSON.parse(await readFile(new URL("../package.json", import.meta.url), "utf8"));
const base = resolve(".test-output");
await mkdir(base, { recursive: true });
const root = await mkdtemp(join(base, "windows-"));
const source = join(root, "input");
const target = join(root, "export");
const stopTarget = join(root, "cancel");
const layoutTarget = join(root, "layouts");
await Promise.all([mkdir(target), mkdir(stopTarget), mkdir(layoutTarget)]);
const ps = (file, args) => ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", file, ...args];
const reference = process.env.NZN_REFERENCE_PHOTO;
const fixtureArgs = reference ? [source, "-ReferencePhoto", resolve(reference)] : [source];
const fixture = spawnSync("powershell.exe", ps("scripts/windows-fixtures.ps1", fixtureArgs), { encoding: "utf8" });
assert.equal(fixture.status, 0, fixture.stderr);

function withExif(jpeg, model = "NZN Test Camera") {
  const ascii = value => Buffer.from(value + "\0", "ascii");
  const numeric = (size, ...values) => {
    const data = Buffer.alloc(size * values.length);
    values.forEach((value, index) => data.writeUIntLE(value, index * size, size));
    return data;
  };
  const tag = (id, kind, count, data) => ({ id, kind, count, data });
  const textTag = (id, string) => tag(id, 2, ascii(string).length, ascii(string));
  const fixtureStaging = model === "NZN Test Camera";
  const first = [textTag(0x10f, "Samsung"), textTag(0x110, model), tag(0x112, 3, 1, numeric(2, fixtureStaging ? 6 : 1))];
  const nextOffset = 8 + 2 + 12 * (first.length + 1) + 4;
  first.push(tag(0x8769, 4, 1, numeric(4, nextOffset)));
  const exif = [
    tag(0x829a, 5, 1, numeric(4, 1, fixtureStaging ? 250 : 322)),
    tag(0x829d, 5, 1, numeric(4, fixtureStaging ? 28 : 24, 10)),
    tag(0x8827, 3, 1, numeric(2, fixtureStaging ? 400 : 50)), textTag(0x9003, "2026:12:18 16:37:42"),
    tag(0x920a, 5, 1, numeric(4, fixtureStaging ? 50 : 69, 1)),
  ];
  if (fixtureStaging) exif.push(textTag(0xa434, "NZN 50mm Prime"));
  const tiff = Buffer.alloc(512);
  tiff.write("II", 0);
  tiff.writeUInt16LE(42, 2);
  tiff.writeUInt32LE(8, 4);
  let payload = nextOffset + 2 + 12 * exif.length + 4;
  for (const [offset, tags] of [[8, first], [nextOffset, exif]]) {
    tiff.writeUInt16LE(tags.length, offset);
    tags.forEach(({ id, kind, count, data }, index) => {
      const entry = offset + 2 + 12 * index;
      tiff.writeUInt16LE(id, entry);
      tiff.writeUInt16LE(kind, entry + 2);
      tiff.writeUInt32LE(count, entry + 4);
      if (data.length <= 4) data.copy(tiff, entry + 8);
      else {
        tiff.writeUInt32LE(payload, entry + 8);
        data.copy(tiff, payload);
        payload += data.length;
      }
    });
  }
  const header = Buffer.from([0xff, 0xe1, 0, 0]);
  header.writeUInt16BE(payload + 8, 2);
  return Buffer.concat([jpeg.subarray(0, 2), header, Buffer.from("Exif\0\0"), tiff.subarray(0, payload), jpeg.subarray(2)]);
}

const landscape = join(source, "Landscape A.jpg");
const rotated = join(source, "Rotated photo.jpg");
const png = join(source, "Transparent.png");
const broken = join(source, "Broken.jpg");
await writeFile(rotated, withExif(await readFile(landscape)));
const copies = Array.from({ length: 6 }, (_, i) => join(source, `Batch ${i + 1}.jpg`));
await Promise.all(copies.map(path => copyFile(landscape, path)));
const originals = [landscape, rotated, png, broken, ...copies];
const digest = async path => createHash("sha256").update(await readFile(path)).digest("hex");
const fingerprints = await Promise.all(originals.map(digest));
const port = Number(process.env.NZN_CDP_PORT ?? 19287);

let app;
let socket;
let sampler;
let samples = [];
let stage = "startup";
let activeEvaluate;
let presetSaved = false;
const consoleErrors = [];
const externalRequests = [];
const presetName = `E2E ${basename(root)}`;

async function wait(check, timeout = 12_000) {
  const end = Date.now() + timeout;
  while (Date.now() < end) {
    const result = await check();
    if (result) return result;
    await sleep(30);
  }
  throw new Error(`Timed out during ${stage}`);
}

async function start() {
  const began = performance.now();
  app = spawn(exe, [], {
    env: {
      ...process.env,
      WEBVIEW2_USER_DATA_FOLDER: join(root, "webview"),
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
    },
    stdio: "ignore",
  });
  const endpoint = await wait(async () => {
    try {
      const response = await fetch(`http://localhost:${port}/json/list`, { signal: AbortSignal.timeout(500) });
      return (await response.json()).find(target => target.type === "page")?.webSocketDebuggerUrl;
    } catch { return null; }
  }, 25_000);
  socket = new WebSocket(endpoint);
  await new Promise((resolve, reject) => { socket.onopen = resolve; socket.onerror = reject; });
  let id = 0;
  const pending = new Map();
  socket.onmessage = ({ data }) => {
    const reply = JSON.parse(data);
    if (reply.method === "Runtime.exceptionThrown") consoleErrors.push(reply.params.exceptionDetails);
    if (reply.method === "Network.requestWillBeSent") {
      const url = new URL(reply.params.request.url);
      if (["http:", "https:"].includes(url.protocol) && !["tauri.localhost", "ipc.localhost", "localhost"].includes(url.hostname)) {
        externalRequests.push(url.href);
      }
    }
    const complete = pending.get(reply.id);
    if (complete) {
      pending.delete(reply.id);
      if (reply.error) complete.reject(new Error(reply.error.message));
      else complete.resolve(reply.result);
    }
  };
  const cdp = (method, params = {}) => new Promise((resolve, reject) => {
    pending.set(++id, { resolve, reject });
    socket.send(JSON.stringify({ id, method, params }));
  });
  const evaluate = async (fn, ...args) => {
    const response = await cdp("Runtime.evaluate", {
      expression: `(${fn.toString()})(...${JSON.stringify(args)})`,
      returnByValue: true,
      awaitPromise: true,
    });
    if (response.exceptionDetails) {
      throw new Error(response.exceptionDetails.exception?.description ?? response.exceptionDetails.text);
    }
    return response.result.value;
  };
  await Promise.all([cdp("Runtime.enable"), cdp("Network.enable")]);
  await wait(() => evaluate(() => document.readyState === "complete" && document.getElementById("import")?.disabled === false));
  assert.deepEqual(await evaluate(() => [document.title, document.querySelector("h1")?.textContent]),
    ["NZN-Frame", "NZN-Frame"]);
  await wait(() => evaluate(expected => {
    const label = document.getElementById("app-version");
    return label && !label.hidden && label.textContent.trim() === expected;
  }, `· v${version}`));
  assert.deepEqual(await evaluate(() => {
    const logo = document.querySelector("img.brand-icon");
    const canvas = document.createElement("canvas");
    canvas.width = logo.naturalWidth;
    canvas.height = logo.naturalHeight;
    const context = canvas.getContext("2d");
    context.drawImage(logo, 0, 0);
    return [canvas.width, context.getImageData(0, 0, 1, 1).data[3]];
  }), [128, 0]);
  activeEvaluate = evaluate;
  return { cdp, evaluate, startupMs: Math.round(performance.now() - began) };
}

function startSampler() {
  samples = [];
  sampler = spawn("powershell.exe", ps("scripts/windows-sample.ps1", [String(app.pid)]), { stdio: ["ignore", "pipe", "inherit"] });
  let line = "";
  sampler.stdout.on("data", chunk => {
    const parts = (line + chunk).split(/\r?\n/);
    line = parts.pop();
    for (const part of parts) if (part.startsWith("{")) samples.push(JSON.parse(part));
  });
}

async function stop() {
  activeEvaluate = undefined;
  socket?.close();
  sampler?.kill();
  if (!app || app.exitCode !== null) return;
  const exit = new Promise(resolve => app.once("exit", resolve));
  app.kill();
  await exit;
}

function findJpegDimensions(data) {
  for (let offset = 2; offset < data.length;) {
    const marker = data[offset + 1];
    if ([0xc0, 0xc1, 0xc2].includes(marker)) {
      return [data.readUInt16BE(offset + 7), data.readUInt16BE(offset + 5)];
    }
    offset += 2 + data.readUInt16BE(offset + 2);
  }
  throw new Error("Missing JPEG frame");
}

function nativeDialog(title, path) {
  return new Promise((resolve, reject) => {
    const automation = spawn("powershell.exe", ps("scripts/windows-dialog.ps1", [title, path, String(app.pid)]), { stdio: ["ignore", "inherit", "inherit"], windowsHide: true });
    automation.on("exit", code => code === 0 ? resolve() : reject(new Error(`Native dialog automation exit ${code}`)));
  });
}

function nativeDrop(paths) {
  return new Promise((resolve, reject) => {
    const encoded = Buffer.from(JSON.stringify(paths)).toString("base64");
    const automation = spawn("powershell.exe", ps("scripts/windows-drop.ps1", ["-AppProcessId", String(app.pid), "-PathsBase64", encoded]), {
      stdio: ["ignore", "inherit", "inherit"], windowsHide: true,
    });
    automation.on("exit", code => code === 0 ? resolve() : reject(new Error(`Native drag automation exit ${code}`)));
  });
}

const read = id => document.getElementById(id)?.textContent;
const click = id => document.getElementById(id).click();
const set = (id, value, event = "input") => {
  const node = document.getElementById(id);
  node.value = value;
  node.dispatchEvent(new Event(event, { bubbles: true }));
};
const pick = name => [...document.querySelectorAll(".photo-pick")].find(row => row.querySelector("strong").textContent === name).click();
const sendDropEvent = paths => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", {
  event: "tauri://drag-drop", payload: { paths, position: { x: 430, y: 300 } },
});

try {
  const first = await start();
  const { cdp, evaluate } = first;
  startSampler();
  await wait(() => samples.length >= 4);
  const idle = samples.slice(-3);
  stage = "native file dialog";
  await evaluate(click, "import");
  try {
    await nativeDialog("Import photos", [rotated, png].map(path => `"${path}"`).join(" "));
  } catch (error) {
    console.error("Studio status:", await evaluate(read, "status"));
    throw error;
  }
  await wait(async () => await evaluate(read, "photo-count") === "2");

  stage = "EXIF, orientation, preview and corrupt file";
  await evaluate(sendDropEvent, [broken]);
  await wait(async () => (await evaluate(read, "status")) === "Imported 0 · 1 skipped");
  await evaluate(pick, basename(rotated));
  await wait(() => evaluate(() => document.getElementById("preview-image").naturalWidth > 0 && !document.getElementById("preview-image").hidden));
  const data = await evaluate(() => ({
    exif: [...document.querySelectorAll(".exif-row input[type=text]")].map(field => field.value),
    dimensions: document.getElementById("photo-resolution").textContent,
    preview: [document.getElementById("preview-image").naturalWidth, document.getElementById("preview-image").naturalHeight],
  }));
  assert.deepEqual(data.exif, ["NZN Test Camera", "NZN 50mm Prime", "50 mm", "f/2.8", "1/250 s", "ISO 400", "Samsung", "2026.12.18 16:37"]);
  assert.match(data.dimensions, /4,000 × 6,000/);
  assert.ok(data.preview[1] > data.preview[0] && Math.max(...data.preview) <= 1280);
  const previous = await evaluate(() => document.getElementById("preview-image").src);
  await evaluate(() => document.querySelector('[data-template="polaroid"]').click());
  await evaluate(set, "caption", "กรุงเทพฯ / Evening light");
  await evaluate(set, "font", "serif", "change");
  await evaluate(set, "position", "top", "change");
  await evaluate(set, "exif-camera", "Custom Camera");
  await evaluate(click, "show-iso");
  await wait(async () => await evaluate(() => document.getElementById("preview-image").src) !== previous);
  await evaluate(click, "reset-exif");
  assert.equal(await evaluate(() => document.getElementById("exif-camera").value), "NZN Test Camera");
  await evaluate(pick, basename(png));
  assert.deepEqual(await evaluate(() => [...document.querySelectorAll(".exif-row input[type=text]")].map(field => field.value)), Array(8).fill(""));
  await evaluate(pick, basename(rotated));

  stage = "presets, gallery selection and themes";
  await evaluate(set, "preset-name", presetName);
  await evaluate(() => document.getElementById("preset-form").requestSubmit());
  await wait(async () => await evaluate(() => document.getElementById("presets").value) === presetName);
  presetSaved = true;
  await evaluate(() => document.querySelector('[data-template="black"]').click());
  assert.equal(await evaluate(read, "preview-template"), "Minimal Black");
  await evaluate(click, "load-preset");
  assert.equal(await evaluate(read, "preview-template"), "Polaroid");
  await evaluate(() => document.querySelector('[data-template="custom"]').click());
  assert.equal(await evaluate(read, "preview-template"), "Custom Frame");
  await evaluate(click, "load-preset");
  await evaluate(click, "select-all");
  assert.equal(await evaluate(read, "selection-count"), "0 selected");
  await evaluate(click, "select-all");
  assert.equal(await evaluate(read, "selection-count"), "2 selected");
  const theme = await evaluate(() => document.documentElement.dataset.theme);
  const themeColors = () => {
    const style = getComputedStyle(document.documentElement);
    return Object.fromEntries(["canvas", "surface", "accent", "on-accent", "accent-soft", "muted"]
      .map(token => [token, style.getPropertyValue(`--${token}`).trim()]));
  };
  const initialColors = await evaluate(themeColors);
  await evaluate(click, "theme");
  assert.notEqual(await evaluate(() => document.documentElement.dataset.theme), theme);
  const otherColors = await evaluate(themeColors);
  assert.notEqual(initialColors.canvas, otherColors.canvas);
  function luminance(hex) {
    const rgb = hex.length === 4 ? hex.slice(1).replace(/./g, "$&$&") : hex.slice(1);
    return rgb.match(/../g).map(value => {
      const channel = parseInt(value, 16) / 255;
      return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
    }).reduce((sum, value, index) => sum + value * [0.2126, 0.7152, 0.0722][index], 0);
  }
  for (const colors of [initialColors, otherColors]) {
    for (const [foreground, background] of [["on-accent", "accent"], ["accent", "accent-soft"], ["muted", "surface"]]) {
      const pair = [luminance(colors[foreground]), luminance(colors[background])];
      assert.ok((Math.max(...pair) + 0.05) / (Math.min(...pair) + 0.05) >= 4.5, `${foreground} / ${background}`);
    }
  }
  await wait(() => evaluate(() => document.getElementById("stage").getAttribute("aria-busy") === "false"));
  const shot = await cdp("Page.captureScreenshot", { format: "png" });
  await writeFile(join(root, "preview.png"), Buffer.from(shot.data, "base64"));

  stage = "full resolution JPEG batch export";
  await evaluate(() => {
    const bar = document.getElementById("progress");
    window.nznSmokeTimeline = [];
    new MutationObserver(() => {
      window.nznSmokeTimeline.push({ at: Date.now(), running: !bar.hidden });
    }).observe(bar, { attributes: true, attributeFilter: ["hidden"] });
  });
  async function openExport(directory, format, longest = null) {
    const sequence = await evaluate(() => window.nznSmokeTimeline.length);
    await evaluate(click, "export");
    await evaluate(set, "format", format, "change");
    await evaluate(set, "resolution", longest === null ? "" : "custom", "change");
    if (longest !== null) await evaluate(set, "edge", String(longest));
    await evaluate(() => document.getElementById("export-form").requestSubmit());
    await nativeDialog("Choose export folder", directory);
    await wait(() => evaluate(offset => window.nznSmokeTimeline.length > offset, sequence));
    return sequence;
  }
  async function waitForWritten(sequence, count) {
    await wait(() => evaluate(offset => window.nznSmokeTimeline.length >= offset + 2, sequence), 45_000);
    assert.equal(await evaluate(read, "status"), `${count} exported · 0 failed`);
    return evaluate(offset => window.nznSmokeTimeline.slice(offset, offset + 2), sequence);
  }
  await waitForWritten(await openExport(target, "jpeg"), 2);
  const full = await readFile(join(target, "Rotated photo-framed.jpg"));
  const fullSize = findJpegDimensions(full);
  assert.ok(fullSize[0] > 4000 && fullSize[1] > 6000);

  stage = "custom edge PNG batch export";
  await waitForWritten(await openExport(target, "png", 721), 2);
  const resized = await readFile(join(target, "Transparent-framed.png"));
  assert.deepEqual([...resized.subarray(0, 8)], [137, 80, 78, 71, 13, 10, 26, 10]);
  assert.equal(Math.max(resized.readUInt32BE(16), resized.readUInt32BE(20)), 721);

  stage = "reference templates and collage";
  await evaluate(set, "title", "City Light / กรุงเทพฯ");
  await evaluate(set, "credit", "OneLine");
  await evaluate(set, "location", "Bangkok");
  const addedTemplates = {
    Frames: ["galleryMat", "softPrint", "glassPrint", "warmPaper", "film"],
    EXIF: ["signature", "splitStrip", "creditStrip", "badgeStrip", "studioPrint", "dateCard", "specCards", "paramHeader", "fieldNotes", "ambient", "overlay", "lowerThird", "insetOverlay", "photoCredit"],
    Covers: ["watermark", "brandOverlay", "centerStamp", "editorial", "verticalTitle", "cornerTitle"],
    Collage: ["triptych", "monoPair", "diptych"],
  };
  async function withUpdatedPreview(action) {
    const prior = await evaluate(() => document.getElementById("preview-image").src);
    await action();
    await wait(() => evaluate(previous => {
      const preview = document.getElementById("preview-image");
      return preview.src !== previous && preview.complete && preview.naturalWidth > 0 && !preview.hidden;
    }, prior));
    assert.equal(await evaluate(() => document.getElementById("preview-error").hidden), true);
  }
  function changeTemplate(category, key) {
    return withUpdatedPreview(() => evaluate((category, key) => {
      document.querySelector(`[data-category="${category}"]`).click();
      const template = document.querySelector(`[data-template="${key}"]`);
      if (template.hidden) throw Error(`Template is hidden: ${key}`);
      template.click();
    }, category, key));
  }
  for (const [category, keys] of Object.entries(addedTemplates)) {
    for (const key of keys) await changeTemplate(category, key);
  }
  await changeTemplate("EXIF", "signature");
  const logoPixels = (color) => {
    const img = document.getElementById("preview-image");
    const canvas = document.createElement("canvas");
    canvas.width = img.naturalWidth;
    canvas.height = img.naturalHeight;
    const ctx = canvas.getContext("2d");
    ctx.drawImage(img, 0, 0);
    const pixels = ctx.getImageData(0, Math.round(canvas.height * 0.945), Math.round(canvas.width * 0.21), Math.floor(canvas.height * 0.05)).data;
    let count = 0;
    for (let index = 0; index < pixels.length; index += 4) {
      const [r, g, b] = pixels.subarray(index, index + 3);
      if (color === "blue" ? b > 100 && r < 65 && g < 95 : r > 155 && g < 85 && b < 90) count++;
    }
    return count;
  };
  assert.ok(await evaluate(logoPixels, "blue") > 50);
  await withUpdatedPreview(() => evaluate(set, "logo-choice", "hidden", "change"));
  assert.equal(await evaluate(logoPixels, "blue"), 0);
  await withUpdatedPreview(() => evaluate(set, "logo-choice", "leica", "change"));
  assert.ok(await evaluate(logoPixels, "red") > 50);
  await withUpdatedPreview(async () => {
    await evaluate(click, "import-logo");
    await nativeDialog("Choose logo file", png);
  });
  assert.equal(await evaluate(() => document.getElementById("logo-choice").value), "custom");
  assert.match(await evaluate(() => document.getElementById("custom-logo-preview").src), /^data:image\/png;base64,/);
  await withUpdatedPreview(() => evaluate(set, "logo-choice", "auto", "change"));
  const signatureShot = await cdp("Page.captureScreenshot", { format: "png" });
  await writeFile(join(root, "signature-preview.png"), Buffer.from(signatureShot.data, "base64"));
  for (const mode of ["light", "dark"]) {
    if (await evaluate(() => document.documentElement.dataset.theme) !== mode) {
      await evaluate(click, "theme");
    }
    const screenshot = await cdp("Page.captureScreenshot", { format: "png" });
    await writeFile(join(root, `theme-${mode}.png`), Buffer.from(screenshot.data, "base64"));
  }
  await waitForWritten(await openExport(layoutTarget, "jpeg"), 2);
  const signatureSize = findJpegDimensions(await readFile(join(layoutTarget, "Rotated photo-framed.jpg")));
  assert.deepEqual(signatureSize, [4000, 6400]);
  await changeTemplate("Collage", "triptych");
  assert.equal(await evaluate(read, "export-count"), "1");
  await waitForWritten(await openExport(layoutTarget, "png", 721), 1);
  const collage = await readFile(join(layoutTarget, "Rotated photo-framed.png"));
  const collageSize = [collage.readUInt32BE(16), collage.readUInt32BE(20)];
  assert.ok(collageSize[1] > collageSize[0] * 2 && collageSize[1] >= 718 && collageSize[1] <= 721);
  await evaluate(click, "load-preset");

  const nativeDrag = process.env.NZN_NATIVE_DROP === "1";
  stage = nativeDrag ? "native multi-file drag and drop" : "Tauri multi-file drop event";
  if (nativeDrag) await nativeDrop(copies);
  else await evaluate(sendDropEvent, copies);
  await wait(async () => await evaluate(read, "photo-count") === "8");
  stage = "batch performance and collision protection";
  const beforeRun = Date.now();
  const [{ at: runningAt }, { at: ended }] = await waitForWritten(await openExport(target, "png"), 8);
  await wait(() => samples.at(-1)?.time > ended);
  const baseline = samples.findLast(sample => sample.time <= runningAt);
  const after = samples.at(-1);
  const jobSamples = samples.filter(sample => sample.time >= runningAt && sample.time <= after.time);
  assert.ok(jobSamples.length > 3);
  assert.ok((await readdir(target)).includes("Transparent-framed-2.png"));
  assert.deepEqual(await readFile(join(target, "Transparent-framed.png")), resized);

  stage = "cancel a running batch";
  await openExport(stopTarget, "png");
  await wait(() => evaluate(() => {
    const cancel = document.getElementById("cancel");
    return !cancel.hidden && !cancel.disabled;
  }));
  const runningTheme = await evaluate(() => document.documentElement.dataset.theme);
  await evaluate(click, "theme");
  assert.notEqual(await evaluate(() => document.documentElement.dataset.theme), runningTheme);
  const cancelStarted = Date.now();
  await evaluate(click, "cancel");
  await wait(async () => (await evaluate(read, "status")).startsWith("Cancelled"), 15_000);
  const cancelMs = Date.now() - cancelStarted;
  const cancelled = await readdir(stopTarget);
  assert.ok(cancelled.length < 8 && cancelled.every(name => !name.endsWith(".tmp")));
  assert.deepEqual(await Promise.all(originals.map(digest)), fingerprints);

  if (reference) {
    stage = "contact sheet on supplied photograph";
    const photo = join(source, "Reference.jpg");
    await writeFile(photo, withExif(await readFile(photo), "Galaxy S25 Ultra"));
    await evaluate(sendDropEvent, [photo]);
    await wait(async () => await evaluate(read, "photo-count") === "9");
    await evaluate(pick, "Reference.jpg");
    const exampleFrames = [
      ["EXIF", "signature", "samsung"], ["EXIF", "splitStrip", "sonyAlpha"], ["EXIF", "creditStrip", "nikon"],
      ["EXIF", "badgeStrip", "sony"], ["Frames", "softPrint", "leica"], ["Frames", "glassPrint", "fujifilm"],
      ["EXIF", "specCards", "canon"], ["Covers", "brandOverlay", "lumix"], ["Covers", "centerStamp", "dji"],
      ["EXIF", "dateCard", "hasselblad"], ["EXIF", "fieldNotes", "fujifilm"], ["Covers", "verticalTitle", "hidden"],
    ];
    await evaluate(set, "title", "Winter Light");
    await evaluate(set, "credit", "OneLine");
    await evaluate(set, "location", "Bangkok");
    await evaluate(set, "caption", "");
    if (!await evaluate(() => document.getElementById("show-iso").checked)) {
      await evaluate(click, "show-iso");
    }
    await evaluate(() => {
      const sheet = document.createElement("canvas");
      sheet.width = 1440;
      sheet.height = 1800;
      const ctx = sheet.getContext("2d");
      ctx.fillStyle = "#f1f0ea";
      ctx.fillRect(0, 0, 1440, 1800);
      ctx.fillStyle = "#263e31";
      ctx.font = "600 30px Georgia";
      ctx.fillText("NZN-Frame", 35, 48);
      window.nznContactSheet = sheet;
    });
    for (const [index, [category, key, logo]] of exampleFrames.entries()) {
      await changeTemplate(category, key);
      await withUpdatedPreview(() => evaluate(set, "logo-choice", logo, "change"));
      await evaluate(index => {
        const ctx = window.nznContactSheet.getContext("2d");
        const img = document.getElementById("preview-image");
        const x = 35 + (index % 3) * 464;
        const y = 74 + Math.floor(index / 3) * 426;
        const scale = Math.min(430 / img.naturalWidth, 386 / img.naturalHeight);
        ctx.fillStyle = "#e0e2d9";
        ctx.fillRect(x, y, 442, 386);
        ctx.drawImage(img, x + (442 - img.naturalWidth * scale) / 2, y + (386 - img.naturalHeight * scale) / 2, img.naturalWidth * scale, img.naturalHeight * scale);
        ctx.fillStyle = "#263e31";
        ctx.font = "600 19px system-ui";
        ctx.fillText(document.getElementById("preview-template").textContent, x, y + 412);
      }, index);
    }
    const sheet = await evaluate(() => window.nznContactSheet.toDataURL("image/png").split(",")[1]);
    await writeFile(join(root, "reference-frames.png"), Buffer.from(sheet, "base64"));
  }

  stage = "preset persistence after relaunch";
  await stop();
  const second = await start();
  await wait(() => second.evaluate(name => [...document.getElementById("presets").options].some(option => option.value === name), presetName));
  await second.evaluate(set, "presets", presetName, "change");
  await second.evaluate(click, "load-preset");
  assert.equal(await second.evaluate(read, "preview-template"), "Polaroid");
  await second.evaluate(click, "remove-preset");
  await wait(() => second.evaluate(() => document.getElementById("status").textContent === "Preset deleted"));
  presetSaved = false;
  assert.deepEqual(consoleErrors, []);
  assert.deepEqual(externalRequests, []);
  const stats = {
    folder: root,
    startupMs: [first.startupMs, second.startupMs],
    idle,
    fullJpegDimensions: fullSize,
    previewDimensions: data.preview,
    nativeDrag,
    templatePreviews: Object.values(addedTemplates).flat().length,
    signatureDimensions: signatureSize,
    collageDimensions: collageSize,
    exportWallMs: ended - runningAt,
    exportPlusDialogMs: ended - beforeRun,
    cpuSeconds: +(after.cpu - baseline.cpu).toFixed(2),
    appCpuSeconds: +(after.appCpu - baseline.appCpu).toFixed(2),
    peakWorkingMiB: Math.max(...jobSamples.map(sample => sample.treeWorkingMiB)),
    peakAppWorkingMiB: Math.max(...jobSamples.map(sample => sample.appWorkingMiB)),
    completedFiles: 8,
    cancelMs,
    cancelledFiles: cancelled.length,
    externalRequests,
  };
  await writeFile(join(root, "results.json"), JSON.stringify(stats, null, 2));
  console.log(JSON.stringify(stats, null, 2));
} catch (error) {
  console.error(`Failed at ${stage} (${root})`, consoleErrors);
  throw error;
} finally {
  if (presetSaved && activeEvaluate) {
    await activeEvaluate(name => window.__TAURI_INTERNALS__.invoke("remove_preset", { name }), presetName)
      .catch(error => console.error("Test preset cleanup:", error.message));
  }
  await stop();
}
