import { exifFields, exifKeys, logoChoices, templateCategories, templates } from "./model";
import studioIcon from "../src-tauri/icons/128x128.png";

const marks = {
  plus: '<path d="M12 5v14M5 12h14"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5"/>',
  moon: '<path d="M20.5 14.4a8.7 8.7 0 0 1-11-11 9 9 0 1 0 11 11Z"/>',
  arrow: '<path d="M12 3v12m-4-4 4 4 4-4M4 16v4h16v-4"/>',
  photo: '<rect x="3" y="4" width="18" height="16" rx="2"/><circle cx="9" cy="9" r="1.4"/><path d="m21 16-5-5-6 6-2-2-5 5"/>',
  folder: '<path d="M3 7a2 2 0 0 1 2-2h5l2 2h7a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
  sliders: '<path d="M4 7h16M4 17h16"/><circle cx="9" cy="7" r="2" fill="var(--surface)"/><circle cx="15" cy="17" r="2" fill="var(--surface)"/>',
  chevron: '<path d="m8 10 4 4 4-4"/>',
  close: '<path d="m6 6 12 12M18 6 6 18"/>',
  left: '<path d="M4 6h16M4 10h10M4 14h16M4 18h10"/>',
  center: '<path d="M4 6h16M7 10h10M4 14h16M7 18h10"/>',
  right: '<path d="M4 6h16m-10 4h10M4 14h16m-10 4h10"/>',
  check: '<path d="m5 12 5 5 9-10"/>',
};

export function icon(name: keyof typeof marks) {
  return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${marks[name]}</svg>`;
}

document.body.innerHTML = `
<header class="app-header">
  <div class="identity">
    <img class="brand-icon" src="${studioIcon}" alt="" width="44" height="44">
    <div><h1>NZN-Frame</h1><p>Photo framing &amp; EXIF<span id="app-version" hidden></span></p></div>
  </div>
  <div class="header-actions">
    <button id="check-updates" type="button" hidden>Check for updates</button>
    <button id="theme" type="button" class="icon-button" aria-label="Toggle color theme"></button>
    <button id="import" type="button">${icon("plus")} Import photos</button>
    <button id="export" type="button" class="primary" disabled>${icon("arrow")} Export <span id="export-count" hidden></span></button>
  </div>
</header>
<main class="studio">
  <aside class="gallery panel" aria-labelledby="gallery-title">
    <div class="panel-head">
      <div class="heading-row"><h2 id="gallery-title">Gallery</h2><span id="photo-count" class="count">0</span></div>
      <div class="gallery-tools"><span id="selection-count">0 selected</span><button id="select-all" class="text-button" disabled>Select all</button></div>
    </div>
    <ul id="photos" class="photos" aria-label="Imported photos"></ul>
    <div id="gallery-empty" class="gallery-empty"><span class="small-icon">${icon("photo")}</span><p>No photos yet</p></div>
    <div class="gallery-bottom"><button id="gallery-import" class="drop-button">${icon("plus")} Add photos</button></div>
  </aside>
  <section class="preview panel" aria-labelledby="preview-title">
    <div class="preview-head"><h2 id="preview-title">Preview</h2><span id="photo-title" class="photo-title"></span><span class="fit">Fit to view</span></div>
    <div id="stage" class="stage" aria-busy="false">
      <img id="preview-image" alt="Framed photo preview" hidden>
      <div id="welcome" class="welcome">
        <div class="empty-art"><span class="print-back"></span><span class="print-front"><span>${icon("photo")}</span><i></i></span></div>
        <h3>Start with a photo</h3>
        <p>Drop JPEG or PNG files here to begin.</p>
        <button id="start-import">${icon("folder")} Browse files</button>
      </div>
      <p id="preview-error" class="preview-error" hidden></p>
      <div id="drop-overlay" class="drop-overlay" hidden>${icon("plus")} Drop photos to import</div>
    </div>
    <div class="preview-foot"><span id="photo-resolution">No photo selected</span><span id="preview-template">Minimal White</span></div>
  </section>
  <aside class="settings panel" aria-labelledby="settings-title">
    <div class="panel-head settings-head"><h2 id="settings-title">Frame settings</h2>${icon("sliders")}</div>
    <div class="settings-scroll">
      <section class="settings-group" aria-labelledby="template-title">
        <h3 id="template-title">Template</h3>
        <div class="template-categories segment" aria-label="Template category">
          ${templateCategories.map(category => `<button type="button" data-category="${category}" aria-pressed="${category === "Frames"}">${category}</button>`).join("")}
        </div>
        <div class="templates" aria-label="Frame template">
          ${Object.entries(templates).map(([key, value]) => `<button class="template" data-template="${key}" aria-pressed="${key === "white"}" ${value.category === "Frames" ? "" : "hidden"}><span class="template-sample ${key} ${value.layout ?? ""}" aria-hidden="true"><i></i><b></b><em></em></span><span>${value.label}</span></button>`).join("")}
        </div>
        <p id="layout-hint" class="layout-hint" hidden></p>
      </section>
      <section class="settings-group" aria-labelledby="appearance-title">
        <h3 id="appearance-title">Appearance</h3>
        <label class="range-label" for="border">Frame width <output id="border-value" for="border"></output></label>
        <input id="border" type="range" min="0" max="20" value="4">
        <div class="field-pair">
          <label class="swatch">Background <input id="background" type="color" value="#ffffff"></label>
          <label class="swatch">Text color <input id="foreground" type="color" value="#1f231f"></label>
        </div>
        <div class="field-pair">
          <label>Font<select id="font"><option value="sans">Noto Sans</option><option value="serif">Noto Serif</option></select></label>
          <label>Placement<select id="position"><option value="bottom">Bottom</option><option value="top">Top</option></select></label>
        </div>
        <label class="range-label" for="size">Text size <output id="size-value" for="size"></output></label>
        <input id="size" type="range" min="1" max="8" value="3">
        <div class="alignment"><span>Alignment</span><div class="segment" aria-label="Text alignment">${(["left", "center", "right"] as const).map(value => `<button data-align="${value}" type="button" aria-label="Align ${value}" aria-pressed="${value === "center"}">${icon(value)}</button>`).join("")}</div></div>
      </section>
      <details class="settings-group" open id="photo-text">
        <summary>Photo text ${icon("chevron")}</summary>
        <div id="layout-text" hidden>
          <label>Title<input id="title" type="text" maxlength="160" placeholder="Title or wordmark"></label>
          <div class="field-pair">
            <label>Photographer<input id="credit" type="text" maxlength="160" placeholder="Name"></label>
            <label>Location<input id="location" type="text" maxlength="160" placeholder="Place"></label>
          </div>
        </div>
        <div class="logo-control" id="logo-control" hidden>
          <label>Camera logo<select id="logo-choice">${Object.entries(logoChoices).map(([value, label]) => `<option value="${value}">${label}</option>`).join("")}</select></label>
          <div class="logo-row">
            <button type="button" id="import-logo">${icon("folder")} Choose logo file</button>
            <img id="custom-logo-preview" alt="Custom logo preview" hidden>
          </div>
        </div>
        <label>Caption<input id="caption" type="text" maxlength="160" placeholder="Add a batch caption"></label>
        <div class="exif-head"><span>EXIF fields</span><button id="reset-exif" class="text-button" disabled>Reset text</button></div>
        ${exifKeys.map(key => `<div class="exif-row"><label class="exif-toggle"><input id="show-${key}" type="checkbox" checked> ${exifFields[key]}</label><input id="exif-${key}" type="text" maxlength="160" aria-label="Edit ${exifFields[key]}" placeholder="—" disabled></div>`).join("")}
      </details>
      <details class="settings-group" id="preset-group">
        <summary>Presets ${icon("chevron")}</summary>
        <label>Saved preset<select id="presets"><option value="">Choose preset</option></select></label>
        <div class="preset-actions"><button id="load-preset" disabled>Apply</button><button id="remove-preset" disabled>Delete</button></div>
        <form id="preset-form"><label>Preset name<input id="preset-name" maxlength="64" required placeholder="Name this frame"></label><button type="submit">Save preset</button></form>
      </details>
    </div>
  </aside>
</main>
<footer class="app-footer">
  <div class="footer-status">
    <span id="status-dot" class="status-dot"></span><span id="status" role="status">Ready</span>
    <button id="issues" class="text-button" hidden>View details</button>
  </div>
  <progress id="progress" hidden max="1" value="0" aria-label="Export progress"></progress>
  <span id="progress-count" class="progress-count" hidden></span>
  <button id="cancel" hidden>Cancel export</button>
  <span id="local-label" class="local-label">On-device processing</span>
</footer>
<dialog id="export-dialog" aria-labelledby="export-title">
  <form id="export-form">
    <div class="dialog-head"><div><h2 id="export-title">Export photos</h2><p id="export-summary"></p></div><button type="button" class="icon-button dialog-close" aria-label="Close">${icon("close")}</button></div>
    <div class="field-pair">
      <label>Format<select id="format"><option value="jpeg">JPEG</option><option value="png">PNG · lossless</option></select></label>
      <label>Resolution<select id="resolution"><option value="">Full resolution</option><option value="4096">4096 px longest edge</option><option value="2048">2048 px longest edge</option><option value="1080">1080 px longest edge</option><option value="custom">Custom longest edge</option></select></label>
    </div>
    <label id="custom-edge" hidden>Longest edge (px)<input id="edge" type="number" min="64" max="20000" value="3000"></label>
    <div id="quality-control"><label class="range-label" for="quality">JPEG quality <output id="quality-value" for="quality">94%</output></label><input id="quality" type="range" min="1" max="100" value="94"></div>
    <div class="dialog-actions"><button type="button" class="dialog-close">Back</button><button id="choose-folder" class="primary" type="submit">${icon("folder")} Choose folder & export</button></div>
  </form>
</dialog>
<dialog id="update-dialog" aria-labelledby="update-title">
  <div class="dialog-head"><h2 id="update-title">Update available</h2></div>
  <dl class="update-versions">
    <div><dt>Current version</dt><dd id="update-current"></dd></div>
    <div><dt>New version</dt><dd id="update-next"></dd></div>
  </dl>
  <p id="update-package" class="update-package"></p>
  <p id="update-status" class="update-status" role="status"></p>
  <div class="dialog-actions">
    <button id="update-later" type="button" class="dialog-close" autofocus>Later</button>
    <button id="install-update" type="button" class="primary">Update &amp; restart</button>
  </div>
</dialog>
<dialog id="issues-dialog" aria-labelledby="issues-title">
  <div class="dialog-head"><h2 id="issues-title">Activity details</h2><button type="button" class="icon-button dialog-close" aria-label="Close">${icon("close")}</button></div>
  <ul id="issue-list"></ul>
  <div class="dialog-actions"><button type="button" class="dialog-close">Done</button></div>
</dialog>`;

export function byId<T extends HTMLElement = HTMLElement>(id: string): T {
  const node = document.getElementById(id);
  if (!node) throw new Error(`Missing element: ${id}`);
  return node as T;
}
