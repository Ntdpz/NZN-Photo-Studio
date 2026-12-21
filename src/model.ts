export const exifFields = {
  camera: "Camera model", lens: "Lens model", focal: "Focal length",
  aperture: "Aperture", shutter: "Shutter speed", iso: "ISO",
  make: "Camera brand", date: "Capture date",
};

export type ExifKey = keyof typeof exifFields;
export type ExifText = Record<ExifKey, string>;
export type RGB = [number, number, number];
export const logoChoices = {
  auto: "Auto from EXIF", hidden: "Hide logo", custom: "Custom image",
  samsung: "Samsung", sony: "Sony wordmark", sonyAlpha: "Sony Alpha",
  canon: "Canon", nikon: "Nikon", fujifilm: "Fujifilm", leica: "Leica",
  lumix: "LUMIX", dji: "DJI", hasselblad: "Hasselblad",
};
export type LogoChoice = keyof typeof logoChoices;

export interface Frame {
  template: Template;
  border: number;
  size: number;
  background: RGB;
  foreground: RGB;
  font: "sans" | "serif";
  position: "top" | "bottom";
  align: "left" | "center" | "right";
  visible: Record<ExifKey, boolean>;
  caption: string;
  title: string;
  credit: string;
  location: string;
  logoChoice: LogoChoice;
  logo: string | null;
}

export interface Photo {
  id: number;
  name: string;
  width: number;
  height: number;
  thumbnail: string;
  exif: ExifText;
  edited?: ExifText;
}

export interface Preset {
  name: string;
  frame: Frame;
}

export interface Progress {
  completed: number;
  total: number;
  filename: string;
}

export interface Report {
  written: number;
  cancelled: boolean;
  failures: { name: string; error: string }[];
}

export const templateCategories = ["Frames", "EXIF", "Covers", "Collage"] as const;
export type TemplateCategory = (typeof templateCategories)[number];

interface TemplateStyle {
  label: string;
  category: TemplateCategory;
  border: number;
  background: RGB;
  foreground: RGB;
  size?: number;
  font?: Frame["font"];
  position?: Frame["position"];
  align?: Frame["align"];
  group?: number;
  layout?: string;
  logo?: boolean;
}

const paper: RGB = [255, 255, 255];
const ink: RGB = [31, 35, 31];
const cream: RGB = [249, 244, 232];
const carbon: RGB = [25, 27, 27];
const snow: RGB = [250, 248, 241];
type StyleOptions = Partial<Omit<TemplateStyle, "label" | "category" | "border">>;
function style(label: string, category: TemplateCategory, border: number, options: StyleOptions = {}): TemplateStyle {
  return { label, category, border, background: paper, foreground: ink, ...options };
}

export const templates = {
  white: style("Minimal White", "Frames", 4),
  black: style("Minimal Black", "Frames", 4, { background: [24, 25, 24], foreground: [245, 243, 235] }),
  polaroid: style("Polaroid", "Frames", 5, { background: [249, 245, 232], foreground: [48, 43, 34], layout: "footer" }),
  custom: style("Custom Frame", "Frames", 7, { background: [218, 230, 220], foreground: [34, 62, 45] }),
  galleryMat: style("Gallery Mat", "Frames", 19, { background: snow, font: "serif", layout: "mat" }),
  softPrint: style("Soft Print", "Frames", 6, { background: snow, layout: "footer", logo: true }),
  glassPrint: style("Glass Print", "Frames", 6, { background: snow, layout: "ambient", logo: true }),
  warmPaper: style("Warm Paper", "Frames", 3, { background: cream, foreground: snow, align: "right", size: 2, layout: "overlay" }),
  film: style("Film Negative", "Frames", 5, { background: carbon, foreground: [222, 182, 111], size: 2, layout: "film" }),
  signature: style("Signature Strip", "EXIF", 0, { foreground: [17, 23, 28], layout: "strip", logo: true }),
  splitStrip: style("Split Strip", "EXIF", 0, { background: snow, layout: "strip", logo: true }),
  creditStrip: style("Credit Strip", "EXIF", 0, { layout: "strip", logo: true }),
  badgeStrip: style("Badge Strip", "EXIF", 4, { layout: "strip", logo: true }),
  studioPrint: style("Studio Print", "EXIF", 3, { background: snow, layout: "footer", logo: true }),
  dateCard: style("Date Card", "EXIF", 0, { background: cream, font: "serif", layout: "footer", logo: true }),
  specCards: style("Exposure Cards", "EXIF", 4, { layout: "cards", logo: true }),
  paramHeader: style("Camera Header", "EXIF", 3, { background: cream, foreground: [118, 52, 34], position: "top", layout: "header", logo: true }),
  fieldNotes: style("Field Notes", "EXIF", 2, { background: snow, layout: "side", logo: true }),
  ambient: style("Ambient Print", "EXIF", 4, { background: carbon, foreground: snow, layout: "ambient", logo: true }),
  overlay: style("EXIF Overlay", "EXIF", 0, { foreground: snow, size: 2, layout: "overlay" }),
  lowerThird: style("Lower Third", "EXIF", 0, { foreground: snow, size: 3, layout: "overlay", logo: true }),
  insetOverlay: style("Inset Overlay", "EXIF", 2, { foreground: snow, size: 3, layout: "overlay", logo: true }),
  photoCredit: style("Photo Credit", "EXIF", 0, { layout: "strip" }),
  watermark: style("Watermark", "Covers", 0, { foreground: snow, size: 3, layout: "overlay" }),
  brandOverlay: style("Brand Cover", "Covers", 0, { foreground: snow, size: 3, layout: "header", logo: true }),
  centerStamp: style("Center Stamp", "Covers", 0, { foreground: snow, size: 3, layout: "overlay", logo: true }),
  editorial: style("Editorial", "Covers", 2, { background: cream, font: "serif", position: "top", align: "left", layout: "editorial" }),
  verticalTitle: style("Vertical Title", "Covers", 0, { foreground: snow, font: "serif", size: 5, layout: "vertical" }),
  cornerTitle: style("Corner Title", "Covers", 0, { foreground: snow, font: "serif", size: 5, layout: "corners" }),
  triptych: style("Triptych", "Collage", 7, { background: snow, group: 3, layout: "stack" }),
  monoPair: style("Color & Mono", "Collage", 0, { background: carbon, foreground: snow, group: 2, layout: "stack" }),
  diptych: style("Diptych", "Collage", 4, { background: cream, group: 2, layout: "diptych" }),
};

export type Template = keyof typeof templates;

export function defaultFrame(): Frame {
  const { border, background, foreground } = templates.white;
  return {
    template: "white", border, background, foreground, size: 3,
    font: "sans", position: "bottom", align: "center", caption: "", title: "", location: "", credit: "", logoChoice: "auto", logo: null,
    visible: { camera: true, lens: true, focal: true, aperture: true, shutter: true, iso: true, make: true, date: true },
  };
}

export const exifKeys = Object.keys(exifFields) as ExifKey[];
