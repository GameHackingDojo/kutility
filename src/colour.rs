//! Colour helpers: hex strings, RGB <-> HSL, blending and contrast.
//!
//! Two layers are provided. [`Rgb`] is the typed form, and the free functions
//! ([`hex_parse`], [`rotate_hue`], [`blend`], ...) mirror the string-in /
//! string-out style most call sites already use. Both are the same arithmetic;
//! the free functions simply parse and format around it.

#[cfg(feature = "gtk")]
use gtk4 as gtk;

/// A colour with 8 bits per channel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rgb {
  pub r: u8,
  pub g: u8,
  pub b: u8,
}

impl Rgb {
  pub const BLACK: Rgb = Rgb { r: 0, g: 0, b: 0 };
  pub const WHITE: Rgb = Rgb { r: 255, g: 255, b: 255 };

  pub const fn new(r: u8, g: u8, b: u8) -> Self { Self { r, g, b } }

  /// Parse `#RRGGBB` or `RRGGBB`. Malformed input is black, never a panic.
  pub fn parse_hex(s: &str) -> Self {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
      return Self::BLACK;
    }
    let channel = |at: usize| s.get(at..at + 2).and_then(|v| u8::from_str_radix(v, 16).ok()).unwrap_or(0);
    Self { r: channel(0), g: channel(2), b: channel(4) }
  }

  /// `#RRGGBB`, uppercase.
  pub fn to_hex(self) -> String { format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b) }

  pub fn to_hsl(self) -> (f64, f64, f64) { rgb_to_hsl(self.r, self.g, self.b) }

  pub fn from_hsl(h: f64, s: f64, l: f64) -> Self {
    let (r, g, b) = hsl_to_rgb(h, s, l);
    Self { r, g, b }
  }

  pub fn rotate_hue(self, deg: f64) -> Self {
    let (h, s, l) = self.to_hsl();
    Self::from_hsl((h + deg / 360.0).fract(), s, l)
  }

  /// Multiply every channel by `factor`, saturating at the type bounds.
  pub fn dim(self, factor: f64) -> Self {
    let scale = |c: u8| (c as f64 * factor).clamp(0.0, 255.0) as u8;
    Self { r: scale(self.r), g: scale(self.g), b: scale(self.b) }
  }

  pub fn saturate(self, factor: f64) -> Self {
    let (h, s, l) = self.to_hsl();
    Self::from_hsl(h, (s * factor).clamp(0.0, 1.0), l)
  }

  pub fn lighten(self, amount: f64) -> Self {
    let (h, s, l) = self.to_hsl();
    Self::from_hsl(h, s, (l + amount).clamp(0.0, 1.0))
  }

  /// Linear interpolation towards `other`; `t` is clamped to `0.0..=1.0`.
  pub fn blend(self, other: Self, t: f64) -> Self {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f64 * (1.0 - t) + y as f64 * t).round() as u8;
    Self { r: mix(self.r, other.r), g: mix(self.g, other.g), b: mix(self.b, other.b) }
  }

  /// WCAG relative luminance.
  pub fn relative_luminance(self) -> f64 {
    let channel = |c: u8| {
      let c = c as f64 / 255.0;
      if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
  }

  /// WCAG contrast ratio between two colours, from 1.0 to 21.0.
  pub fn contrast_ratio(self, other: Self) -> f64 {
    let (a, b) = (self.relative_luminance(), other.relative_luminance());
    let (hi, lo) = if a > b { (a, b) } else { (b, a) };
    (hi + 0.05) / (lo + 0.05)
  }

  /// Darken along the colour's own hue and saturation until it reaches `min`
  /// contrast against `bg`. Hue survives; only lightness moves.
  pub fn ensure_contrast(self, bg: Rgb, min: f64) -> Self {
    if self.contrast_ratio(bg) >= min {
      return self;
    }
    let (h, s, mut l) = self.to_hsl();
    for _ in 0..100 {
      l = (l - 0.01).max(0.0);
      let candidate = Self::from_hsl(h, s, l);
      if candidate.contrast_ratio(bg) >= min || l <= 0.0 {
        return candidate;
      }
    }
    Self::BLACK
  }
}

#[cfg(feature = "gtk")]
impl Rgb {
  pub fn to_rgba(self) -> gtk::gdk::RGBA {
    gtk::gdk::RGBA::new(self.r as f32 / 255.0, self.g as f32 / 255.0, self.b as f32 / 255.0, 1.0)
  }

  pub fn from_rgba(rgba: &gtk::gdk::RGBA) -> Self {
    let channel = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    Self { r: channel(rgba.red()), g: channel(rgba.green()), b: channel(rgba.blue()) }
  }
}

/// `"#RRGGBB"` -> `(r, g, b)`. Malformed input becomes `(0, 0, 0)`.
pub fn hex_parse(s: &str) -> (u8, u8, u8) {
  let rgb = Rgb::parse_hex(s);
  (rgb.r, rgb.g, rgb.b)
}

/// `(r, g, b)` -> `"#RRGGBB"`.
pub fn hex_fmt(r: u8, g: u8, b: u8) -> String { Rgb::new(r, g, b).to_hex() }

/// RGB -> HSL. Hue is `0.0..1.0` (not degrees), saturation and lightness `0.0..1.0`.
pub fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
  let (r, g, b) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
  let mx = r.max(g).max(b);
  let mn = r.min(g).min(b);
  let l = (mx + mn) / 2.0;
  if mx == mn {
    return (0.0, 0.0, l);
  }
  let d = mx - mn;
  let s = if l > 0.5 { d / (2.0 - mx - mn) } else { d / (mx + mn) };
  let h = if mx == r {
    (g - b) / d + (if g < b { 6.0 } else { 0.0 })
  } else if mx == g {
    (b - r) / d + 2.0
  } else {
    (r - g) / d + 4.0
  };
  (h / 6.0, s, l)
}

/// HSL -> RGB, the inverse of [`rgb_to_hsl`]. Hue is `0.0..1.0`.
pub fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
  if s == 0.0 {
    let v = (l * 255.0).round() as u8;
    return (v, v, v);
  }
  let hue2rgb = |p: f64, q: f64, mut t: f64| {
    if t < 0.0 {
      t += 1.0
    }
    if t > 1.0 {
      t -= 1.0
    }
    if t < 1.0 / 6.0 {
      p + (q - p) * 6.0 * t
    } else if t < 0.5 {
      q
    } else if t < 2.0 / 3.0 {
      p + (q - p) * (2.0 / 3.0 - t) * 6.0
    } else {
      p
    }
  };
  let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
  let p = 2.0 * l - q;
  let r = hue2rgb(p, q, h + 1.0 / 3.0);
  let g = hue2rgb(p, q, h);
  let b = hue2rgb(p, q, h - 1.0 / 3.0);
  ((r * 255.0).round() as u8, (g * 255.0).round() as u8, (b * 255.0).round() as u8)
}

/// Rotate the hue of a hex colour by `deg` degrees.
pub fn rotate_hue(hex: &str, deg: f64) -> String { Rgb::parse_hex(hex).rotate_hue(deg).to_hex() }

/// Scale a hex colour towards black (below `1.0`) or white (above `1.0`).
pub fn dim(hex: &str, factor: f64) -> String { Rgb::parse_hex(hex).dim(factor).to_hex() }

/// Multiply the saturation of a hex colour.
pub fn saturate(hex: &str, factor: f64) -> String { Rgb::parse_hex(hex).saturate(factor).to_hex() }

/// Move a hex colour's lightness by `amount` (`-1.0..=1.0`).
pub fn lighten(hex: &str, amt: f64) -> String { Rgb::parse_hex(hex).lighten(amt).to_hex() }

/// Mix two hex colours; `t == 0.0` is all `a`, `t == 1.0` is all `b`.
pub fn blend(a: &str, b: &str, t: f64) -> String { Rgb::parse_hex(a).blend(Rgb::parse_hex(b), t).to_hex() }

/// WCAG relative luminance of a hex colour.
pub fn relative_luminance(hex: &str) -> f64 { Rgb::parse_hex(hex).relative_luminance() }

/// WCAG contrast ratio between two hex colours.
pub fn contrast_ratio(a: &str, b: &str) -> f64 { Rgb::parse_hex(a).contrast_ratio(Rgb::parse_hex(b)) }

/// Darken a hex colour until it reaches `min` contrast against `bg`.
pub fn ensure_contrast(hex: &str, bg: &str, min: f64) -> String { Rgb::parse_hex(hex).ensure_contrast(Rgb::parse_hex(bg), min).to_hex() }

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn hex_roundtrip_is_uppercase() {
    assert_eq!(Rgb::new(0x8c, 0x18, 0x2c).to_hex(), "#8C182C");
    assert_eq!(hex_parse("#8c182c"), (0x8c, 0x18, 0x2c));
    assert_eq!(hex_fmt(0x8c, 0x18, 0x2c), "#8C182C");
  }

  #[test]
  fn hsl_roundtrip() {
    let original = Rgb::new(0x8c, 0x18, 0x2c);
    let (h, s, l) = original.to_hsl();
    assert_eq!(Rgb::from_hsl(h, s, l), original);
  }

  #[test]
  fn greys_have_no_hue() {
    assert_eq!(rgb_to_hsl(128, 128, 128), (0.0, 0.0, 128.0 / 255.0));
    assert_eq!(hsl_to_rgb(0.0, 0.0, 0.5), (128, 128, 128));
  }

  #[test]
  fn blend_and_contrast() {
    assert_eq!(blend("#000000", "#FFFFFF", 0.5), "#808080");
    assert!((contrast_ratio("#000000", "#FFFFFF") - 21.0).abs() < 0.01);
  }

  #[test]
  fn malformed_hex_is_black() {
    assert_eq!(Rgb::parse_hex("#GG"), Rgb::BLACK);
    assert_eq!(Rgb::parse_hex("#12"), Rgb::BLACK);
  }
}
