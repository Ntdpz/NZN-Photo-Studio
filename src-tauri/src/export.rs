use crate::{
    frame, layouts,
    model::{ExifText, Format, Frame, Output},
    photos::{self, Photo},
};
use image::{
    ExtendedColorType, ImageEncoder, RgbImage,
    codecs::{jpeg::JpegEncoder, png::PngEncoder},
};
use serde::{Deserialize, Serialize};
use std::{
    io::{self, BufWriter, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: u32,
    pub text: Option<ExifText>,
}

#[derive(Serialize)]
pub struct Failure {
    pub name: String,
    pub error: String,
}

#[derive(Default, Serialize)]
pub struct Report {
    pub written: usize,
    pub cancelled: bool,
    pub failures: Vec<Failure>,
}

#[derive(Clone, Serialize)]
pub struct Progress {
    pub completed: usize,
    pub total: usize,
    pub filename: String,
}

pub fn write_photo(
    group: &[Photo],
    text: &ExifText,
    frame_config: &Frame,
    output: Output,
    directory: &Path,
    cancel: &AtomicBool,
) -> Result<(), String> {
    check_cancel(cancel)?;
    let photo = &group[0];
    let canvas = if frame_config.template.group_size() == 1 {
        let pixels = photos::decode(&photo.path)?.into_rgba8();
        check_cancel(cancel)?;
        frame::render(pixels, frame_config, text, output.max_edge)?
    } else {
        layouts::collage(
            photo.dimensions,
            group.len(),
            frame_config,
            text,
            output.max_edge,
            |index| {
                check_cancel(cancel)?;
                photos::decode(&group[index].path)
                    .map_err(|error| format!("{}: {error}", group[index].name))
            },
        )?
    };
    check_cancel(cancel)?;
    let mut temp = tempfile::Builder::new()
        .prefix(".nzn-")
        .suffix(".tmp")
        .tempfile_in(directory)
        .map_err(|error| error.to_string())?;
    {
        let mut writer = BufWriter::new(temp.as_file_mut());
        encode(&canvas, output, &mut writer)?;
        writer.flush().map_err(|error| error.to_string())?;
    }
    temp.as_file()
        .sync_all()
        .map_err(|error| error.to_string())?;
    check_cancel(cancel)?;

    let extension = match output.format {
        Format::Jpeg => "jpg",
        Format::Png => "png",
    };
    let stem = photo.path.file_stem().unwrap_or_default().to_string_lossy();
    let mut stem_end = stem.len().min(220);
    while !stem.is_char_boundary(stem_end) {
        stem_end -= 1;
    }
    let stem = &stem[..stem_end];
    for index in 1..=10_000 {
        let suffix = if index == 1 {
            String::new()
        } else {
            format!("-{index}")
        };
        let destination: PathBuf = directory.join(format!("{stem}-framed{suffix}.{extension}"));
        check_cancel(cancel)?;
        match temp.persist_noclobber(destination) {
            Ok(_) => return Ok(()),
            Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => temp = error.file,
            Err(error) => return Err(error.error.to_string()),
        }
    }
    Err("Could not find an available output filename.".into())
}

fn encode(canvas: &RgbImage, output: Output, writer: impl Write) -> Result<(), String> {
    let result = match output.format {
        Format::Jpeg => JpegEncoder::new_with_quality(writer, output.quality).encode_image(canvas),
        Format::Png => PngEncoder::new(writer).write_image(
            canvas.as_raw(),
            canvas.width(),
            canvas.height(),
            ExtendedColorType::Rgb8,
        ),
    };
    result.map_err(|error| error.to_string())
}

fn check_cancel(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Acquire) {
        Err("Export cancelled.".into())
    } else {
        Ok(())
    }
}
