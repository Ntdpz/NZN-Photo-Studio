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
    if !matches!(
        frame.template,
        Template::White | Template::Black | Template::Polaroid | Template::Custom
    ) {
        return crate::layouts::render(photo, frame, exif, max_edge);
    }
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
    paste(&mut canvas, &photo, margin_x, photo_y, 0);
    drop(photo);

    if !lines.is_empty() {
        let text = Text::new(frame.font, frame.foreground)?;
        let rows = line_height * scale;
        let top = text_y as f32 + (text_height as f32 - rows * lines.len() as f32) / 2.0;
        for (index, line) in lines.iter().enumerate() {
            text.draw(
                &mut canvas,
                line,
                [
                    margin_x as f32,
                    top + rows * index as f32,
                    width_scaled as f32,
                    rows,
                ],
                font_size * scale,
                frame.align,
            );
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

pub fn clean_line(text: &str) -> String {
    text.chars()
        .take(160)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

pub fn paste(canvas: &mut RgbImage, photo: &RgbaImage, left: u32, top: u32, radius: u32) {
    let radius = radius.min(photo.width().min(photo.height()) / 2);
    for (x, y, pixel) in photo.enumerate_pixels() {
        let alpha = u16::from(pixel[3]);
        if alpha == 0 {
            continue;
        }
        if radius > 0 {
            let dx = radius.saturating_sub(x.min(photo.width() - 1 - x));
            let dy = radius.saturating_sub(y.min(photo.height() - 1 - y));
            if dx * dx + dy * dy > radius * radius {
                continue;
            }
        }
        let target = &mut canvas.get_pixel_mut(left + x, top + y).0;
        if alpha == 255 {
            *target = [pixel[0], pixel[1], pixel[2]];
        } else {
            for (channel, source) in target.iter_mut().zip(pixel.0) {
                *channel = ((u16::from(source) * alpha + u16::from(*channel) * (255 - alpha) + 127)
                    / 255) as u8;
            }
        }
    }
}

pub struct Text {
    face: Face<'static>,
    font: FontRef<'static>,
    color: [u8; 3],
}

impl Text {
    pub fn new(typeface: Typeface, color: [u8; 3]) -> Result<Self, String> {
        let bytes: &[u8] = match typeface {
            Typeface::Sans => include_bytes!("../assets/Sans.ttf"),
            Typeface::Serif => include_bytes!("../assets/Serif.ttf"),
        };
        Ok(Self {
            face: Face::from_slice(bytes, 0).ok_or("Unable to open the frame font.")?,
            font: FontRef::try_from_slice(bytes).map_err(|error| error.to_string())?,
            color,
        })
    }

    pub fn wrap(&self, content: &str, size: f32, width: f32) -> Vec<String> {
        let fits =
            |line: &str| shape(&self.face, line).1 * size / self.font.height_unscaled() <= width;
        let mut rows = Vec::new();
        let mut line = String::new();
        for word in content.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && !fits(&candidate) {
                rows.push(std::mem::replace(&mut line, word.to_owned()));
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            rows.push(line);
        }
        rows
    }

    pub fn draw(
        &self,
        canvas: &mut RgbImage,
        line: &str,
        [left, top, width, height]: [f32; 4],
        size: f32,
        align: Alignment,
    ) {
        if line.trim().is_empty() || width < 1.0 || height < 1.0 {
            return;
        }
        let (glyphs, advance) = shape(&self.face, line);
        let font_height = self.font.height_unscaled();
        let scale = size.min(height).min(width * font_height / advance.max(1.0));
        let unit = scale / font_height;
        let spare = width - advance * unit;
        let x = left
            + match align {
                Alignment::Left => 0.0,
                Alignment::Center => spare / 2.0,
                Alignment::Right => spare,
            };
        let metrics = self.font.as_scaled(PxScale::from(scale));
        let baseline = top + (height - metrics.height()) / 2.0 + metrics.ascent();
        for (id, gx, gy) in glyphs {
            let glyph = GlyphId(id)
                .with_scale_and_position(scale, point(x + gx * unit, baseline - gy * unit));
            let Some(outlined) = self.font.outline_glyph(glyph) else {
                continue;
            };
            let bounds = outlined.px_bounds();
            outlined.draw(|px, py, coverage| {
                let xx = bounds.min.x as i32 + px as i32;
                let yy = bounds.min.y as i32 + py as i32;
                if xx < 0 || yy < 0 || yy < top.floor() as i32 || yy >= (top + height).ceil() as i32
                {
                    return;
                }
                if let Some(pixel) = canvas.get_pixel_mut_checked(xx as u32, yy as u32) {
                    for (channel, ink) in pixel.0.iter_mut().zip(self.color) {
                        *channel = (f32::from(*channel)
                            + coverage.clamp(0.0, 1.0) * (f32::from(ink) - f32::from(*channel)))
                        .round() as u8;
                    }
                }
            });
        }
    }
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
