use crate::{
    frame::{Text, clean_line, paste},
    model::{Alignment, ExifText, Frame, Position, Template},
    photos::MAX_PIXELS,
};
use image::{
    DynamicImage, Rgb, RgbImage, RgbaImage,
    imageops::{self, FilterType},
};

#[derive(Clone, Copy)]
struct Area {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

impl Area {
    fn part(self, x: f32, y: f32, w: f32, h: f32) -> [f32; 4] {
        [
            self.x as f32 + self.w as f32 * x,
            self.y as f32 + self.h as f32 * y,
            self.w as f32 * w,
            self.h as f32 * h,
        ]
    }
}

struct Copy {
    make: String,
    camera: String,
    lens: String,
    focal: String,
    settings: String,
    exposure: [String; 4],
    date: String,
    title: String,
    caption: String,
    credit: String,
    location: String,
}

impl Copy {
    fn new(frame: &Frame, exif: &ExifText) -> Self {
        let enabled = |on, value: &str| {
            if on {
                clean_line(value.trim())
            } else {
                String::new()
            }
        };
        let v = &frame.visible;
        let focal = enabled(v.focal, &exif.focal);
        let exposure = [
            focal.clone(),
            enabled(v.aperture, &exif.aperture),
            enabled(v.shutter, &exif.shutter),
            enabled(v.iso, &exif.iso),
        ];
        Self {
            make: enabled(v.make, &exif.make),
            camera: enabled(v.camera, &exif.camera),
            lens: enabled(v.lens, &exif.lens),
            settings: join(exposure.each_ref().map(String::as_str), "  "),
            exposure,
            focal,
            date: enabled(v.date, &exif.date),
            title: clean_line(frame.title.trim()),
            caption: clean_line(frame.caption.trim()),
            credit: clean_line(frame.credit.trim()),
            location: clean_line(frame.location.trim()),
        }
    }
}

fn join<const N: usize>(values: [&str; N], separator: &str) -> String {
    values
        .into_iter()
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join(separator)
}

struct Lettering<'a> {
    canvas: &'a mut RgbImage,
    text: Text,
    size: f32,
    align: Alignment,
}

impl Lettering<'_> {
    fn line(&mut self, value: &str, area: [f32; 4], size: f32, align: Alignment) {
        self.text
            .draw(self.canvas, value, area, self.size * size, align);
    }

    fn block(&mut self, values: &[(&str, f32)], area: [f32; 4], align: Alignment) {
        let [x, mut y, w, h] = area;
        let multiplier: f32 = values
            .iter()
            .filter(|(text, _)| !text.is_empty())
            .map(|(_, size)| size)
            .sum();
        if multiplier == 0.0 {
            return;
        }
        let row_scale = (h / multiplier).min(self.size * 1.47);
        y += (h - row_scale * multiplier) / 2.0;
        for &(text, size) in values.iter().filter(|(text, _)| !text.is_empty()) {
            let row = row_scale * size;
            self.line(text, [x, y, w, row], size, align);
            y += row;
        }
    }
}

fn scale_for(width: f32, height: f32, max_edge: Option<u32>) -> f32 {
    max_edge.map_or(1.0, |edge| (edge as f32 / width.max(height)).min(1.0))
}

fn canvas(width: u32, height: u32, color: [u8; 3]) -> Result<RgbImage, String> {
    if u64::from(width) * u64::from(height) > MAX_PIXELS || width.max(height) > 24_000 {
        return Err("Framed output exceeds the size limit. Set a smaller longest edge.".into());
    }
    Ok(RgbImage::from_pixel(width, height, Rgb(color)))
}

pub fn render(
    photo: RgbaImage,
    frame: &Frame,
    exif: &ExifText,
    max_edge: Option<u32>,
) -> Result<RgbImage, String> {
    use Template::*;
    let (width, height) = photo.dimensions();
    let short = width.min(height) as f32;
    let edge = short * f32::from(frame.border) / 100.0;
    let font_size = short * f32::from(frame.size) / 100.0;
    let fields = Copy::new(frame, exif);
    let side = matches!(frame.template, FieldNotes | Editorial);
    let overlay = matches!(
        frame.template,
        WarmPaper | Film | Watermark | Overlay | VerticalTitle | CornerTitle
    );
    let band = if side {
        (short * 0.32).max(font_size * 7.0)
    } else if overlay {
        0.0
    } else {
        let (minimum, rows) = match frame.template {
            Signature | SplitStrip => (0.10, 3.2),
            PhotoCredit => (0.11, 4.1),
            DateCard | SpecCards | ParamHeader => (0.20, 5.8),
            _ => (0.17, 5.0),
        };
        (short * minimum).max(font_size * rows)
    };
    let scale = scale_for(
        width as f32 + 2.0 * edge + if side { band } else { 0.0 },
        height as f32 + 2.0 * edge + if side { 0.0 } else { band },
        max_edge,
    );
    let px = |value: f32| (value * scale).round() as u32;
    let max = max_edge.unwrap_or(u32::MAX);
    let edge = px(edge);
    let band = px(band);
    let output_w = (px(width as f32) + edge * 2 + if side { band } else { 0 }).min(max);
    let output_h = (px(height as f32) + edge * 2 + if side { 0 } else { band }).min(max);
    // Rounding at tiny scales can leave no space for an entire margin or band.
    let output_w = output_w.max(1);
    let output_h = output_h.max(1);
    let edge = edge.min(output_w.saturating_sub(1).min(output_h.saturating_sub(1)) / 2);
    let band = band.min(if side { output_w } else { output_h } - 2 * edge - 1);
    let top = matches!(frame.position, Position::Top);
    let mut image_area = Area {
        x: edge,
        y: edge,
        w: output_w - 2 * edge,
        h: output_h - 2 * edge,
    };
    let text_area = if side {
        image_area.w -= band;
        if top {
            image_area.x += band;
        }
        Area {
            x: if top { edge } else { edge + image_area.w },
            y: edge,
            w: band,
            h: image_area.h,
        }
    } else if overlay {
        image_area
    } else {
        image_area.h -= band;
        if top {
            image_area.y += band;
        }
        Area {
            x: edge,
            y: if top { edge } else { edge + image_area.h },
            w: image_area.w,
            h: band,
        }
    };
    let mut canvas = canvas(output_w, output_h, frame.background)?;
    if frame.template == Ambient {
        ambient_background(&mut canvas, &photo, frame.background);
    }
    if matches!(frame.template, SoftPrint | GalleryMat) {
        print_shadow(&mut canvas, image_area, px(short * 0.024).max(1));
    }
    let photo = if photo.dimensions() == (image_area.w, image_area.h) {
        photo
    } else {
        imageops::resize(&photo, image_area.w, image_area.h, FilterType::Lanczos3)
    };
    let radius = if frame.template == Ambient {
        px(short * 0.035)
    } else {
        0
    };
    paste(&mut canvas, &photo, image_area.x, image_area.y, radius);
    drop(photo);
    if frame.template == Film {
        film_edges(&mut canvas, image_area, edge, frame.foreground);
    }
    if overlay {
        let lower = !top || matches!(frame.template, VerticalTitle | CornerTitle);
        fade(&mut canvas, image_area, lower);
    }
    let mut letters = Lettering {
        canvas: &mut canvas,
        text: Text::new(frame.font, frame.foreground)?,
        size: font_size * scale,
        align: frame.align,
    };
    draw_layout(&mut letters, frame, &fields, text_area);
    Ok(canvas)
}

fn draw_layout(draw: &mut Lettering<'_>, frame: &Frame, f: &Copy, a: Area) {
    use Alignment::{Center, Left, Right};
    use Template::*;
    let gear = join([&f.camera, &f.lens], "  ·  ");
    let mark = if f.make.is_empty() { &f.title } else { &f.make };
    let byline = if f.credit.is_empty() {
        String::new()
    } else {
        format!("by {}", f.credit)
    };
    let place_date = join([&f.location, &f.date], "  ·  ");
    let detail = join([&f.caption, &f.location], "  ·  ");
    let top = matches!(frame.position, Position::Top);
    let align = draw.align;
    match frame.template {
        Signature => {
            let settings = join([&f.exposure[1], &f.exposure[2], &f.exposure[3]], "  ");
            draw.line(mark, a.part(0.035, 0.10, 0.26, 0.80), 1.35, Left);
            draw.block(
                &[(&gear, 1.0), (&settings, 0.96)],
                a.part(0.30, 0.05, 0.25, 0.90),
                Right,
            );
            draw.line(&f.focal, a.part(0.575, 0.05, 0.165, 0.90), 1.9, Left);
            draw.block(
                &[(&byline, 1.0), (&place_date, 0.86), (&f.caption, 0.75)],
                a.part(0.75, 0.03, 0.215, 0.94),
                Right,
            );
        }
        SplitStrip => {
            draw.block(
                &[(&gear, 1.2), (&f.date, 0.83)],
                a.part(0.035, 0.05, 0.31, 0.90),
                Left,
            );
            draw.line(mark, a.part(0.36, 0.09, 0.21, 0.82), 1.55, Center);
            let secondary = join([&f.location, &byline, &f.caption], "  ·  ");
            draw.block(
                &[(&f.settings, 1.04), (&secondary, 0.90)],
                a.part(0.60, 0.05, 0.365, 0.90),
                Left,
            );
        }
        DateCard => {
            let (heading, subheading) = date_heading(&f.date, &f.title);
            draw.block(
                &[(heading, 2.3), (&subheading, 1.05), (mark, 1.2)],
                a.part(0.045, 0.07, 0.42, 0.86),
                Left,
            );
            draw.block(
                &[
                    (&f.settings, 1.12),
                    (&gear, 0.92),
                    (&detail, 0.9),
                    (&byline, 0.94),
                ],
                a.part(0.50, 0.08, 0.455, 0.84),
                Right,
            );
        }
        SpecCards => {
            let camera = join([&gear, mark], "  |  ");
            draw.line(&camera, a.part(0.08, 0.05, 0.84, 0.24), 1.42, Center);
            let fields: Vec<_> = ["Focal", "Aperture", "Shutter", "ISO"]
                .into_iter()
                .zip(&f.exposure)
                .filter(|(_, value)| !value.is_empty())
                .collect();
            let width = 0.76 / fields.len().max(1) as f32;
            for (index, (label, value)) in fields.into_iter().enumerate() {
                let x = 0.12 + width * index as f32;
                let pill = a.part(x + width * 0.10, 0.36, width * 0.80, 0.24);
                rule(draw.canvas, pill, frame.foreground, 0.82);
                draw.line(value, pill, 1.0, Center);
                draw.line(label, a.part(x, 0.62, width, 0.14), 0.69, Center);
            }
            let foot = join([&byline, &place_date, &f.caption], "  ·  ");
            draw.line(&foot, a.part(0.06, 0.79, 0.88, 0.19), 0.86, Center);
        }
        FieldNotes => {
            let notes = [
                ("Camera", gear.as_str()),
                ("Captured", f.date.as_str()),
                ("Location", f.location.as_str()),
                ("Focal", f.focal.as_str()),
                ("Aperture", f.exposure[1].as_str()),
                ("Shutter", f.exposure[2].as_str()),
                ("ISO", f.exposure[3].as_str()),
                ("Credit", f.credit.as_str()),
            ];
            draw.line(mark, a.part(0.11, 0.10, 0.78, 0.17), 1.65, align);
            let occupied: Vec<_> = notes
                .into_iter()
                .filter(|(_, value)| !value.is_empty())
                .collect();
            let row =
                (draw.size * 1.75 / a.h.max(1) as f32).min(0.55 / occupied.len().max(1) as f32);
            let origin = 0.30 + (0.52 - row * occupied.len() as f32).max(0.0) / 2.0;
            for (index, (label, value)) in occupied.into_iter().enumerate() {
                let y = origin + index as f32 * row;
                draw.line(label, a.part(0.08, y, 0.31, row), 0.68, Left);
                draw.line(value, a.part(0.415, y, 0.50, row), 0.88, Left);
                rule(
                    draw.canvas,
                    a.part(0.08, y, 0.84, row),
                    frame.foreground,
                    0.88,
                );
            }
            draw.line(&f.caption, a.part(0.09, 0.86, 0.82, 0.10), 0.8, align);
        }
        Editorial => {
            draw.block(
                &[(&f.title, 2.9), (&f.caption, 1.08)],
                a.part(0.11, 0.17, 0.78, 0.47),
                align,
            );
            draw.block(
                &[
                    (&byline, 1.02),
                    (&place_date, 0.84),
                    (&gear, 0.81),
                    (&f.settings, 0.77),
                ],
                a.part(0.11, 0.67, 0.78, 0.26),
                align,
            );
        }
        WarmPaper | Film | Watermark | Overlay => {
            let y = if top { 0.04 } else { 0.76 };
            let camera = join([mark, &gear], "  ·  ");
            if frame.template == Overlay {
                draw.block(
                    &[(&camera, 1.12), (&f.settings, 1.0)],
                    a.part(0.045, y, 0.48, 0.20),
                    Left,
                );
                draw.block(
                    &[(&byline, 1.14), (&place_date, 0.85), (&f.caption, 0.82)],
                    a.part(0.55, y, 0.405, 0.20),
                    Right,
                );
            } else {
                let primary = if frame.template == Watermark && !f.title.is_empty() {
                    &f.title
                } else {
                    &camera
                };
                draw.block(
                    &[
                        (primary, 1.55),
                        (&byline, 1.0),
                        (&f.settings, 0.88),
                        (&place_date, 0.82),
                        (&f.caption, 0.80),
                    ],
                    a.part(0.05, y, 0.90, 0.20),
                    align,
                );
            }
        }
        VerticalTitle | CornerTitle => {
            let title = if f.title.is_empty() {
                &f.caption
            } else {
                &f.title
            };
            let words: Vec<_> = title
                .split_whitespace()
                .take(8)
                .map(|word| {
                    (
                        word,
                        if frame.template == VerticalTitle {
                            4.0
                        } else {
                            2.8
                        },
                    )
                })
                .collect();
            if frame.template == CornerTitle {
                for (index, word) in words.chunks(words.len().div_ceil(4).max(1)).enumerate() {
                    let left = index % 2 == 0;
                    let area = a.part(
                        if left { 0.065 } else { 0.56 },
                        if index < 2 { 0.10 } else { 0.70 },
                        0.375,
                        0.14,
                    );
                    draw.block(word, area, if left { Left } else { Right });
                }
            } else {
                draw.block(&words, a.part(0.09, 0.08, 0.82, 0.63), align);
            }
            draw.block(
                &[(&byline, 1.1), (&place_date, 0.88), (&f.settings, 0.86)],
                a.part(0.06, 0.84, 0.88, 0.13),
                align,
            );
        }
        _ => {
            let line = join([&f.date, &f.settings, &f.location], "  |  ");
            let credit = join([&byline, &f.caption], "  ·  ");
            let rows = if frame.template == PhotoCredit {
                [
                    (&byline, 1.25),
                    (&place_date, 0.9),
                    (&gear, 0.82),
                    (&f.settings, 0.83),
                    (&f.caption, 0.86),
                ]
            } else if matches!(frame.template, GalleryMat | SoftPrint) {
                [
                    (&f.title, 1.42),
                    (&place_date, 0.92),
                    (&f.settings, 0.86),
                    (&byline, 1.0),
                    (&f.caption, 0.79),
                ]
            } else {
                [
                    (mark, 1.9),
                    (&gear, 1.02),
                    (&line, 0.94),
                    (&credit, 1.02),
                    (&f.lens, 0.83),
                ]
            };
            let rows = rows.map(|(value, size)| (value.as_str(), size));
            draw.block(&rows, a.part(0.055, 0.08, 0.89, 0.84), align);
        }
    }
}

fn date_heading<'a>(date: &'a str, title: &'a str) -> (&'a str, String) {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let mut pieces = date.split('.');
    let year = pieces.next().unwrap_or_default();
    let month = pieces
        .next()
        .and_then(|value| value.parse::<usize>().ok())
        .and_then(|value| value.checked_sub(1))
        .and_then(|index| MONTHS.get(index));
    if !title.is_empty() {
        return (title, date.to_owned());
    }
    month.map_or((date, String::new()), |month| (*month, year.to_owned()))
}

fn rule(canvas: &mut RgbImage, [x, y, w, h]: [f32; 4], tint: [u8; 3], opacity: f32) {
    let row = (y + h).round().max(1.0) as u32 - 1;
    for col in x as u32..((x + w) as u32).min(canvas.width()) {
        if let Some(pixel) = canvas.get_pixel_mut_checked(col, row) {
            for (channel, ink) in pixel.0.iter_mut().zip(tint) {
                *channel = (f32::from(*channel) * opacity + f32::from(ink) * (1.0 - opacity)) as u8;
            }
        }
    }
}

fn fade(canvas: &mut RgbImage, area: Area, lower: bool) {
    let depth = (area.h / 3).max(1);
    for step in 0..depth {
        let strength = 1.0 - 0.55 * (1.0 - step as f32 / depth as f32).powi(2);
        let y = if lower {
            area.y + area.h - 1 - step
        } else {
            area.y + step
        };
        for x in area.x..area.x + area.w {
            for channel in &mut canvas.get_pixel_mut(x, y).0 {
                *channel = (f32::from(*channel) * strength) as u8;
            }
        }
    }
}

fn print_shadow(canvas: &mut RgbImage, area: Area, spread: u32) {
    for step in 0..spread {
        let row = area.y + area.h + step;
        if row >= canvas.height() {
            break;
        }
        let strength = 1.0 - 0.34 * (1.0 - step as f32 / spread as f32).powi(2);
        for x in area.x..area.x + area.w {
            for channel in &mut canvas.get_pixel_mut(x, row).0 {
                *channel = (f32::from(*channel) * strength) as u8;
            }
        }
    }
}

fn ambient_background(canvas: &mut RgbImage, photo: &RgbaImage, background: [u8; 3]) {
    let small = imageops::resize(photo, 32, 32, FilterType::Triangle);
    let small = imageops::blur(&small, 4.0);
    let (width, height) = canvas.dimensions();
    for (x, y, pixel) in canvas.enumerate_pixels_mut() {
        let sample = small.get_pixel(x * 32 / width, y * 32 / height);
        for ((out, color), base) in pixel.0.iter_mut().zip(sample.0).zip(background) {
            *out = ((u16::from(color) * 2 + u16::from(base) * 3) / 5) as u8;
        }
    }
}

fn film_edges(canvas: &mut RgbImage, area: Area, edge: u32, ink: [u8; 3]) {
    let hole_w = (edge / 3).max(1);
    let hole_h = (hole_w / 2).max(1);
    if edge == 0 {
        return;
    }
    for y in (area.y..area.y + area.h).step_by((edge * 2).max(4) as usize) {
        for left in [edge / 4, area.x + area.w + edge / 4] {
            for yy in y..(y + hole_h).min(canvas.height()) {
                for xx in left..(left + hole_w).min(canvas.width()) {
                    canvas.put_pixel(xx, yy, Rgb(ink));
                }
            }
        }
    }
}

pub fn collage(
    dimensions: (u32, u32),
    count: usize,
    frame: &Frame,
    exif: &ExifText,
    max_edge: Option<u32>,
    mut load: impl FnMut(usize) -> Result<DynamicImage, String>,
) -> Result<RgbImage, String> {
    frame.validate()?;
    let (width, height) = dimensions;
    let nominal = width as f32;
    let aspect = (height as f32 / nominal).clamp(0.48, 1.5);
    let stacked = matches!(frame.template, Template::Triptych | Template::MonoPair);
    let slots = if frame.template == Template::Triptych {
        count
    } else {
        2
    };
    let border = nominal * f32::from(frame.border) / 100.0;
    let font = nominal * f32::from(frame.size) / 100.0;
    let gap = nominal * 0.022;
    let footer = (nominal * 0.13).max(font * 4.8);
    let tile_h = nominal * aspect;
    let image_h = if stacked {
        tile_h * slots as f32 + gap * slots.saturating_sub(1) as f32
    } else {
        tile_h
    };
    let scale = scale_for(
        nominal + 2.0 * border,
        image_h + 2.0 * border + footer,
        max_edge,
    );
    // Fit after rounding each tile so even the smallest custom export keeps its requested edge.
    let px = |value: f32| (value * scale).floor() as u32;
    let margin = px(border);
    let gallery_w = px(nominal).max(2);
    let gap = px(gap);
    let tile_h = px(tile_h).max(1);
    let image_h = if stacked {
        tile_h * slots as u32 + gap * slots.saturating_sub(1) as u32
    } else {
        tile_h
    };
    let footer = px(footer).max(1);
    let mut canvas = canvas(
        gallery_w + 2 * margin,
        image_h + 2 * margin + footer,
        frame.background,
    )?;
    let top = matches!(frame.position, Position::Top);
    let image_y = margin + if top { footer } else { 0 };
    for index in 0..slots {
        let tile = if stacked {
            Area {
                x: margin,
                y: image_y + index as u32 * (tile_h + gap),
                w: gallery_w,
                h: tile_h,
            }
        } else {
            let left_w = (gallery_w * 43 / 100).max(1);
            let right_w = gallery_w - left_w;
            if index == 0 {
                let inset = (left_w / 8).min(tile_h / 4);
                Area {
                    x: margin + inset,
                    y: image_y + tile_h / 5,
                    w: left_w - 2 * inset,
                    h: (tile_h * 3 / 5).max(1),
                }
            } else {
                Area {
                    x: margin + left_w,
                    y: image_y,
                    w: right_w,
                    h: tile_h,
                }
            }
        };
        let photo = load(index.min(count - 1))?;
        let (source_w, source_h) = (u64::from(photo.width()), u64::from(photo.height()));
        let (tile_w, tile_h) = (u64::from(tile.w), u64::from(tile.h));
        let crop_w = source_w.min((source_h * tile_w / tile_h).max(1));
        let crop_h = source_h.min((source_w * tile_h / tile_w).max(1));
        let photo = photo
            .crop_imm(
                ((source_w - crop_w) / 2) as u32,
                ((source_h - crop_h) / 2) as u32,
                crop_w as u32,
                crop_h as u32,
            )
            .resize_exact(tile.w, tile.h, FilterType::Lanczos3);
        let photo = if frame.template == Template::MonoPair && index == 1 {
            photo.grayscale()
        } else {
            photo
        }
        .into_rgba8();
        paste(&mut canvas, &photo, tile.x, tile.y, 0);
    }
    let area = Area {
        x: margin,
        y: if top { margin } else { image_y + image_h },
        w: gallery_w,
        h: footer,
    };
    let fields = Copy::new(frame, exif);
    let meta = join(
        [
            &fields.camera,
            &fields.settings,
            &fields.date,
            &fields.location,
        ],
        "  ·  ",
    );
    let mut letters = Lettering {
        canvas: &mut canvas,
        text: Text::new(frame.font, frame.foreground)?,
        size: font * scale,
        align: frame.align,
    };
    letters.block(
        &[
            (&fields.title, 1.5),
            (&fields.caption, 1.0),
            (&fields.credit, 0.92),
            (&meta, 0.76),
        ],
        area.part(0.05, 0.08, 0.90, 0.84),
        frame.align,
    );
    Ok(canvas)
}
