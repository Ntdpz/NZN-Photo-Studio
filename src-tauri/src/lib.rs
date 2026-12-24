mod export;
mod frame;
mod layouts;
mod logos;
mod model;
mod photos;
mod presets;
mod updater;

use export::{Failure, Item, Progress, Report};
use model::{ExifText, Frame, Output};
use photos::{Imported, Photo};
use presets::Preset;
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
};
use tauri::{
    AppHandle, Manager, State,
    ipc::{Channel, Response},
};

#[derive(Default)]
struct Studio {
    photos: Mutex<Vec<Photo>>,
    pixels: Mutex<Option<(u32, image::RgbaImage)>>,
    export: Mutex<Option<Arc<AtomicBool>>>,
    updating: Mutex<bool>,
    presets: Mutex<()>,
}

#[derive(Clone, Default)]
struct Shared(Arc<Studio>);

type CommandResult<T> = Result<T, String>;

fn lock<T>(mutex: &Mutex<T>) -> CommandResult<MutexGuard<'_, T>> {
    mutex
        .lock()
        .map_err(|_| "Studio state is unavailable. Restart the app.".into())
}

async fn worker<T: Send + 'static>(
    run: impl FnOnce() -> CommandResult<T> + Send + 'static,
) -> CommandResult<T> {
    tauri::async_runtime::spawn_blocking(run)
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn import_photo(path: PathBuf, studio: State<'_, Shared>) -> CommandResult<Imported> {
    let studio = Arc::clone(&studio.0);
    worker(move || {
        let path = path.canonicalize().map_err(|error| error.to_string())?;
        let mut cache = lock(&studio.pixels)?;
        let (photo, mut imported) = photos::inspect(path)?;
        let mut gallery = lock(&studio.photos)?;
        if let Some(index) = gallery.iter().position(|entry| entry.path == photo.path) {
            gallery[index] = photo;
            imported.id = index as u32;
            if cache.as_ref().map(|(id, _)| *id) == Some(imported.id) {
                *cache = None;
            }
        } else {
            imported.id = gallery.len() as u32;
            gallery.push(photo);
        }
        Ok(imported)
    })
    .await
}

#[tauri::command]
async fn import_logo(path: PathBuf, studio: State<'_, Shared>) -> CommandResult<String> {
    let studio = Arc::clone(&studio.0);
    worker(move || {
        let _pixels = lock(&studio.pixels)?;
        logos::import(&path)
    })
    .await
}

#[tauri::command]
async fn render_preview(
    id: u32,
    frame: Frame,
    text: Option<ExifText>,
    companions: Option<Vec<u32>>,
    studio: State<'_, Shared>,
) -> CommandResult<Response> {
    let studio = Arc::clone(&studio.0);
    worker(move || {
        let members = {
            let gallery = lock(&studio.photos)?;
            std::iter::once(id)
                .chain(companions.unwrap_or_default())
                .take(frame.template.group_size())
                .map(|id| {
                    gallery
                        .get(id as usize)
                        .cloned()
                        .ok_or("Photo is unavailable.")
                })
                .collect::<Result<Vec<_>, _>>()?
        };
        let photo = &members[0];
        let text = text.as_ref().unwrap_or(&photo.exif);
        let mut cache = lock(&studio.pixels)?;
        if cache.as_ref().map(|(id, _)| *id) != Some(id) {
            *cache = Some((id, photos::preview_pixels(&photo.path)?));
        }
        let (_, pixels) = cache.as_ref().ok_or("Preview is unavailable.")?;
        let canvas = if frame.template.group_size() == 1 {
            frame::render(pixels.clone(), &frame, text, Some(1280))?
        } else {
            let longest = photo.dimensions.0.max(photo.dimensions.1).min(1280);
            layouts::collage(
                photo.dimensions,
                members.len(),
                &frame,
                text,
                Some(longest),
                |index| {
                    if index == 0 {
                        return Ok(image::DynamicImage::ImageRgba8(pixels.clone()));
                    }
                    photos::preview_pixels(&members[index].path)
                        .map(image::DynamicImage::ImageRgba8)
                },
            )?
        };
        let mut bytes = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 88)
            .encode_image(&canvas)
            .map_err(|error| error.to_string())?;
        Ok(Response::new(bytes))
    })
    .await
}

struct RunningExport(Arc<Studio>);

impl Drop for RunningExport {
    fn drop(&mut self) {
        if let Ok(mut job) = self.0.export.lock() {
            *job = None;
        }
    }
}

#[tauri::command]
async fn export_batch(
    items: Vec<Item>,
    frame: Frame,
    output: Output,
    directory: PathBuf,
    progress: Channel<Progress>,
    studio: State<'_, Shared>,
) -> CommandResult<Report> {
    frame.validate()?;
    output.validate()?;
    if items.is_empty() {
        return Err("Select at least one photo.".into());
    }
    let studio = Arc::clone(&studio.0);
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let updating = studio
            .updating
            .try_lock()
            .map_err(|_| "Wait until the update finishes before exporting.")?;
        if *updating {
            return Err("Wait until the update finishes before exporting.".into());
        }
        let mut current = lock(&studio.export)?;
        if current.is_some() {
            return Err("An export is already running.".into());
        }
        *current = Some(Arc::clone(&cancel));
    }
    let running = RunningExport(Arc::clone(&studio));
    worker(move || {
        let _running = running;
        let directory = directory
            .canonicalize()
            .map_err(|error| error.to_string())?;
        if !directory.is_dir() {
            return Err("Select an output folder.".into());
        }
        let mut completed = 0;
        let group_size = frame.template.group_size();
        let total = items.len().div_ceil(group_size);
        let mut report = Report::default();
        let _ = progress.send(Progress {
            completed,
            total,
            filename: String::new(),
        });
        for group in items.chunks(group_size) {
            if cancel.load(Ordering::Acquire) {
                break;
            }
            let photos = {
                let gallery = lock(&studio.photos)?;
                group
                    .iter()
                    .map(|item| {
                        gallery
                            .get(item.id as usize)
                            .cloned()
                            .ok_or("Photo is unavailable.")
                    })
                    .collect::<Result<Vec<_>, _>>()?
            };
            let photo = &photos[0];
            let _ = progress.send(Progress {
                completed,
                total,
                filename: photo.name.clone(),
            });
            let result = {
                let _pixels = lock(&studio.pixels)?;
                export::write_photo(
                    &photos,
                    group[0].text.as_ref().unwrap_or(&photo.exif),
                    &frame,
                    output,
                    &directory,
                    &cancel,
                )
            };
            match result {
                Ok(()) => report.written += 1,
                Err(_) if cancel.load(Ordering::Acquire) => break,
                Err(error) => report.failures.push(Failure {
                    name: photo.name.clone(),
                    error,
                }),
            }
            completed += 1;
            let _ = progress.send(Progress {
                completed,
                total,
                filename: photo.name.clone(),
            });
        }
        report.cancelled = completed < total && cancel.load(Ordering::Acquire);
        Ok(report)
    })
    .await
}

#[tauri::command]
fn cancel_export(studio: State<'_, Shared>) -> CommandResult<()> {
    if let Some(flag) = lock(&studio.0.export)?.as_ref() {
        flag.store(true, Ordering::Release);
    }
    Ok(())
}

fn preset_path(app: &AppHandle) -> CommandResult<PathBuf> {
    Ok(app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?
        .join("presets.json"))
}

#[tauri::command]
async fn list_presets(app: AppHandle, studio: State<'_, Shared>) -> CommandResult<Vec<Preset>> {
    let studio = Arc::clone(&studio.0);
    worker(move || {
        let _store = lock(&studio.presets)?;
        presets::list(&preset_path(&app)?)
    })
    .await
}

#[tauri::command]
async fn save_preset(
    name: String,
    frame: Frame,
    app: AppHandle,
    studio: State<'_, Shared>,
) -> CommandResult<Vec<Preset>> {
    let studio = Arc::clone(&studio.0);
    worker(move || {
        let _store = lock(&studio.presets)?;
        presets::save(&preset_path(&app)?, name, frame)
    })
    .await
}

#[tauri::command]
async fn remove_preset(
    name: String,
    app: AppHandle,
    studio: State<'_, Shared>,
) -> CommandResult<Vec<Preset>> {
    let studio = Arc::clone(&studio.0);
    worker(move || {
        let _store = lock(&studio.presets)?;
        presets::remove(&preset_path(&app)?, &name)
    })
    .await
}

pub fn run() {
    updater::run_helper();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Shared::default())
        .invoke_handler(tauri::generate_handler![
            import_photo,
            import_logo,
            render_preview,
            export_batch,
            cancel_export,
            list_presets,
            save_preset,
            remove_preset,
            updater::update_info,
            updater::check_for_updates,
            updater::install_update,
            updater::update_window_ready
        ])
        .run(tauri::generate_context!())
        .expect("Unable to launch NZN-Frame");
}
