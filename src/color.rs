//! Pure color model and formatting. No platform code.

use serde::{Deserialize, Serialize};

/// An 8-bit sRGB color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// How a picked color is written to the clipboard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    #[default]
    Hex,
    Rgb,
    Hsl,
}

impl Format {
    pub const ALL: [Format; 3] = [Format::Hex, Format::Rgb, Format::Hsl];

    pub fn label(self) -> &'static str {
        match self {
            Format::Hex => "HEX",
            Format::Rgb => "RGB",
            Format::Hsl => "HSL",
        }
    }
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Builds a color from sRGB components in `0.0..=1.0`, clamping and rounding.
    pub fn from_unit(r: f64, g: f64, b: f64) -> Self {
        let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Self::new(byte(r), byte(g), byte(b))
    }

    /// Hue in degrees (`0..360`), saturation and lightness in percent (`0..=100`), each rounded.
    pub fn to_hsl(self) -> (u16, u8, u8) {
        let r = f64::from(self.r) / 255.0;
        let g = f64::from(self.g) / 255.0;
        let b = f64::from(self.b) / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let l = (max + min) / 2.0;
        if delta == 0.0 {
            return (0, 0, (l * 100.0).round() as u8);
        }
        let s = delta / (1.0 - (2.0 * l - 1.0).abs());
        let h = if max == r {
            ((g - b) / delta).rem_euclid(6.0)
        } else if max == g {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        } * 60.0;
        (
            (h.round() as u16) % 360,
            (s * 100.0).round() as u8,
            (l * 100.0).round() as u8,
        )
    }

    pub fn hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn rgb(self) -> String {
        format!("rgb({}, {}, {})", self.r, self.g, self.b)
    }

    pub fn hsl(self) -> String {
        let (h, s, l) = self.to_hsl();
        format!("hsl({h}, {s}%, {l}%)")
    }

    pub fn format(self, format: Format) -> String {
        match format {
            Format::Hex => self.hex(),
            Format::Rgb => self.rgb(),
            Format::Hsl => self.hsl(),
        }
    }

    /// Menu label for a recent color: `#1E90FF   rgb(30, 144, 255)`.
    pub fn recent_label(self) -> String {
        format!("{}   {}", self.hex(), self.rgb())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DODGER: Rgb = Rgb::new(30, 144, 255);

    #[test]
    fn formats_the_spec_examples() {
        assert_eq!(DODGER.format(Format::Hex), "#1E90FF");
        assert_eq!(DODGER.format(Format::Rgb), "rgb(30, 144, 255)");
        assert_eq!(DODGER.format(Format::Hsl), "hsl(210, 100%, 56%)");
    }

    #[test]
    fn hex_is_zero_padded_uppercase() {
        assert_eq!(Rgb::new(0, 10, 171).hex(), "#000AAB");
    }

    #[test]
    fn greys_have_no_hue_or_saturation() {
        assert_eq!(Rgb::new(0, 0, 0).hsl(), "hsl(0, 0%, 0%)");
        assert_eq!(Rgb::new(255, 255, 255).hsl(), "hsl(0, 0%, 100%)");
        assert_eq!(Rgb::new(128, 128, 128).hsl(), "hsl(0, 0%, 50%)");
    }

    #[test]
    fn primaries_land_on_their_hues() {
        assert_eq!(Rgb::new(255, 0, 0).hsl(), "hsl(0, 100%, 50%)");
        assert_eq!(Rgb::new(0, 255, 0).hsl(), "hsl(120, 100%, 50%)");
        assert_eq!(Rgb::new(0, 0, 255).hsl(), "hsl(240, 100%, 50%)");
        assert_eq!(Rgb::new(255, 255, 0).hsl(), "hsl(60, 100%, 50%)");
    }

    #[test]
    fn hue_wraps_below_zero() {
        // Magenta-ish red: (g - b) is negative, so the hue must wrap to ~330, not go negative.
        assert_eq!(Rgb::new(255, 0, 128).hsl(), "hsl(330, 100%, 50%)");
    }

    #[test]
    fn hue_never_reaches_360() {
        assert_eq!(Rgb::new(255, 0, 1).to_hsl().0, 0);
    }

    #[test]
    fn from_unit_rounds_and_clamps() {
        assert_eq!(Rgb::from_unit(0.0, 0.5, 1.0), Rgb::new(0, 128, 255));
        assert_eq!(Rgb::from_unit(-0.2, 1.7, 0.1176), Rgb::new(0, 255, 30));
    }

    #[test]
    fn recent_label_pairs_hex_and_rgb() {
        assert_eq!(DODGER.recent_label(), "#1E90FF   rgb(30, 144, 255)");
    }
}
