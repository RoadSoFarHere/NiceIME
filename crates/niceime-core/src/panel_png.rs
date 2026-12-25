//! Rasterizer for the Fcitx 5 candidate panel background.
//!
//! Fcitx 5's Classic UI draws panel backgrounds with Cairo and supports PNG
//! images sliced into nine tiles (corners stay crisp while edges/center
//! stretch). To offer configurable rounded corners and a soft drop shadow we
//! generate a small RGBA PNG at runtime — no external image dependency, no
//! SVG/librsvg requirement, works with stock Debian/Ubuntu and Fedora builds
//! of fcitx5.

/// Logical padding around the visible panel body reserved for the drop shadow.
pub const SHADOW_PAD: u32 = 9;
/// Logical size of the stretched center tile of the nine-slice image.
pub const CENTER_TILE: u32 = 12;
/// Nine-slice margins for the highlighted candidate background. These are also
/// the horizontal / vertical expansion applied around the selected candidate
/// in `theme.conf` (`[InputPanel/Highlight/Margin]`).
pub const HIGHLIGHT_MARGIN_X: u32 = 8;
pub const HIGHLIGHT_MARGIN_Y: u32 = 4;
/// Largest corner radius that fits inside the highlight's vertical margin.
/// Together with the 4px panel-to-highlight gap this yields concentric corners
/// at the default panel radius of 8px (outer 8px, inner 4px).
pub const HIGHLIGHT_MAX_RADIUS: u8 = 4;
/// Inset between the panel border and the selected-candidate highlight.
pub const HIGHLIGHT_INSET: u8 = 4;

const BORDER_WIDTH: f64 = 1.0;
const SHADOW_SIGMA: f64 = 3.0;
const SHADOW_OFFSET_Y: f64 = 2.0;
const SHADOW_STRENGTH: f64 = 1.2;

#[derive(Debug, Clone, Copy)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f64,
}

impl Rgba {
    fn opaque(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 1.0 }
    }
}

pub struct PanelArt<'a> {
    pub background: &'a str,
    pub border: &'a str,
    pub shadow: &'a str,
    pub radius: u8,
    pub shadow_enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelMetrics {
    /// Padding from the window edge to the visible panel body.
    pub pad: u32,
    /// Nine-slice corner size (padding + corner radius + 1px safety).
    pub margin: u32,
    /// Logical image dimensions (width == height).
    pub size: u32,
}

pub struct PanelImage {
    pub png: Vec<u8>,
    pub metrics: PanelMetrics,
}

/// Corner radius used by the selected-candidate highlight image. It follows
/// the outer panel radius concentrically (`inner = outer - inset`), capped so
/// the nine-slice image never distorts at the candidate line height.
pub fn highlight_radius(corner_radius: u8) -> u8 {
    let outer = corner_radius.min(8);
    outer
        .saturating_sub(HIGHLIGHT_INSET)
        .min(HIGHLIGHT_MAX_RADIUS)
}

/// Compute the image geometry for a corner radius / shadow combination.
/// Clamped the same way as `SkinSettings::normalize`.
pub fn panel_metrics(radius: u8, shadow_enabled: bool) -> PanelMetrics {
    let radius = radius.min(8) as u32;
    let pad = if shadow_enabled { SHADOW_PAD } else { 0 };
    let margin = pad + radius + 1;
    let size = margin * 2 + CENTER_TILE;
    PanelMetrics { pad, margin, size }
}

/// Parse `#RRGGBB`, `#RGB`, `rgb(...)` or `rgba(...)` into RGBA components.
pub fn parse_color(raw: &str) -> Option<Rgba> {
    let s = raw.trim();
    if let Some(hex) = s.strip_prefix('#') {
        let h = hex.trim();
        if h.len() == 6 || h.len() == 8 {
            let r = u8::from_str_radix(&h[0..2], 16).ok()?;
            let g = u8::from_str_radix(&h[2..4], 16).ok()?;
            let b = u8::from_str_radix(&h[4..6], 16).ok()?;
            let a = if h.len() == 8 {
                u8::from_str_radix(&h[6..8], 16).ok()? as f64 / 255.0
            } else {
                1.0
            };
            return Some(Rgba { r, g, b, a });
        }
        if h.len() == 3 {
            let r = u8::from_str_radix(&h[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&h[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&h[2..3], 16).ok()? * 17;
            return Some(Rgba::opaque(r, g, b));
        }
        return None;
    }
    let lower = s.to_ascii_lowercase();
    let inner = lower
        .strip_prefix("rgba(")
        .or_else(|| lower.strip_prefix("rgb("))?
        .strip_suffix(')')?;
    let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
    if parts.len() < 3 {
        return None;
    }
    let channel = |p: &str| -> Option<u8> {
        if let Some(percent) = p.strip_suffix('%') {
            let v: f64 = percent.trim().parse().ok()?;
            Some((v.clamp(0.0, 100.0) * 2.55).round() as u8)
        } else {
            let v: f64 = p.parse().ok()?;
            Some(v.clamp(0.0, 255.0).round() as u8)
        }
    };
    let r = channel(parts[0])?;
    let g = channel(parts[1])?;
    let b = channel(parts[2])?;
    let a = if parts.len() >= 4 {
        let p = parts[3];
        if let Some(percent) = p.strip_suffix('%') {
            percent.trim().parse::<f64>().ok()? / 100.0
        } else {
            p.parse::<f64>().ok()?
        }
    } else {
        1.0
    };
    Some(Rgba {
        r,
        g,
        b,
        a: a.clamp(0.0, 1.0),
    })
}

fn rounded_rect_sdf(px: f64, py: f64, cx: f64, cy: f64, half_w: f64, half_h: f64, r: f64) -> f64 {
    let r = r.min(half_w).min(half_h).max(0.0);
    let qx = (px - cx).abs() - (half_w - r);
    let qy = (py - cy).abs() - (half_h - r);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - r
}

/// Abramowitz & Stegun 7.1.26 approximation (max error ~1.5e-7).
fn erf_approx(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let y = 1.0
        - (((((1.061_405_429 * t - 1.453_152_027) * t) + 1.421_413_741) * t - 0.284_496_736) * t
            + 0.254_829_592)
            * t
            * (-x * x).exp();
    sign * y
}

fn erfc(x: f64) -> f64 {
    1.0 - erf_approx(x)
}

/// Render the nine-slice panel PNG (RGBA, transparent outside the panel).
pub fn render_panel_png(art: &PanelArt<'_>) -> PanelImage {
    let radius = art.radius.min(8);
    let metrics = panel_metrics(radius, art.shadow_enabled);
    let size = metrics.size;
    let pad = metrics.pad as f64;
    let logical = size as f64;

    let background = parse_color(art.background).unwrap_or(Rgba::opaque(255, 255, 255));
    let border = parse_color(art.border).unwrap_or(Rgba::opaque(200, 200, 200));
    let mut shadow = parse_color(art.shadow).unwrap_or(Rgba {
        r: 0,
        g: 0,
        b: 0,
        a: 0.22,
    });
    shadow.a = (shadow.a * SHADOW_STRENGTH).clamp(0.0, 0.85);

    let cx = logical / 2.0;
    let cy = logical / 2.0;
    let half_w = (logical / 2.0 - pad).max(0.5);
    let half_h = (logical / 2.0 - pad).max(0.5);
    let corner = radius as f64;
    let sigma = SHADOW_SIGMA * std::f64::consts::SQRT_2;

    let mut rgba = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let px = x as f64 + 0.5;
            let py = y as f64 + 0.5;

            // Body coverage (analytic 1px anti-aliasing).
            let db = rounded_rect_sdf(px, py, cx, cy, half_w, half_h, corner);
            let body_cov = (0.5 - db).clamp(0.0, 1.0);
            let inner_cov = (0.5 - (db + BORDER_WIDTH)).clamp(0.0, 1.0).min(body_cov);
            let border_cov = body_cov - inner_cov;

            // Soft drop shadow behind the body.
            let shadow_alpha = if art.shadow_enabled && shadow.a > 0.0 {
                let ds = rounded_rect_sdf(
                    px,
                    py,
                    cx,
                    cy + SHADOW_OFFSET_Y,
                    half_w,
                    half_h,
                    corner,
                );
                let profile = 0.5 * erfc(ds / sigma);
                shadow.a * profile
            } else {
                0.0
            };

            let out_a = body_cov + shadow_alpha * (1.0 - body_cov);
            if out_a <= f64::EPSILON {
                continue;
            }
            let channel = |bg_ch: u8, border_ch: u8, shadow_ch: u8| -> u8 {
                let v = bg_ch as f64 * inner_cov
                    + border_ch as f64 * border_cov
                    + shadow_ch as f64 * shadow_alpha * (1.0 - body_cov);
                (v / out_a).clamp(0.0, 255.0).round() as u8
            };
            let idx = ((y * size + x) * 4) as usize;
            rgba[idx] = channel(background.r, border.r, shadow.r);
            rgba[idx + 1] = channel(background.g, border.g, shadow.g);
            rgba[idx + 2] = channel(background.b, border.b, shadow.b);
            rgba[idx + 3] = (out_a * 255.0).clamp(0.0, 255.0).round() as u8;
        }
    }

    PanelImage {
        png: encode_png(size, size, &rgba),
        metrics,
    }
}

/// Render the selected-candidate highlight nine-slice PNG: a solid rounded
/// rectangle using the theme's highlight background color.
pub fn render_highlight_png(color: &str, radius: u8) -> Vec<u8> {
    let fill = parse_color(color).unwrap_or(Rgba::opaque(255, 255, 255));
    let radius = radius.min(HIGHLIGHT_MAX_RADIUS) as f64;
    let width = HIGHLIGHT_MARGIN_X * 2 + CENTER_TILE;
    let height = HIGHLIGHT_MARGIN_Y * 2 + CENTER_TILE;
    let cx = width as f64 / 2.0;
    let cy = height as f64 / 2.0;
    let half_w = width as f64 / 2.0;
    let half_h = height as f64 / 2.0;
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let px = x as f64 + 0.5;
            let py = y as f64 + 0.5;
            let d = rounded_rect_sdf(px, py, cx, cy, half_w, half_h, radius);
            let cov = (0.5 - d).clamp(0.0, 1.0);
            let idx = ((y * width + x) * 4) as usize;
            rgba[idx] = fill.r;
            rgba[idx + 1] = fill.g;
            rgba[idx + 2] = fill.b;
            rgba[idx + 3] = (fill.a * cov * 255.0).clamp(0.0, 255.0).round() as u8;
        }
    }
    encode_png(width, height, &rgba)
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xedb8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65_521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

fn push_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

/// Minimal PNG encoder: RGBA8, filter 0, DEFLATE stored blocks inside a valid
/// zlib stream. Deterministic and dependency-free.
pub fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    assert_eq!(rgba.len(), (width * height * 4) as usize);
    let mut raw = Vec::with_capacity((width as usize * 5 + 1) * height as usize);
    for row in 0..height as usize {
        raw.push(0); // filter type: None
        let start = row * width as usize * 4;
        raw.extend_from_slice(&rgba[start..start + width as usize * 4]);
    }

    let mut zlib = Vec::with_capacity(raw.len() + raw.len() / 65_535 * 5 + 16);
    zlib.push(0x78); // CMF: deflate, 32K window
    zlib.push(0x01); // FLG: check bits (0x7801 % 31 == 0)
    let mut offset = 0usize;
    while offset < raw.len() {
        let len = (raw.len() - offset).min(65_535);
        let last = offset + len == raw.len();
        zlib.push(if last { 0x01 } else { 0x00 });
        let len_u16 = len as u16;
        zlib.extend_from_slice(&len_u16.to_le_bytes());
        zlib.extend_from_slice(&(!len_u16).to_le_bytes());
        zlib.extend_from_slice(&raw[offset..offset + len]);
        offset += len;
    }
    if raw.is_empty() {
        zlib.extend_from_slice(&[0x01, 0x00, 0x00, 0xff, 0xff]);
    }
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut png = Vec::with_capacity(zlib.len() + 64);
    png.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA, no interlace
    push_chunk(&mut png, b"IHDR", &ihdr);
    push_chunk(&mut png, b"IDAT", &zlib);
    push_chunk(&mut png, b"IEND", &[]);
    png
}

#[cfg(test)]
mod tests {
    use super::*;

    fn art(shadow: bool, radius: u8) -> PanelArt<'static> {
        PanelArt {
            background: "#FFF7E5",
            border: "#E8D2A3",
            shadow: "rgba(73, 48, 10, 0.24)",
            radius,
            shadow_enabled: shadow,
        }
    }

    #[test]
    fn parses_hex_and_rgba_colors() {
        let c = parse_color("#FFF7E5").unwrap();
        assert_eq!((c.r, c.g, c.b, c.a), (255, 247, 229, 1.0));
        let c = parse_color("rgba(73, 48, 10, 0.24)").unwrap();
        assert_eq!((c.r, c.g, c.b), (73, 48, 10));
        assert!((c.a - 0.24).abs() < 1e-9);
        assert!(parse_color("nope").is_none());
    }

    #[test]
    fn metrics_reserve_padding_for_shadow_and_radius() {
        let no_shadow = panel_metrics(8, false);
        assert_eq!(no_shadow.pad, 0);
        assert_eq!(no_shadow.margin, 9);
        assert_eq!(no_shadow.size, 9 * 2 + CENTER_TILE);

        let with_shadow = panel_metrics(8, true);
        assert_eq!(with_shadow.pad, SHADOW_PAD);
        assert_eq!(with_shadow.margin, SHADOW_PAD + 8 + 1);
    }

    #[test]
    fn rendered_png_has_rgba_signature_and_expected_dimensions() {
        let image = render_panel_png(&art(true, 12));
        let metrics = image.metrics;
        assert_eq!(&image.png[..8], &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
        // IHDR data starts at byte 16 (8 signature + 4 length + 4 type).
        let w = u32::from_be_bytes(image.png[16..20].try_into().unwrap());
        let h = u32::from_be_bytes(image.png[20..24].try_into().unwrap());
        assert_eq!((w, h), (metrics.size, metrics.size));
        assert_eq!(image.png[24], 8); // bit depth
        assert_eq!(image.png[25], 6); // RGBA
        assert!(image.png.windows(4).any(|w| w == b"IEND"));
    }

    #[test]
    fn panel_center_is_opaque_and_corners_are_transparent() {
        let image = render_panel_png(&art(true, 12));
        let size = image.metrics.size as usize;
        let raw = {
            // Parse the zlib stream created by encode_png: header (2), stored block(s).
            // Find IDAT chunk.
            let mut pos = 8;
            let mut idat = Vec::new();
            while pos + 8 <= image.png.len() {
                let len = u32::from_be_bytes(image.png[pos..pos + 4].try_into().unwrap()) as usize;
                let kind = &image.png[pos + 4..pos + 8];
                let data = &image.png[pos + 8..pos + 8 + len];
                if kind == b"IDAT" {
                    idat.extend_from_slice(data);
                }
                pos += 12 + len;
            }
            let mut raw = Vec::new();
            let mut p = 2usize;
            loop {
                let header = idat[p];
                let len = u16::from_le_bytes([idat[p + 1], idat[p + 2]]) as usize;
                raw.extend_from_slice(&idat[p + 5..p + 5 + len]);
                p += 5 + len;
                if header & 1 != 0 {
                    break;
                }
            }
            raw
        };
        let pixel = |x: usize, y: usize| -> (u8, u8, u8, u8) {
            let start = y * (1 + size * 4) + 1 + x * 4;
            (raw[start], raw[start + 1], raw[start + 2], raw[start + 3])
        };
        let center = pixel(size / 2, size / 2);
        assert_eq!(center.3, 255);
        assert_eq!((center.0, center.1, center.2), (255, 247, 229));
        let corner = pixel(0, 0);
        assert_eq!(corner.3, 0, "corner should be fully transparent");
        // Shadow below the body: alpha > 0 but < 255 at the bottom padding.
        let shadow_px = pixel(size / 2, size - 2);
        assert!(shadow_px.3 > 0 && shadow_px.3 < 255, "shadow alpha {}", shadow_px.3);
    }

    #[test]
    fn highlight_radius_is_concentric_with_panel_radius() {
        assert_eq!(highlight_radius(0), 0);
        assert_eq!(highlight_radius(2), 0);
        assert_eq!(highlight_radius(4), 0);
        assert_eq!(highlight_radius(6), 2);
        assert_eq!(highlight_radius(8), 4);
        assert_eq!(highlight_radius(12), 4);
    }

    #[test]
    fn highlight_png_is_transparent_at_rounded_corners_and_solid_at_center() {
        let png = render_highlight_png("#F2C76F", 4);
        assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
        let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
        let height = u32::from_be_bytes(png[20..24].try_into().unwrap());
        assert_eq!(width, HIGHLIGHT_MARGIN_X * 2 + CENTER_TILE);
        assert_eq!(height, HIGHLIGHT_MARGIN_Y * 2 + CENTER_TILE);
        // Decode the stored-deflate IDAT to inspect corner/center pixels.
        let mut pos = 8usize;
        let mut idat = Vec::new();
        while pos + 8 <= png.len() {
            let len = u32::from_be_bytes(png[pos..pos + 4].try_into().unwrap()) as usize;
            if &png[pos + 4..pos + 8] == b"IDAT" {
                idat.extend_from_slice(&png[pos + 8..pos + 8 + len]);
            }
            pos += 12 + len;
        }
        let mut raw = Vec::new();
        let mut p = 2usize;
        loop {
            let len = u16::from_le_bytes([idat[p + 1], idat[p + 2]]) as usize;
            raw.extend_from_slice(&idat[p + 5..p + 5 + len]);
            p += 5 + len;
            if idat[p - 5 - len] & 1 != 0 {
                break;
            }
        }
        let w = width as usize;
        let pixel = |x: usize, y: usize| -> (u8, u8, u8, u8) {
            let start = y * (1 + w * 4) + 1 + x * 4;
            (raw[start], raw[start + 1], raw[start + 2], raw[start + 3])
        };
        assert_eq!(pixel(0, 0).3, 0, "corner of rounded highlight must be transparent");
        assert_eq!(pixel(w / 2, height as usize / 2), (242, 199, 111, 255));

        let square = render_highlight_png("#F2C76F", 0);
        let mut pos = 8usize;
        let mut idat = Vec::new();
        while pos + 8 <= square.len() {
            let len = u32::from_be_bytes(square[pos..pos + 4].try_into().unwrap()) as usize;
            if &square[pos + 4..pos + 8] == b"IDAT" {
                idat.extend_from_slice(&square[pos + 8..pos + 8 + len]);
            }
            pos += 12 + len;
        }
        let mut raw = Vec::new();
        let mut p = 2usize;
        loop {
            let len = u16::from_le_bytes([idat[p + 1], idat[p + 2]]) as usize;
            raw.extend_from_slice(&idat[p + 5..p + 5 + len]);
            p += 5 + len;
            if idat[p - 5 - len] & 1 != 0 {
                break;
            }
        }
        let start = 1usize;
        assert_eq!(raw[start + 3], 255, "radius 0 highlight is square and opaque");
    }

    #[test]
    fn shadow_toggle_changes_rendering_geometry() {
        let plain = render_panel_png(&art(false, 8));
        let shadowed = render_panel_png(&art(true, 8));
        assert_eq!(plain.metrics.pad, 0);
        assert_eq!(shadowed.metrics.pad, SHADOW_PAD);
        assert!(shadowed.metrics.margin > plain.metrics.margin);
    }
}
