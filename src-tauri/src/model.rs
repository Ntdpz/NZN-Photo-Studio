use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Typeface {
    #[default]
    Sans,
    Serif,
}

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Alignment {
    Left,
    #[default]
    Center,
    Right,
}

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Position {
    Top,
    #[default]
    Bottom,
}

#[derive(Clone, Copy, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Template {
    #[default]
    White,
    Black,
    Polaroid,
    Custom,
    Signature,
    SplitStrip,
    CreditStrip,
    BadgeStrip,
    StudioPrint,
    DateCard,
    SpecCards,
    ParamHeader,
    FieldNotes,
    SoftPrint,
    GlassPrint,
    Ambient,
    GalleryMat,
    WarmPaper,
    Film,
    PhotoCredit,
    Watermark,
    Overlay,
    BrandOverlay,
    CenterStamp,
    LowerThird,
    InsetOverlay,
    Editorial,
    VerticalTitle,
    CornerTitle,
    Triptych,
    MonoPair,
    Diptych,
}

impl Template {
    pub fn group_size(self) -> usize {
        match self {
            Self::Triptych => 3,
            Self::MonoPair | Self::Diptych => 2,
            _ => 1,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LogoChoice {
    #[default]
    Auto,
    Hidden,
    Custom,
    Samsung,
    Sony,
    SonyAlpha,
    Canon,
    Nikon,
    Fujifilm,
    Leica,
    Lumix,
    Dji,
    Hasselblad,
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ExifText {
    pub camera: String,
    pub lens: String,
    pub focal: String,
    pub aperture: String,
    pub shutter: String,
    pub iso: String,
    pub make: String,
    pub date: String,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Visibility {
    pub camera: bool,
    pub lens: bool,
    pub focal: bool,
    pub aperture: bool,
    pub shutter: bool,
    pub iso: bool,
    pub make: bool,
    pub date: bool,
}

impl Default for Visibility {
    fn default() -> Self {
        Self {
            camera: true,
            lens: true,
            focal: true,
            aperture: true,
            shutter: true,
            iso: true,
            make: true,
            date: true,
        }
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Frame {
    pub template: Template,
    pub border: u8,
    pub size: u8,
    pub background: [u8; 3],
    pub foreground: [u8; 3],
    pub font: Typeface,
    pub position: Position,
    pub align: Alignment,
    pub visible: Visibility,
    pub caption: String,
    pub title: String,
    pub credit: String,
    pub location: String,
    pub logo: Option<String>,
    pub logo_choice: LogoChoice,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            template: Template::White,
            border: 4,
            size: 3,
            background: [255; 3],
            foreground: [31, 35, 31],
            font: Typeface::Sans,
            position: Position::Bottom,
            align: Alignment::Center,
            visible: Visibility::default(),
            caption: String::new(),
            title: String::new(),
            credit: String::new(),
            location: String::new(),
            logo: None,
            logo_choice: LogoChoice::Auto,
        }
    }
}

impl Frame {
    pub fn validate(&self) -> Result<(), String> {
        if self.border > 20 || !(1..=8).contains(&self.size) {
            return Err("Frame width or text size is out of range.".into());
        }
        if self
            .logo
            .as_ref()
            .is_some_and(|logo| logo.len() > crate::logos::MAX_ENCODED)
        {
            return Err("The uploaded logo exceeds the embedded image limit.".into());
        }
        if [&self.caption, &self.title, &self.credit, &self.location]
            .into_iter()
            .any(|text| text.chars().count() > 160)
        {
            return Err("Frame text must be at most 160 characters per field.".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Format {
    Jpeg,
    Png,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Output {
    pub format: Format,
    pub quality: u8,
    pub max_edge: Option<u32>,
}

impl Output {
    pub fn validate(self) -> Result<(), String> {
        if !(1..=100).contains(&self.quality) {
            return Err("JPEG quality must be between 1 and 100.".into());
        }
        if self
            .max_edge
            .is_some_and(|edge| !(64..=20_000).contains(&edge))
        {
            return Err("Longest edge must be between 64 and 20,000 pixels.".into());
        }
        Ok(())
    }
}
