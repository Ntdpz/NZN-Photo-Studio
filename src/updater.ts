import { invoke } from "@tauri-apps/api/core";
import { byId } from "./layout";

interface AvailableUpdate {
  version: string;
  edition: string;
  filename: string;
}

export async function initUpdater(status: (message: string, issue?: boolean) => void) {
  const [current, supported] = await invoke<[string, boolean]>("update_info");
  const version = byId("app-version");
  version.textContent = ` · v${current}`;
  version.hidden = false;
  if (!supported) return;

  const check = byId<HTMLButtonElement>("check-updates");
  const install = byId<HTMLButtonElement>("install-update");
  const later = byId<HTMLButtonElement>("update-later");
  const dialog = byId<HTMLDialogElement>("update-dialog");
  const updateStatus = byId("update-status");
  let available: AvailableUpdate | null = null;
  let installing = false;

  check.hidden = false;
  check.addEventListener("click", async () => {
    check.disabled = true;
    check.textContent = "Checking…";
    try {
      available = await invoke<AvailableUpdate | null>("check_for_updates");
      if (available) {
        byId("update-current").textContent = current;
        byId("update-next").textContent = available.version;
        byId("update-package").textContent = `${available.edition} · ${available.filename}`;
        updateStatus.textContent = "";
        dialog.showModal();
      } else {
        status(`NZN-Frame v${current} is up to date.`);
      }
    } catch (error) {
      status(String(error), true);
    } finally {
      check.disabled = false;
      check.textContent = "Check for updates";
    }
  });

  dialog.addEventListener("cancel", event => {
    if (installing) event.preventDefault();
  });
  dialog.addEventListener("close", () => check.focus());
  install.addEventListener("click", async () => {
    if (!available || installing) return;
    installing = true;
    install.disabled = true;
    later.disabled = true;
    updateStatus.textContent = "Downloading and verifying the update…";
    updateStatus.tabIndex = -1;
    updateStatus.focus();
    try {
      await invoke("install_update", { version: available.version });
      updateStatus.textContent = "Restarting…";
    } catch (error) {
      updateStatus.textContent = String(error);
      installing = false;
      install.disabled = false;
      later.disabled = false;
      install.focus();
    }
  });

  requestAnimationFrame(() => requestAnimationFrame(() => {
    void invoke<string | null>("update_window_ready")
      .then(message => { if (message) status(message, true); })
      .catch(error => status(String(error), true));
  }));
}
