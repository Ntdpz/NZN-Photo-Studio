export const exifFields = {
  camera: "Camera model", lens: "Lens model", focal: "Focal length",
  aperture: "Aperture", shutter: "Shutter speed", iso: "ISO",
};

export type ExifKey = keyof typeof exifFields;
export type ExifText = Record<ExifKey, string>;
export type Template = "white" | "black" | "polaroid" | "custom";
export type RGB = [number, number, number];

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

export const templates: Record<Template, { label: string; border: number; background: RGB; foreground: RGB }> = {
  white: { label: "Minimal White", border: 4, background: [255, 255, 255], foreground: [31, 35, 31] },
  black: { label: "Minimal Black", border: 4, background: [24, 25, 24], foreground: [245, 243, 235] },
  polaroid: { label: "Polaroid", border: 5, background: [249, 245, 232], foreground: [48, 43, 34] },
  custom: { label: "Custom Frame", border: 7, background: [218, 230, 220], foreground: [34, 62, 45] },
};

export function defaultFrame(): Frame {
  const { border, background, foreground } = templates.white;
  return {
    template: "white", border, background, foreground, size: 3,
    font: "sans", position: "bottom", align: "center", caption: "",
    visible: { camera: true, lens: true, focal: true, aperture: true, shutter: true, iso: true },
  };
}

export const exifKeys = Object.keys(exifFields) as ExifKey[];
