use crate::model::ExifText;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use exif::{In, Tag, Value};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, RgbaImage};
use serde::Serialize;
use std::{
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
};

pub const MAX_PIXELS: u64 = 80_000_000;
const PREVIEW_EDGE: u32 = 1120;
const MAX_EDGE: u32 = 20_000;

#[derive(Clone)]
pub struct Photo {
    pub path: PathBuf,
    pub name: String,
    pub exif: ExifText,
    pub dimensions: (u32, u32),
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Imported {
    pub id: u32,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub exif: ExifText,
    pub thumbnail: String,
}

pub fn inspect(path: PathBuf) -> Result<(Photo, Imported), String> {
    let image = decode(&path)?;
    let exif = read_exif(&path);
    let name = path
        .file_name()
        .ok_or("Invalid filename.")?
        .to_string_lossy()
        .into_owned();
    let thumb = image.thumbnail(128, 128).to_rgb8();
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 76)
        .encode_image(&thumb)
        .map_err(|error| error.to_string())?;
    let imported = Imported {
        id: 0,
        name: name.clone(),
        width: image.width(),
        height: image.height(),
        exif: exif.clone(),
        thumbnail: format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes)),
    };
    Ok((
        Photo {
            path,
            name,
            exif,
            dimensions: (imported.width, imported.height),
        },
        imported,
    ))
}

pub fn decode(path: &Path) -> Result<DynamicImage, String> {
    if !std::fs::metadata(path)
        .map_err(|error| error.to_string())?
        .is_file()
    {
        return Err("Choose a JPEG or PNG file.".into());
    }
    let mut reader = ImageReader::open(path)
        .map_err(|error| error.to_string())?
        .with_guessed_format()
        .map_err(|error| error.to_string())?;
    if !matches!(reader.format(), Some(ImageFormat::Jpeg | ImageFormat::Png)) {
        return Err("Only JPEG and PNG are supported.".into());
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_EDGE);
    limits.max_image_height = Some(MAX_EDGE);
    limits.max_alloc = Some(640_000_000);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|error| error.to_string())?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err("Input exceeds the 80 megapixel safety limit.".into());
    }
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut pixels = DynamicImage::from_decoder(decoder).map_err(|error| error.to_string())?;
    pixels.apply_orientation(orientation);
    Ok(pixels)
}

pub fn preview_pixels(path: &Path) -> Result<RgbaImage, String> {
    let image = decode(path)?;
    if image.width().max(image.height()) <= PREVIEW_EDGE {
        return Ok(image.into_rgba8());
    }
    Ok(image.thumbnail(PREVIEW_EDGE, PREVIEW_EDGE).into_rgba8())
}

fn read_exif(path: &Path) -> ExifText {
    let Ok(file) = File::open(path) else {
        return ExifText::default();
    };
    let Ok(exif) = exif::Reader::new().read_from_container(&mut BufReader::new(file)) else {
        return ExifText::default();
    };
    let field = |tag| exif.get_field(tag, In::PRIMARY).map(|field| &field.value);
    let ascii = |tag| {
        let Some(Value::Ascii(values)) = field(tag) else {
            return String::new();
        };
        values.first().map_or_else(String::new, |value| {
            String::from_utf8_lossy(value)
                .trim_matches(|c: char| c.is_whitespace() || c == '\0')
                .chars()
                .take(160)
                .collect()
        })
    };
    let rational = |tag| {
        let Some(Value::Rational(values)) = field(tag) else {
            return None;
        };
        values
            .first()
            .filter(|value| value.denom != 0 && value.num != 0)
            .copied()
    };
    let focal = rational(Tag::FocalLength).map(|value| format!("{} mm", decimal(value.to_f64())));
    let aperture = rational(Tag::FNumber).map(|value| format!("f/{}", decimal(value.to_f64())));
    let shutter = rational(Tag::ExposureTime).map(|value| {
        if value.num < value.denom {
            let (mut a, mut b) = (value.num, value.denom);
            while b != 0 {
                (a, b) = (b, a % b);
            }
            format!("{}/{} s", value.num / a, value.denom / a)
        } else {
            format!("{} s", decimal(value.to_f64()))
        }
    });
    let iso = field(Tag::PhotographicSensitivity)
        .and_then(|value| value.get_uint(0))
        .or_else(|| field(Tag::ISOSpeed).and_then(|value| value.get_uint(0)));
    ExifText {
        camera: ascii(Tag::Model),
        lens: ascii(Tag::LensModel),
        focal: focal.unwrap_or_default(),
        aperture: aperture.unwrap_or_default(),
        shutter: shutter.unwrap_or_default(),
        iso: iso.map_or_else(String::new, |value| format!("ISO {value}")),
        make: ascii(Tag::Make),
        date: captured_at(&ascii(Tag::DateTimeOriginal)),
    }
}

fn captured_at(value: &str) -> String {
    let Some((date, time)) = value.split_once(' ') else {
        return value.to_owned();
    };
    let Some((clock, _seconds)) = time.rsplit_once(':') else {
        return value.to_owned();
    };
    format!("{} {clock}", date.replace(':', "."))
}

fn decimal(value: f64) -> String {
    format!("{value:.2}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}
