import { Channel, invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open } from "@tauri-apps/plugin-dialog";
import { byId, icon } from "./layout";
import { initUpdater } from "./updater";
import { defaultFrame, exifKeys, templates, type Frame, type LogoChoice, type Photo, type Preset, type Progress, type Report, type RGB, type Template, type TemplateCategory } from "./model";
import "./tokens.css";
import "./studio.css";

const photos = new Map<number, Photo>();
const selected = new Set<number>();
const queued = new Set<string>();
let focused: number | undefined;
let frame = defaultFrame();
let category: TemplateCategory = "Frames";
let importing = false;
let choosingImport = false;
let importingCount = 0;
let exporting = false;
let cancelRequested = false;
let presets: Preset[] = [];
let issues: string[] = [];
const native = Boolean(isTauri());

const button = (id: string) => byId<HTMLButtonElement>(id);
const input = (id: string) => byId<HTMLInputElement>(id);
const select = (id: string) => byId<HTMLSelectElement>(id);
const dialog = (id: string) => byId<HTMLDialogElement>(id);
const stage = byId("stage");
const previewImage = byId<HTMLImageElement>("preview-image");
const progress = byId<HTMLProgressElement>("progress");

function status(message: string, issue = false) {
  byId("status").textContent = message;
  byId("status-dot").classList.toggle("warning", issue);
}

function showIssues(messages: string[]) {
  issues = messages;
  button("issues").hidden = messages.length === 0;
}

function errorText(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

function currentPhoto() {
  return focused === undefined ? undefined : photos.get(focused);
}

function selectedIds() {
  return [...photos.keys()].filter(id => selected.has(id));
}

function groupSize() {
  return templates[frame.template].group ?? 1;
}

function previewGroup(photo: Photo) {
  const size = groupSize();
  const selection = selectedIds();
  if (size === 1 || selection.length === 0) return [photo.id];
  const index = selection.indexOf(photo.id);
  const start = Math.floor(Math.max(0, index) / size) * size;
  return selection.slice(start, start + size);
}

function setCount() {
  byId("photo-count").textContent = String(photos.size);
  byId("selection-count").textContent = `${selected.size} selected`;
  const all = photos.size > 0 && selected.size === photos.size;
  button("select-all").textContent = all ? "Clear selection" : "Select all";
  button("select-all").disabled = photos.size === 0;
  button("export").disabled = selected.size === 0 || exporting;
  byId("export-count").hidden = selected.size === 0;
  byId("export-count").textContent = String(Math.ceil(selected.size / groupSize()));
  if (groupSize() > 1) schedulePreview();
}

function addRow(photo: Photo) {
  const existing = document.getElementById(`photo-${photo.id}`);
  if (existing) {
    existing.querySelector("img")!.src = photo.thumbnail;
    existing.querySelector(".row-dimensions")!.textContent = `${photo.width} × ${photo.height}`;
    return;
  }
  const row = document.createElement("li");
  row.id = `photo-${photo.id}`;
  row.className = "photo-row";
  const pick = document.createElement("button");
  pick.type = "button";
  pick.className = "photo-pick";
  const image = document.createElement("img");
  image.src = photo.thumbnail;
  image.alt = "";
  image.loading = "lazy";
  const info = document.createElement("span");
  const name = document.createElement("strong");
  name.textContent = photo.name;
  name.title = photo.name;
  const dimensions = document.createElement("small");
  dimensions.className = "row-dimensions";
  dimensions.textContent = `${photo.width} × ${photo.height}`;
  info.append(name, dimensions);
  pick.append(image, info);
  pick.addEventListener("click", () => focusPhoto(photo.id));
  const box = document.createElement("input");
  box.type = "checkbox";
  box.checked = selected.has(photo.id);
  box.setAttribute("aria-label", `Select ${photo.name} for export`);
  box.addEventListener("change", () => {
    if (box.checked) selected.add(photo.id);
    else selected.delete(photo.id);
    setCount();
  });
  row.append(pick, box);
  byId("photos").append(row);
  byId("gallery-empty").hidden = true;
}

function focusPhoto(id: number) {
  if (focused !== undefined) {
    byId(`photo-${focused}`).classList.remove("current");
    byId(`photo-${focused}`).querySelector("button")!.removeAttribute("aria-current");
  }
  focused = id;
  byId(`photo-${id}`).classList.add("current");
  byId(`photo-${id}`).querySelector("button")!.setAttribute("aria-current", "true");
  const photo = photos.get(id)!;
  byId("photo-title").textContent = photo.name;
  byId("photo-resolution").textContent = `${photo.width.toLocaleString()} × ${photo.height.toLocaleString()} px`;
  previewImage.hidden = true;
  byId("welcome").hidden = true;
  byId("preview-error").hidden = true;
  syncExif();
  schedulePreview();
}

async function importFiles(paths: string[]) {
  for (const path of paths) queued.add(path);
  if (importing || queued.size === 0) return;
  importing = true;
  const failures: string[] = [];
  importingCount = 0;
  while (queued.size > 0) {
    const path = queued.values().next().value!;
    queued.delete(path);
    if (!exporting) status(`Importing photos · ${importingCount + 1}`);
    try {
      const photo = await invoke<Photo>("import_photo", { path });
      const previous = photos.get(photo.id);
      photo.edited = previous?.edited;
      photos.set(photo.id, photo);
      if (!previous) selected.add(photo.id);
      addRow(photo);
      if (focused === undefined || focused === photo.id) focusPhoto(photo.id);
      importingCount++;
      setCount();
    } catch (error) {
      failures.push(`${path.split(/[\\/]/).pop()} — ${errorText(error)}`);
    }
  }
  importing = false;
  if (!exporting) {
    status(`Imported ${importingCount} · ${failures.length} skipped`, failures.length > 0);
    showIssues(failures);
  } else if (failures.length > 0) {
    showIssues([...issues, ...failures]);
  }
}

async function choosePhotos() {
  if (choosingImport) return;
  choosingImport = true;
  try {
    const paths = await open({
      title: "Import photos", multiple: true,
      filters: [{ name: "JPEG and PNG photos", extensions: ["jpg", "jpeg", "png"] }],
    });
    if (paths) void importFiles(Array.isArray(paths) ? paths : [paths]);
  } catch (error) {
    status(errorText(error), true);
  } finally {
    choosingImport = false;
  }
}

let previewUrl: string | undefined;
let revision = 0;
let drawn = 0;
let previewTimer: number | undefined;
let rendering = false;

function schedulePreview() {
  const photo = currentPhoto();
  if (!photo) return;
  const ids = previewGroup(photo);
  const first = photos.get(ids[0])!;
  byId("photo-title").textContent = groupSize() > 1 ? `${ids.length} photo${ids.length === 1 ? "" : "s"} · ${first.name}` : photo.name;
  byId("photo-resolution").textContent = groupSize() > 1
    ? `Group starts with ${first.name}`
    : `${photo.width.toLocaleString()} × ${photo.height.toLocaleString()} px`;
  revision++;
  stage.setAttribute("aria-busy", "true");
  clearTimeout(previewTimer);
  previewTimer = window.setTimeout(() => void paintPreview(), 100);
}

async function paintPreview() {
  const photo = currentPhoto();
  if (!photo || rendering || revision === drawn) return;
  const version = revision;
  rendering = true;
  try {
    const [id, ...companions] = previewGroup(photo);
    const bytes = await invoke<ArrayBuffer>("render_preview", { id, companions, frame, text: photos.get(id)?.edited ?? null });
    if (version !== revision) return;
    const next = URL.createObjectURL(new Blob([bytes], { type: "image/jpeg" }));
    if (previewUrl) URL.revokeObjectURL(previewUrl);
    previewUrl = next;
    previewImage.src = next;
    previewImage.hidden = false;
    byId("preview-error").hidden = true;
  } catch (error) {
    if (version !== revision) return;
    previewImage.hidden = true;
    byId("preview-error").textContent = errorText(error);
    byId("preview-error").hidden = false;
  } finally {
    drawn = version;
    rendering = false;
    if (version === revision) stage.setAttribute("aria-busy", "false");
    else void paintPreview();
  }
}

function toHex(rgb: RGB) {
  return "#" + rgb.map(value => value.toString(16).padStart(2, "0")).join("");
}

function fromHex(color: string): RGB {
  return [1, 3, 5].map(index => parseInt(color.slice(index, index + 2), 16)) as RGB;
}

function syncExif() {
  const photo = currentPhoto();
  for (const key of exifKeys) {
    const element = input(`exif-${key}`);
    element.disabled = !photo;
    element.value = photo?.edited?.[key] ?? photo?.exif[key] ?? "";
  }
  button("reset-exif").disabled = !photo?.edited;
}

function syncFrame() {
  const template = templates[frame.template];
  for (const key of ["border", "size"] as const) {
    input(key).value = String(frame[key]);
    byId(`${key}-value`).textContent = `${frame[key]}%`;
  }
  for (const key of ["background", "foreground"] as const) input(key).value = toHex(frame[key]);
  for (const key of ["font", "position"] as const) select(key).value = frame[key];
  for (const key of ["caption", "title", "credit", "location"] as const) input(key).value = frame[key];
  byId("layout-text").hidden = !template.layout || ["polaroid"].includes(frame.template);
  byId("logo-control").hidden = !template.logo;
  syncLogo();
  const sidePanel = ["fieldNotes", "editorial"].includes(frame.template);
  select("position").options[0].textContent = sidePanel ? "Right" : "Bottom";
  select("position").options[1].textContent = sidePanel ? "Left" : "Top";
  const hint = byId("layout-hint");
  hint.hidden = !template.group;
  hint.textContent = template.group ? `Select photos in the Gallery. Every ${template.group} photos are exported as one collage, in Gallery order.` : "";
  for (const key of exifKeys) input(`show-${key}`).checked = frame.visible[key];
  for (const element of document.querySelectorAll<HTMLButtonElement>("[data-align]")) {
    element.setAttribute("aria-pressed", String(frame.align === element.dataset.align));
  }
  for (const element of document.querySelectorAll<HTMLButtonElement>("[data-template]")) {
    element.setAttribute("aria-pressed", String(frame.template === element.dataset.template));
  }
  showCategory(template.category);
  byId("preview-template").textContent = template.label;
  setCount();
  schedulePreview();
}

function syncLogo() {
  select("logo-choice").value = frame.logoChoice;
  const thumbnail = byId<HTMLImageElement>("custom-logo-preview");
  const custom = frame.logoChoice === "custom" ? frame.logo : null;
  thumbnail.hidden = !custom;
  if (custom) thumbnail.src = `data:image/png;base64,${custom}`;
  else thumbnail.removeAttribute("src");
}

async function chooseLogo() {
  if (button("import-logo").disabled) return;
  button("import-logo").disabled = true;
  try {
    const path = await open({ title: "Choose logo file", filters: [{ name: "PNG or JPEG logo", extensions: ["png", "jpg", "jpeg"] }] });
    if (typeof path !== "string") return;
    frame.logo = await invoke<string>("import_logo", { path });
    frame.logoChoice = "custom";
    syncLogo();
    schedulePreview();
  } catch (error) {
    status(errorText(error), true);
  } finally {
    button("import-logo").disabled = false;
  }
}

function showCategory(next: TemplateCategory) {
  category = next;
  for (const button of document.querySelectorAll<HTMLButtonElement>("[data-category]")) {
    button.setAttribute("aria-pressed", String(button.dataset.category === category));
  }
  for (const button of document.querySelectorAll<HTMLButtonElement>("[data-template]")) {
    button.hidden = templates[button.dataset.template as Template].category !== category;
  }
}

function listPresets(items: Preset[], chosen = "") {
  presets = items;
  select("presets").replaceChildren(new Option("Choose preset", ""), ...items.map(preset => new Option(preset.name, preset.name)));
  select("presets").value = chosen;
  if (select("presets").selectedIndex < 0) select("presets").selectedIndex = 0;
  syncPresetActions();
}

function syncPresetActions() {
  const hasPreset = select("presets").value !== "";
  button("load-preset").disabled = !hasPreset;
  button("remove-preset").disabled = !hasPreset;
}

async function managePreset(command: "save_preset" | "remove_preset", name: string) {
  const form = byId<HTMLFormElement>("preset-form");
  const submit = form.querySelector("button")!;
  submit.disabled = true;
  button("remove-preset").disabled = true;
  try {
    const entries = await invoke<Preset[]>(command, { name, frame });
    listPresets(entries, command === "save_preset" ? name.trim() : "");
    if (command === "save_preset") form.reset();
    if (!exporting) status(command === "save_preset" ? "Preset saved" : "Preset deleted");
  } catch (error) {
    if (!exporting) status(errorText(error), true);
  } finally {
    submit.disabled = false;
    syncPresetActions();
  }
}

function updateExport({ completed, total, filename }: Progress) {
  progress.max = total;
  progress.value = completed;
  byId("progress-count").textContent = `${completed} / ${total}`;
  if (!cancelRequested) {
    button("cancel").disabled = false;
    status(filename ? `Exporting ${filename}` : "Starting export");
  }
}

async function exportPhotos(event: SubmitEvent) {
  event.preventDefault();
  if (exporting || selected.size === 0) return;
  const items = selectedIds().map(id => ({ id, text: photos.get(id)?.edited ?? null }));
  const total = Math.ceil(items.length / groupSize());
  const edge = select("resolution").value;
  const output = {
    format: select("format").value, quality: input("quality").valueAsNumber,
    maxEdge: edge === "custom" ? input("edge").valueAsNumber : edge ? Number(edge) : null,
  };
  const snapshot = structuredClone(frame);
  button("choose-folder").disabled = true;
  try {
    const directory = await open({ directory: true, title: "Choose export folder" });
    if (typeof directory !== "string") return;
    dialog("export-dialog").close();
    exporting = true;
    cancelRequested = false;
    showIssues([]);
    setCount();
    progress.hidden = false;
    byId("progress-count").hidden = false;
    byId("local-label").hidden = true;
    button("cancel").hidden = false;
    updateExport({ completed: 0, total, filename: "" });
    button("cancel").disabled = true;
    const channel = new Channel<Progress>(updateExport);
    const report = await invoke<Report>("export_batch", { items, frame: snapshot, output, directory, progress: channel });
    status(`${report.cancelled ? "Cancelled · " : ""}${report.written} exported · ${report.failures.length} failed`, report.failures.length > 0);
    showIssues([...issues, ...report.failures.map(failure => `${failure.name} — ${failure.error}`)]);
  } catch (error) {
    status(errorText(error), true);
  } finally {
    exporting = false;
    setCount();
    button("choose-folder").disabled = false;
    button("cancel").hidden = true;
    progress.hidden = true;
    byId("progress-count").hidden = true;
    byId("local-label").hidden = false;
  }
}

const systemTheme = matchMedia("(prefers-color-scheme: dark)");
function applyTheme(theme: "light" | "dark") {
  document.documentElement.dataset.theme = theme;
  button("theme").innerHTML = icon(theme === "dark" ? "sun" : "moon");
  const title = theme === "dark" ? "Switch to light mode" : "Switch to dark mode";
  button("theme").title = title;
  button("theme").setAttribute("aria-label", title);
}

const storedTheme = localStorage.getItem("nzn-theme");
applyTheme(storedTheme === "dark" || storedTheme === "light" ? storedTheme : systemTheme.matches ? "dark" : "light");
systemTheme.addEventListener("change", event => {
  if (!localStorage.getItem("nzn-theme")) applyTheme(event.matches ? "dark" : "light");
});
button("theme").addEventListener("click", () => {
  const next = document.documentElement.dataset.theme === "dark" ? "light" : "dark";
  localStorage.setItem("nzn-theme", next);
  applyTheme(next);
});

for (const id of ["import", "gallery-import", "start-import"]) {
  button(id).disabled = !native;
  button(id).addEventListener("click", () => void choosePhotos());
}
button("select-all").addEventListener("click", () => {
  const mark = selected.size !== photos.size;
  selected.clear();
  for (const id of photos.keys()) {
    if (mark) selected.add(id);
    byId(`photo-${id}`).querySelector("input")!.checked = mark;
  }
  setCount();
});
for (const element of document.querySelectorAll<HTMLButtonElement>("[data-template]")) {
  element.addEventListener("click", () => {
    const template = element.dataset.template as Template;
    const { border, background, foreground, size, font, align, position } = templates[template];
    const defaults = ["white", "black", "polaroid", "custom"].includes(template) ? frame : defaultFrame();
    frame = { ...frame, template, border, background, foreground, size: size ?? defaults.size, font: font ?? defaults.font, position: position ?? defaults.position, align: align ?? defaults.align };
    syncFrame();
  });
}
for (const element of document.querySelectorAll<HTMLButtonElement>("[data-category]")) {
  element.addEventListener("click", () => showCategory(element.dataset.category as TemplateCategory));
}
for (const element of document.querySelectorAll<HTMLButtonElement>("[data-align]")) {
  element.addEventListener("click", () => {
    frame.align = element.dataset.align as Frame["align"];
    syncFrame();
  });
}
for (const key of ["border", "size"] as const) input(key).addEventListener("input", () => {
  frame[key] = input(key).valueAsNumber;
  byId(`${key}-value`).textContent = `${frame[key]}%`;
  schedulePreview();
});
for (const key of ["background", "foreground"] as const) input(key).addEventListener("input", () => {
  frame[key] = fromHex(input(key).value);
  schedulePreview();
});
select("font").addEventListener("change", () => {
  frame.font = select("font").value as Frame["font"];
  schedulePreview();
});
select("logo-choice").addEventListener("change", () => {
  frame.logoChoice = select("logo-choice").value as LogoChoice;
  syncLogo();
  schedulePreview();
});
button("import-logo").disabled = !native;
button("import-logo").addEventListener("click", () => void chooseLogo());
select("position").addEventListener("change", () => {
  frame.position = select("position").value as Frame["position"];
  schedulePreview();
});
for (const key of ["caption", "title", "credit", "location"] as const) {
  input(key).addEventListener("input", () => {
    frame[key] = input(key).value;
    schedulePreview();
  });
}
for (const key of exifKeys) {
  input(`show-${key}`).addEventListener("change", event => {
    frame.visible[key] = (event.target as HTMLInputElement).checked;
    schedulePreview();
  });
  input(`exif-${key}`).addEventListener("input", event => {
    const photo = currentPhoto();
    if (!photo) return;
    photo.edited ??= { ...photo.exif };
    photo.edited[key] = (event.target as HTMLInputElement).value;
    button("reset-exif").disabled = false;
    schedulePreview();
  });
}
button("reset-exif").addEventListener("click", () => {
  const photo = currentPhoto();
  if (photo) delete photo.edited;
  syncExif();
  schedulePreview();
});

byId("preset-form").addEventListener("submit", event => {
  event.preventDefault();
  void managePreset("save_preset", input("preset-name").value);
});
select("presets").addEventListener("change", syncPresetActions);
button("load-preset").addEventListener("click", () => {
  const preset = presets.find(entry => entry.name === select("presets").value);
  if (preset) {
    frame = structuredClone(preset.frame);
    syncFrame();
    if (!exporting) status(`Applied ${preset.name}`);
  }
});
button("remove-preset").addEventListener("click", () => void managePreset("remove_preset", select("presets").value));

button("export").addEventListener("click", () => {
  const label = templates[frame.template].label;
  byId("export-summary").textContent = groupSize() === 1
    ? `${selected.size} selected · ${label}`
    : `${selected.size} photos → ${Math.ceil(selected.size / groupSize())} collage files · ${label}`;
  dialog("export-dialog").showModal();
});
button("cancel").addEventListener("click", () => {
  cancelRequested = true;
  button("cancel").disabled = true;
  status("Cancelling export…");
  void invoke("cancel_export").catch(error => {
    status(errorText(error), true);
    cancelRequested = false;
    if (exporting) button("cancel").disabled = false;
  });
});
byId<HTMLFormElement>("export-form").addEventListener("submit", event => void exportPhotos(event));
select("format").addEventListener("change", () => {
  byId("quality-control").hidden = select("format").value === "png";
});
select("resolution").addEventListener("change", () => {
  const fixed = select("resolution").value !== "custom";
  byId("custom-edge").hidden = fixed;
  input("edge").disabled = fixed;
});
input("edge").disabled = true;
input("quality").addEventListener("input", () => {
  byId("quality-value").textContent = `${input("quality").value}%`;
});
button("issues").addEventListener("click", () => {
  const items = issues.map(issue => {
    const li = document.createElement("li");
    li.textContent = issue;
    return li;
  });
  byId("issue-list").replaceChildren(...items);
  dialog("issues-dialog").showModal();
});
for (const close of document.querySelectorAll<HTMLButtonElement>(".dialog-close")) {
  close.addEventListener("click", () => close.closest("dialog")?.close());
}

syncFrame();
if (native) {
  void initUpdater(status).catch(error => status(errorText(error), true));
  void getCurrentWebview().onDragDropEvent(({ payload }) => {
    byId("drop-overlay").hidden = payload.type !== "enter" && payload.type !== "over";
    if (payload.type === "drop") void importFiles(payload.paths);
  }).catch(error => status(errorText(error), true));
  void invoke<Preset[]>("list_presets").then(items => listPresets(items)).catch(error => status(errorText(error), true));
} else {
  status("Open in the desktop app to import photos");
}
