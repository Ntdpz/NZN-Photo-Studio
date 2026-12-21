use crate::model::Frame;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub name: String,
    pub frame: Frame,
}

#[derive(Deserialize, Serialize)]
struct Store {
    version: u8,
    presets: Vec<Preset>,
}

pub fn list(path: &Path) -> Result<Vec<Preset>, String> {
    match fs::read(path) {
        Ok(bytes) => {
            let store: Store = serde_json::from_slice(&bytes)
                .map_err(|error| format!("Could not read presets.json: {error}"))?;
            if store.version != 1 {
                return Err("This preset file was created by a different app version.".into());
            }
            Ok(store.presets)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error.to_string()),
    }
}

pub fn save(path: &Path, name: String, frame: Frame) -> Result<Vec<Preset>, String> {
    frame.validate()?;
    let name = name.trim().to_owned();
    if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
        return Err("Enter a preset name of 1–64 characters.".into());
    }
    let mut presets = list(path)?;
    presets.retain(|preset| preset.name != name);
    presets.push(Preset { name, frame });
    persist(path, presets)
}

pub fn remove(path: &Path, name: &str) -> Result<Vec<Preset>, String> {
    let mut presets = list(path)?;
    presets.retain(|preset| preset.name != name);
    persist(path, presets)
}

fn persist(path: &Path, mut presets: Vec<Preset>) -> Result<Vec<Preset>, String> {
    presets.sort_by(|a, b| a.name.cmp(&b.name));
    let store = Store {
        version: 1,
        presets,
    };
    let directory = path.parent().ok_or("Invalid preset folder.")?;
    fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let mut temp = tempfile::NamedTempFile::new_in(directory).map_err(|error| error.to_string())?;
    serde_json::to_writer_pretty(&mut temp, &store).map_err(|error| error.to_string())?;
    temp.as_file()
        .sync_all()
        .map_err(|error| error.to_string())?;
    temp.persist(path).map_err(|error| error.to_string())?;
    Ok(store.presets)
}
