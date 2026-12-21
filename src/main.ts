import { Channel, invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open } from "@tauri-apps/plugin-dialog";
import { byId, icon } from "./layout";
import { defaultFrame, exifKeys, templates, type Frame, type Photo, type Preset, type Progress, type Report, type RGB, type Template } from "./model";
import "./tokens.css";
import "./studio.css";

const photos = new Map<number, Photo>();
const selected = new Set<number>();
const queued = new Set<string>();
let focused: number | undefined;
let frame = defaultFrame();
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

function setCount() {
  byId("photo-count").textContent = String(photos.size);
  byId("selection-count").textContent = `${selected.size} selected`;
  const all = photos.size > 0 && selected.size === photos.size;
  button("select-all").textContent = all ? "Clear selection" : "Select all";
  button("select-all").disabled = photos.size === 0;
  button("export").disabled = selected.size === 0 || exporting;
  byId("export-count").hidden = selected.size === 0;
  byId("export-count").textContent = String(selected.size);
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
  if (!currentPhoto()) return;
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
    const bytes = await invoke<ArrayBuffer>("render_preview", { id: photo.id, frame, text: photo.edited ?? null });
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
  for (const key of ["border", "size"] as const) {
    input(key).value = String(frame[key]);
    byId(`${key}-value`).textContent = `${frame[key]}%`;
  }
  for (const key of ["background", "foreground"] as const) input(key).value = toHex(frame[key]);
  for (const key of ["font", "position"] as const) select(key).value = frame[key];
  input("caption").value = frame.caption;
  for (const key of exifKeys) input(`show-${key}`).checked = frame.visible[key];
  for (const element of document.querySelectorAll<HTMLButtonElement>("[data-align]")) {
    element.setAttribute("aria-pressed", String(frame.align === element.dataset.align));
  }
  for (const element of document.querySelectorAll<HTMLButtonElement>("[data-template]")) {
    element.setAttribute("aria-pressed", String(frame.template === element.dataset.template));
  }
  byId("preview-template").textContent = templates[frame.template].label;
  schedulePreview();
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
  const items = [...selected].map(id => ({ id, text: photos.get(id)?.edited ?? null }));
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
    updateExport({ completed: 0, total: items.length, filename: "" });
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
    const { border, background, foreground } = templates[template];
    frame = { ...frame, template, border, background, foreground };
    syncFrame();
  });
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
select("position").addEventListener("change", () => {
  frame.position = select("position").value as Frame["position"];
  schedulePreview();
});
input("caption").addEventListener("input", () => {
  frame.caption = input("caption").value;
  schedulePreview();
});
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
  byId("export-summary").textContent = `${selected.size} selected · ${templates[frame.template].label}`;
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
  void getCurrentWebview().onDragDropEvent(({ payload }) => {
    byId("drop-overlay").hidden = payload.type !== "enter" && payload.type !== "over";
    if (payload.type === "drop") void importFiles(payload.paths);
  }).catch(error => status(errorText(error), true));
  void invoke<Preset[]>("list_presets").then(items => listPresets(items)).catch(error => status(errorText(error), true));
} else {
  status("Open in the desktop app to import photos");
}
