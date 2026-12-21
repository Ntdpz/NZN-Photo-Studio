use crate::{
    model::{Alignment, ExifText, Frame, Position, Template, Typeface},
    photos::MAX_PIXELS,
};
use ab_glyph::{Font, FontRef, GlyphId, PxScale, ScaleFont, point};
use image::{Rgb, RgbImage, RgbaImage, imageops::FilterType};
use rustybuzz::{Face, UnicodeBuffer};

pub fn render(
    photo: RgbaImage,
    frame: &Frame,
    exif: &ExifText,
    max_edge: Option<u32>,
) -> Result<RgbImage, String> {
    frame.validate()?;
    let (width, height) = photo.dimensions();
    let short = width.min(height) as f32;
    let border = short * f32::from(frame.border) / 100.0;
    let font_size = short * f32::from(frame.size) / 100.0;
    let lines = text_lines(frame, exif);
    let line_height = font_size * 1.48;
    let extra = if matches!(frame.template, Template::Polaroid) {
        short * 0.11
    } else {
        0.0
    };
    let strip = (line_height * lines.len() as f32
        + if lines.is_empty() { 0.0 } else { border * 0.5 })
    .max(extra);
    let full_width = width as f32 + border * 2.0;
    let full_height = height as f32 + border * 2.0 + strip;
    let scale = max_edge.map_or(1.0, |edge| {
        (edge as f32 / full_width.max(full_height)).min(1.0)
    });
    let size = |length: f32| (length * scale).round().max(1.0) as u32;
    let output_width = size(full_width);
    let output_height = size(full_height);
    if u64::from(output_width) * u64::from(output_height) > MAX_PIXELS {
        return Err("Framed output exceeds 80 megapixels. Set a smaller longest edge.".into());
    }
    let width_scaled = size(width as f32);
    let height_scaled = size(height as f32);
    let photo = if (width_scaled, height_scaled) == (width, height) {
        photo
    } else {
        image::imageops::resize(&photo, width_scaled, height_scaled, FilterType::Lanczos3)
    };
    let margin_x = (output_width - width_scaled) / 2;
    let free_y = output_height - height_scaled;
    let edge_padding = ((border * scale).round() as u32).min(free_y / 2);
    let (photo_y, text_y, text_height) = match frame.position {
        Position::Top => (
            free_y - edge_padding,
            edge_padding,
            free_y - 2 * edge_padding,
        ),
        Position::Bottom => (
            edge_padding,
            edge_padding + height_scaled,
            free_y - 2 * edge_padding,
        ),
    };
    let mut canvas = RgbImage::from_pixel(output_width, output_height, Rgb(frame.background));
    for (x, y, pixel) in photo.enumerate_pixels() {
        let target = &mut canvas.get_pixel_mut(margin_x + x, photo_y + y).0;
        let alpha = u16::from(pixel[3]);
        for (channel, source) in target.iter_mut().zip(pixel.0) {
            *channel = ((u16::from(source) * alpha + u16::from(*channel) * (255 - alpha) + 127)
                / 255) as u8;
        }
    }
    drop(photo);

    if !lines.is_empty() {
        let bytes: &[u8] = match frame.font {
            Typeface::Sans => include_bytes!("../assets/Sans.ttf"),
            Typeface::Serif => include_bytes!("../assets/Serif.ttf"),
        };
        let face = Face::from_slice(bytes, 0).ok_or("Unable to open the frame font.")?;
        let font = FontRef::try_from_slice(bytes).map_err(|error| error.to_string())?;
        let rows = line_height * scale;
        let top = text_y as f32 + (text_height as f32 - rows * lines.len() as f32) / 2.0;
        for (index, line) in lines.iter().enumerate() {
            let (glyphs, advance) = shape(&face, line);
            let available = width_scaled as f32;
            let nominal = font_size * scale;
            let units_per_pixel = font.height_unscaled();
            let glyph_scale = nominal.min(available * units_per_pixel / advance.max(1.0));
            let unit = glyph_scale / units_per_pixel;
            let actual_width = advance * unit;
            let x = margin_x as f32
                + match frame.align {
                    Alignment::Left => 0.0,
                    Alignment::Center => (available - actual_width) / 2.0,
                    Alignment::Right => available - actual_width,
                };
            let metrics = font.as_scaled(PxScale::from(glyph_scale));
            let baseline =
                top + rows * index as f32 + (rows - metrics.height()) / 2.0 + metrics.ascent();
            for (id, gx, gy) in glyphs {
                let glyph = GlyphId(id).with_scale_and_position(
                    glyph_scale,
                    point(x + gx * unit, baseline - gy * unit),
                );
                let Some(outlined) = font.outline_glyph(glyph) else {
                    continue;
                };
                let bounds = outlined.px_bounds();
                outlined.draw(|px, py, coverage| {
                    let xx = bounds.min.x as i32 + px as i32;
                    let yy = bounds.min.y as i32 + py as i32;
                    if xx < 0 || yy < text_y as i32 || yy >= (text_y + text_height) as i32 {
                        return;
                    }
                    if let Some(pixel) = canvas.get_pixel_mut_checked(xx as u32, yy as u32) {
                        let coverage = coverage.clamp(0.0, 1.0);
                        for (channel, ink) in pixel.0.iter_mut().zip(frame.foreground) {
                            *channel = (f32::from(*channel)
                                + coverage * (f32::from(ink) - f32::from(*channel)))
                            .round() as u8;
                        }
                    }
                });
            }
        }
    }
    Ok(canvas)
}

fn text_lines(frame: &Frame, exif: &ExifText) -> Vec<String> {
    let v = &frame.visible;
    let join = |entries: &[(bool, &String)]| {
        entries
            .iter()
            .filter(|(enabled, text)| *enabled && !text.trim().is_empty())
            .map(|(_, text)| clean_line(text))
            .collect::<Vec<_>>()
            .join("  ·  ")
    };
    [
        clean_line(&frame.caption),
        join(&[(v.camera, &exif.camera), (v.lens, &exif.lens)]),
        join(&[
            (v.focal, &exif.focal),
            (v.aperture, &exif.aperture),
            (v.shutter, &exif.shutter),
            (v.iso, &exif.iso),
        ]),
    ]
    .into_iter()
    .filter(|line| !line.trim().is_empty())
    .collect()
}

fn clean_line(text: &str) -> String {
    text.chars()
        .take(160)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

fn shape(face: &Face<'_>, line: &str) -> (Vec<(u16, f32, f32)>, f32) {
    let is_thai = |c| ('\u{0e00}'..='\u{0e7f}').contains(&c);
    let mut glyphs = Vec::new();
    let mut pen = 0.0;
    // Shape Thai clusters in their own runs so mixed Latin/Thai captions keep mark positioning.
    for run in line.split_inclusive(' ') {
        let mut start = 0;
        let mut boundaries = run
            .char_indices()
            .zip(run.chars().skip(1))
            .filter(|((_, current), next)| is_thai(*current) != is_thai(*next))
            .map(|((index, current), _)| index + current.len_utf8())
            .collect::<Vec<_>>();
        boundaries.push(run.len());
        for end in boundaries {
            let mut buffer = UnicodeBuffer::new();
            buffer.push_str(&run[start..end]);
            buffer.guess_segment_properties();
            let shaped = rustybuzz::shape(face, &[], buffer);
            for (info, pos) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
                glyphs.push((
                    info.glyph_id as u16,
                    pen + pos.x_offset as f32,
                    pos.y_offset as f32,
                ));
                pen += pos.x_advance as f32;
            }
            start = end;
        }
    }
    (glyphs, pen)
}
