use crate::{
    model::{ExifText, Frame, LogoChoice, Template},
    photos,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, RgbaImage};
use std::{io::Cursor, path::Path};

const LONGEST_EDGE: u32 = 256;
pub const MAX_ENCODED: usize = 400_000;

pub fn import(path: &Path) -> Result<String, String> {
    let original = photos::decode(path)?;
    let logo = if original.width().max(original.height()) <= LONGEST_EDGE {
        original.into_rgba8()
    } else {
        original.thumbnail(LONGEST_EDGE, LONGEST_EDGE).into_rgba8()
    };
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(logo)
        .write_to(&mut bytes, ImageFormat::Png)
        .map_err(|error| error.to_string())?;
    Ok(STANDARD.encode(bytes.into_inner()))
}

pub fn resolve(frame: &Frame, exif: &ExifText, light: bool) -> Result<Option<RgbaImage>, String> {
    use LogoChoice::*;
    let choice = match frame.logo_choice {
        Hidden => return Ok(None),
        Custom => return read_custom(frame.logo.as_deref()),
        Auto if !frame.visible.make => return Ok(None),
        Auto => detect(exif, frame.template),
        chosen => chosen,
    };
    let data: &[u8] = match choice {
        Samsung => include_bytes!("../assets/brands/samsung.png"),
        Sony => include_bytes!("../assets/brands/sony.png"),
        SonyAlpha => include_bytes!("../assets/brands/alpha.png"),
        Canon => include_bytes!("../assets/brands/canon.png"),
        Nikon => include_bytes!("../assets/brands/nikon.png"),
        Fujifilm => include_bytes!("../assets/brands/fujifilm.png"),
        Leica => include_bytes!("../assets/brands/leica.png"),
        Lumix => include_bytes!("../assets/brands/lumix.png"),
        Dji => include_bytes!("../assets/brands/dji.png"),
        Hasselblad => include_bytes!("../assets/brands/hasselblad.png"),
        Auto | Hidden | Custom => return Ok(None),
    };
    let mut logo = image::load_from_memory_with_format(data, ImageFormat::Png)
        .map_err(|error| error.to_string())?
        .into_rgba8();
    if light && !matches!(choice, Nikon | Leica) {
        for pixel in logo.pixels_mut() {
            if choice != Fujifilm || pixel[0] < 100 {
                pixel.0[..3].fill(255);
            }
        }
    }
    Ok(Some(logo))
}

fn detect(exif: &ExifText, template: Template) -> LogoChoice {
    use LogoChoice::*;
    let make = exif.make.to_ascii_lowercase();
    let model = exif.camera.to_ascii_lowercase();
    if make.contains("sony")
        || ["ilce-", "ilca-", "nex-", "slt-"]
            .iter()
            .any(|prefix| model.starts_with(prefix))
    {
        return if template == Template::Ambient
            || ["dsc-", "rx"]
                .iter()
                .any(|prefix| model.starts_with(prefix))
        {
            Sony
        } else {
            SonyAlpha
        };
    }
    [
        ("samsung", Samsung),
        ("galaxy", Samsung),
        ("canon", Canon),
        ("nikon", Nikon),
        ("fujifilm", Fujifilm),
        ("leica", Leica),
        ("panasonic", Lumix),
        ("lumix", Lumix),
        ("dji", Dji),
        ("hasselblad", Hasselblad),
    ]
    .into_iter()
    .find(|(name, _)| make.contains(name) || model.starts_with(name))
    .map_or(Hidden, |(_, choice)| choice)
}

fn read_custom(encoded: Option<&str>) -> Result<Option<RgbaImage>, String> {
    let Some(encoded) = encoded else {
        return Ok(None);
    };
    if encoded.len() > MAX_ENCODED {
        return Err("The embedded logo is too large.".into());
    }
    let bytes = STANDARD
        .decode(encoded)
        .map_err(|_| "The embedded logo is not valid.")?;
    let mut decoder = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png)
        .into_decoder()
        .map_err(|_| "The embedded logo is not a PNG.")?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(LONGEST_EDGE);
    limits.max_image_height = Some(LONGEST_EDGE);
    limits.max_alloc = Some(2 * 1024 * 1024);
    decoder
        .set_limits(limits)
        .map_err(|_| "The embedded logo exceeds 256 pixels.")?;
    DynamicImage::from_decoder(decoder)
        .map(|logo| Some(logo.into_rgba8()))
        .map_err(|error| error.to_string())
}
