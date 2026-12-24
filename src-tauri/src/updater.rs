use super::CommandResult;
use serde::Serialize;

#[cfg(all(windows, target_arch = "x86_64"))]
mod windows;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct AvailableUpdate {
    version: String,
    edition: &'static str,
    filename: String,
}

#[tauri::command]
pub(super) fn update_info() -> (&'static str, bool) {
    (
        env!("CARGO_PKG_VERSION"),
        cfg!(all(windows, target_arch = "x86_64")) && !cfg!(debug_assertions),
    )
}

#[tauri::command]
pub(super) async fn check_for_updates() -> CommandResult<Option<AvailableUpdate>> {
    #[cfg(all(windows, target_arch = "x86_64"))]
    if update_info().1 {
        return super::worker(windows::check).await;
    }
    Err("In-app updates are available in Windows x64 release builds.".into())
}

#[tauri::command]
pub(super) async fn install_update(
    app: tauri::AppHandle,
    studio: tauri::State<'_, super::Shared>,
    version: String,
) -> CommandResult<()> {
    #[cfg(all(windows, target_arch = "x86_64"))]
    if update_info().1 {
        let studio = std::sync::Arc::clone(&studio.0);
        super::worker(move || {
            let mut updating = studio
                .updating
                .try_lock()
                .map_err(|_| "An update is already running.")?;
            if *updating {
                return Err("An update is already running.".into());
            }
            if super::lock(&studio.export)?.is_some() {
                return Err("Finish or cancel the export before updating.".into());
            }
            windows::stage(&version)?;
            *updating = true;
            app.exit(0);
            Ok(())
        })
        .await?;
        return Ok(());
    }
    let _ = (app, studio, version);
    Err("In-app updates are available in Windows x64 release builds.".into())
}

#[tauri::command]
pub(super) fn update_window_ready() -> CommandResult<Option<String>> {
    #[cfg(all(windows, target_arch = "x86_64"))]
    return windows::window_ready();
    #[cfg(not(all(windows, target_arch = "x86_64")))]
    Ok(None)
}

pub(super) fn run_helper() {
    #[cfg(all(windows, target_arch = "x86_64"))]
    windows::run_helper();
}
