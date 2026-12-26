use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};
use std::f32::consts::{PI, TAU};

use crate::state::{GameState, CHRONO_QUARTERS, CHRONO_TIDES, COMPASS_LABELS, CONDUIT_SYMBOLS, ORGAN_NOTES, VALVE_NAMES};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum TexId {
    White = 0,
    Brass,
    Copper,
    Cobble,
    Stone,
    Brick,
    Wood,
    Iron,
    Turf,
    GaugeAlpha,
    GaugeBeta,
    GaugeGamma,
    AstrolabeReadout,
    SignArch,
    SignFoundry,
    SignConservatory,
    SignObservatory,
    SignSanctum,
    SignMaster,
    SignVentReset,
    SignPhono,
    SignSoundOrgan,
    ValvePlaque0,
    ValvePlaque1,
    ValvePlaque2,
    ValvePlaque3,
    PipePlaque0,
    PipePlaque1,
    PipePlaque2,
    PipePlaque3,
    CompassN,
    CompassE,
    CompassS,
    CompassW,
    SoftPuff,
    CliffRock,
    Foliage,
    SteamCloud,
    ChronometerDial,
    SignChrono,
    BeaconSeal0,
    BeaconSeal1,
    BeaconSeal2,
    BeaconSeal3,
    VaultSeal0,
    VaultSeal1,
    VaultSeal2,
    VaultSeal3,
    PineFrond,
    PineBark,
    SignLighthouse,
}

impl TexId {
    pub const COUNT: usize = 51;

    pub const fn all() -> [TexId; Self::COUNT] {
        [
            Self::White,
            Self::Brass,
            Self::Copper,
            Self::Cobble,
            Self::Stone,
            Self::Brick,
            Self::Wood,
            Self::Iron,
            Self::Turf,
            Self::GaugeAlpha,
            Self::GaugeBeta,
            Self::GaugeGamma,
            Self::AstrolabeReadout,
            Self::SignArch,
            Self::SignFoundry,
            Self::SignConservatory,
            Self::SignObservatory,
            Self::SignSanctum,
            Self::SignMaster,
            Self::SignVentReset,
            Self::SignPhono,
            Self::SignSoundOrgan,
            Self::ValvePlaque0,
            Self::ValvePlaque1,
            Self::ValvePlaque2,
            Self::ValvePlaque3,
            Self::PipePlaque0,
            Self::PipePlaque1,
            Self::PipePlaque2,
            Self::PipePlaque3,
            Self::CompassN,
            Self::CompassE,
            Self::CompassS,
            Self::CompassW,
            Self::SoftPuff,
            Self::CliffRock,
            Self::Foliage,
            Self::SteamCloud,
            Self::ChronometerDial,
            Self::SignChrono,
            Self::BeaconSeal0,
            Self::BeaconSeal1,
            Self::BeaconSeal2,
            Self::BeaconSeal3,
            Self::VaultSeal0,
            Self::VaultSeal1,
            Self::VaultSeal2,
            Self::VaultSeal3,
            Self::PineFrond,
            Self::PineBark,
            Self::SignLighthouse,
        ]
    }
}

pub struct TextureSet {
    pub width: u32,
    pub height: u32,
    pub albedo: Vec<u8>,
    pub normal: Vec<u8>,
}

// Fast tileable hash & noise helpers
#[inline]
fn hash2(ix: i32, iy: i32, period: i32, seed: u32) -> f32 {
    let x = ix.rem_euclid(period) as u32;
    let y = iy.rem_euclid(period) as u32;
    let mut h = x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263) ^ seed.wrapping_mul(1442695041);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    (h & 0x00ff_ffff) as f32 / 16_777_215.0
}

#[inline]
fn smooth_t(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn tile_noise(u: f32, v: f32, period: i32, seed: u32) -> f32 {
    let x = u * period as f32;
    let y = v * period as f32;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = smooth_t(x - ix as f32);
    let fy = smooth_t(y - iy as f32);
    let a = hash2(ix, iy, period, seed);
    let b = hash2(ix + 1, iy, period, seed);
    let c = hash2(ix, iy + 1, period, seed);
    let d = hash2(ix + 1, iy + 1, period, seed);
    lerp(lerp(a, b, fx), lerp(c, d, fx), fy)
}

fn tile_fbm(u: f32, v: f32, base_period: i32, octaves: u32, seed: u32) -> f32 {
    let mut sum = 0.0_f32;
    let mut amp = 0.5_f32;
    let mut norm = 0.0_f32;
    let mut p = base_period;
    for o in 0..octaves {
        sum += amp * tile_noise(u, v, p, seed.wrapping_add(o * 97));
        norm += amp;
        amp *= 0.5;
        p *= 2;
    }
    sum / norm.max(1e-5)
}

/// Tileable Voronoi returning (dist_to_nearest, dist_to_edge, cell_hash)
fn tile_voronoi(u: f32, v: f32, cells: i32, seed: u32) -> (f32, f32, f32) {
    let x = u * cells as f32;
    let y = v * cells as f32;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;

    let mut d1 = 1e9_f32;
    let mut d2 = 1e9_f32;
    let mut id = 0.0_f32;
    let mut c1x = 0.0_f32;
    let mut c1y = 0.0_f32;

    for oy in -1..=1 {
        for ox in -1..=1 {
            let cx = ix + ox;
            let cy = iy + oy;
            let px = ox as f32 + 0.14 + hash2(cx, cy, cells, seed) * 0.72;
            let py = oy as f32 + 0.14 + hash2(cx, cy, cells, seed.wrapping_add(53)) * 0.72;
            let dx = px - fx;
            let dy = py - fy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < d1 {
                d2 = d1;
                d1 = dist;
                id = hash2(cx, cy, cells, seed.wrapping_add(131));
                c1x = px;
                c1y = py;
            } else if dist < d2 {
                d2 = dist;
            }
        }
    }
    let _ = (c1x, c1y);
    let edge = (d2 - d1).max(0.0);
    (d1, edge, id)
}

/// Convert a tileable heightfield into a smooth tangent-space RGBA8 normal map (Sobel filter).
fn height_to_normal(heights: &[f32], w: u32, h: u32, strength: f32) -> Vec<u8> {
    let mut out = vec![0u8; (w * h * 4) as usize];
    let sample = |x: i32, y: i32| -> f32 {
        let sx = x.rem_euclid(w as i32) as u32;
        let sy = y.rem_euclid(h as i32) as u32;
        heights[(sy * w + sx) as usize]
    };
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let tl = sample(x - 1, y - 1);
            let tc = sample(x, y - 1);
            let tr = sample(x + 1, y - 1);
            let ml = sample(x - 1, y);
            let mr = sample(x + 1, y);
            let bl = sample(x - 1, y + 1);
            let bc = sample(x, y + 1);
            let br = sample(x + 1, y + 1);

            let dx = (tr + 2.0 * mr + br - tl - 2.0 * ml - bl) * strength;
            let dy = (bl + 2.0 * bc + br - tl - 2.0 * tc - tr) * strength;
            let len = (dx * dx + dy * dy + 1.0).sqrt();
            let nx = (-dx / len) * 0.5 + 0.5;
            let ny = (-dy / len) * 0.5 + 0.5;
            let nz = (1.0 / len) * 0.5 + 0.5;

            let idx = ((y as u32 * w + x as u32) * 4) as usize;
            let cavity = sample(x, y).clamp(0.0, 1.0);
            out[idx] = (nx.clamp(0.0, 1.0) * 255.0) as u8;
            out[idx + 1] = (ny.clamp(0.0, 1.0) * 255.0) as u8;
            out[idx + 2] = (nz.clamp(0.0, 1.0) * 255.0) as u8;
            out[idx + 3] = (cavity * 255.0).round() as u8;
        }
    }
    out
}

fn flat_normal(w: u32, h: u32) -> Vec<u8> {
    [128u8, 128, 255, 204].repeat((w * h) as usize)
}

#[inline]
fn to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Generates a full 2x2 box-downsampled mipmap pyramid down to 1x1.
/// For normal maps, vectors are re-normalized at every mip level so specular AA stays accurate.
pub fn build_mipmaps(w: u32, h: u32, base: &[u8], is_normal: bool) -> Vec<(u32, u32, Vec<u8>)> {
    let mut levels = Vec::new();
    levels.push((w, h, base.to_vec()));
    let mut cw = w;
    let mut ch = h;
    while cw > 1 || ch > 1 {
        let nw = (cw / 2).max(1);
        let nh = (ch / 2).max(1);
        let prev = &levels.last().unwrap().2;
        let mut next = vec![0u8; (nw * nh * 4) as usize];
        for y in 0..nh {
            for x in 0..nw {
                let x0 = (x * 2).min(cw - 1);
                let x1 = (x0 + 1).min(cw - 1);
                let y0 = (y * 2).min(ch - 1);
                let y1 = (y0 + 1).min(ch - 1);
                let mut acc = [0.0_f32; 4];
                for &(sx, sy) in &[(x0, y0), (x1, y0), (x0, y1), (x1, y1)] {
                    let i = ((sy * cw + sx) * 4) as usize;
                    for c in 0..4 {
                        acc[c] += prev[i + c] as f32;
                    }
                }
                let out_i = ((y * nw + x) * 4) as usize;
                if is_normal {
                    let nx = acc[0] * (0.25 / 255.0) * 2.0 - 1.0;
                    let ny = acc[1] * (0.25 / 255.0) * 2.0 - 1.0;
                    let nz = acc[2] * (0.25 / 255.0) * 2.0 - 1.0;
                    let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-5);
                    next[out_i] = to_u8(nx / len * 0.5 + 0.5);
                    next[out_i + 1] = to_u8(ny / len * 0.5 + 0.5);
                    next[out_i + 2] = to_u8(nz / len * 0.5 + 0.5);
                    next[out_i + 3] = (acc[3] * 0.25).round().clamp(0.0, 255.0) as u8;
                } else {
                    for c in 0..4 {
                        next[out_i + c] = (acc[c] * 0.25).round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }
        levels.push((nw, nh, next));
        cw = nw;
        ch = nh;
    }
    levels
}

/// Generates a mipmap pyramid for alpha-cutout foliage that preserves the level-0
/// silhouette coverage (fraction of texels with alpha >= 112) and weights RGB by alpha
/// so distant spruce boughs stay lush instead of thinning away or darkening.
pub fn build_mipmaps_alpha_coverage(w: u32, h: u32, base: &[u8]) -> Vec<(u32, u32, Vec<u8>)> {
    let thresh = 112.0_f32;
    let total0 = (w * h).max(1) as f32;
    let target_cov = base
        .chunks_exact(4)
        .filter(|px| px[3] as f32 >= thresh)
        .count() as f32
        / total0;

    let mut levels = Vec::new();
    levels.push((w, h, base.to_vec()));
    let mut cw = w;
    let mut ch = h;
    while cw > 1 || ch > 1 {
        let nw = (cw / 2).max(1);
        let nh = (ch / 2).max(1);
        let prev = &levels.last().unwrap().2;
        let mut next = vec![0u8; (nw * nh * 4) as usize];
        let mut raw_alphas = vec![0.0_f32; (nw * nh) as usize];
        for y in 0..nh {
            for x in 0..nw {
                let x0 = (x * 2).min(cw - 1);
                let x1 = (x0 + 1).min(cw - 1);
                let y0 = (y * 2).min(ch - 1);
                let y1 = (y0 + 1).min(ch - 1);
                let mut w_rgb = [0.0_f32; 3];
                let mut w_sum = 0.0_f32;
                let mut f_rgb = [0.0_f32; 3];
                let mut a_sum = 0.0_f32;
                for &(sx, sy) in &[(x0, y0), (x1, y0), (x0, y1), (x1, y1)] {
                    let i = ((sy * cw + sx) * 4) as usize;
                    let a = prev[i + 3] as f32;
                    a_sum += a;
                    for c in 0..3 {
                        let v = prev[i + c] as f32;
                        f_rgb[c] += v;
                        if a > 0.0 {
                            w_rgb[c] += v * a;
                        }
                    }
                    if a > 0.0 {
                        w_sum += a;
                    }
                }
                let out_idx = (y * nw + x) as usize;
                let out_i = out_idx * 4;
                if w_sum > 0.0 {
                    for c in 0..3 {
                        next[out_i + c] = (w_rgb[c] / w_sum).round().clamp(0.0, 255.0) as u8;
                    }
                } else {
                    for c in 0..3 {
                        next[out_i + c] = (f_rgb[c] * 0.25).round().clamp(0.0, 255.0) as u8;
                    }
                }
                raw_alphas[out_idx] = a_sum * 0.25;
            }
        }

        let mut lo = 0.8_f32;
        let mut hi = 3.2_f32;
        let total = (nw * nh).max(1) as f32;
        for _ in 0..8 {
            let mid = (lo + hi) * 0.5;
            let cov = raw_alphas.iter().filter(|&&a| (a * mid).min(255.0) >= thresh).count() as f32 / total;
            if cov < target_cov {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let scale = (lo + hi) * 0.5;
        for (idx, &raw_a) in raw_alphas.iter().enumerate() {
            next[idx * 4 + 3] = (raw_a * scale).round().clamp(0.0, 255.0) as u8;
        }

        levels.push((nw, nh, next));
        cw = nw;
        ch = nh;
    }
    levels
}

// --- Smooth TrueType Anti-Aliased Rendering (via ab_glyph + cached epaint_default_fonts) ---
fn blend_px(buf: &mut [u8], w: u32, h: u32, x: i32, y: i32, rgb: [u8; 3], alpha: f32) {
    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
        return;
    }
    let a = alpha.clamp(0.0, 1.0);
    let idx = ((y as u32 * w + x as u32) * 4) as usize;
    for c in 0..3 {
        buf[idx + c] = (buf[idx + c] as f32 * (1.0 - a) + rgb[c] as f32 * a).round() as u8;
    }
    buf[idx + 3] = 255;
}

fn fill_rect(buf: &mut [u8], w: u32, h: u32, x0: i32, y0: i32, rw: i32, rh: i32, rgba: [u8; 4]) {
    let xe = (x0 + rw).min(w as i32);
    let ye = (y0 + rh).min(h as i32);
    for y in y0.max(0)..ye {
        for x in x0.max(0)..xe {
            let idx = ((y as u32 * w + x as u32) * 4) as usize;
            buf[idx..idx + 4].copy_from_slice(&rgba);
        }
    }
}

fn stroke_rect(buf: &mut [u8], w: u32, h: u32, x0: i32, y0: i32, rw: i32, rh: i32, thick: i32, rgba: [u8; 4]) {
    fill_rect(buf, w, h, x0, y0, rw, thick, rgba);
    fill_rect(buf, w, h, x0, y0 + rh - thick, rw, thick, rgba);
    fill_rect(buf, w, h, x0, y0, thick, rh, rgba);
    fill_rect(buf, w, h, x0 + rw - thick, y0, thick, rh, rgba);
}

fn draw_aa_line(buf: &mut [u8], w: u32, h: u32, x0: f32, y0: f32, x1: f32, y1: f32, width_px: f32, rgb: [u8; 3]) {
    let pad = (width_px * 0.5 + 2.0).ceil() as i32;
    let min_x = x0.min(x1).floor() as i32 - pad;
    let max_x = x0.max(x1).ceil() as i32 + pad;
    let min_y = y0.min(y1).floor() as i32 - pad;
    let max_y = y0.max(y1).ceil() as i32 + pad;
    let vx = x1 - x0;
    let vy = y1 - y0;
    let l2 = (vx * vx + vy * vy).max(1e-6);
    let half_w = width_px * 0.5;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let t = (((x as f32 - x0) * vx + (y as f32 - y0) * vy) / l2).clamp(0.0, 1.0);
            let px = x0 + vx * t;
            let py = y0 + vy * t;
            let d = (x as f32 - px).hypot(y as f32 - py);
            let cov = (half_w + 0.65 - d).clamp(0.0, 1.0);
            if cov > 0.001 {
                blend_px(buf, w, h, x, y, rgb, cov);
            }
        }
    }
}

fn draw_ttf_centered(
    buf: &mut [u8],
    w: u32,
    h: u32,
    font_bytes: &[u8],
    text: &str,
    cy: f32,
    max_px: f32,
    max_width: f32,
    rgb: [u8; 3],
    tracking: f32,
) {
    let Ok(font) = FontRef::try_from_slice(font_bytes) else { return };
    if text.is_empty() {
        return;
    }

    let measure = |px: f32| -> f32 {
        let sf = font.as_scaled(PxScale::from(px));
        let mut width = 0.0_f32;
        for (i, ch) in text.chars().enumerate() {
            width += sf.h_advance(font.glyph_id(ch));
            if i + 1 < text.len() {
                width += tracking * (px / 64.0);
            }
        }
        width
    };

    let mut px = max_px;
    let raw_w = measure(px);
    if raw_w > max_width && raw_w > 1.0 {
        px *= max_width / raw_w;
    }

    let scale = PxScale::from(px);
    let sf = font.as_scaled(scale);
    let tw = measure(px);
    let mut cursor_x = (w as f32 - tw) * 0.5;
    let baseline = cy + (sf.ascent() + sf.descent()) * 0.42;

    for ch in text.chars() {
        let gid = font.glyph_id(ch);
        let glyph = gid.with_scale_and_position(scale, point(cursor_x, baseline));
        if let Some(outlined) = font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            outlined.draw(|gx, gy, cov| {
                let x = bounds.min.x as i32 + gx as i32;
                let y = bounds.min.y as i32 + gy as i32;
                blend_px(buf, w, h, x, y, rgb, cov);
            });
        }
        cursor_x += sf.h_advance(gid) + tracking * (px / 64.0);
    }
}

fn draw_ttf_at(buf: &mut [u8], w: u32, h: u32, font_bytes: &[u8], text: &str, cx: f32, cy: f32, px: f32, rgb: [u8; 3]) {
    let Ok(font) = FontRef::try_from_slice(font_bytes) else { return };
    let scale = PxScale::from(px);
    let sf = font.as_scaled(scale);
    let tw: f32 = text.chars().map(|c| sf.h_advance(font.glyph_id(c))).sum();
    let mut cursor_x = cx - tw * 0.5;
    let baseline = cy + (sf.ascent() + sf.descent()) * 0.42;
    for ch in text.chars() {
        let gid = font.glyph_id(ch);
        let glyph = gid.with_scale_and_position(scale, point(cursor_x, baseline));
        if let Some(outlined) = font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            outlined.draw(|gx, gy, cov| {
                blend_px(buf, w, h, bounds.min.x as i32 + gx as i32, bounds.min.y as i32 + gy as i32, rgb, cov);
            });
        }
        cursor_x += sf.h_advance(gid);
    }
}

// --- High-Realism Continuous Procedural PBR Texture Sets (Albedo + Normal Map) ---

fn make_brass() -> TextureSet {
    let (w, h) = (512u32, 512u32);
    let mut albedo = vec![0u8; (w * h * 4) as usize];
    let mut heights = vec![0.5_f32; (w * h) as usize];
    for y in 0..h {
        let v = y as f32 / h as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;
            // Fine directional lathe-brushing + subtle champagne-bronze micro-tarnish (zero harsh seam grooves!)
            let brush = tile_fbm(u * 0.4, v * 12.0, 8, 4, 11) * 0.62 + tile_noise(u, v * 4.0, 48, 17) * 0.38;
            let tarnish = tile_fbm(u, v, 5, 4, 29);
            let micro = tile_noise(u, v, 64, 37);

            let r = lerp(0.58, 0.81, brush * 0.58 + (1.0 - tarnish) * 0.32 + micro * 0.10);
            let g = lerp(0.45, 0.66, brush * 0.55 + (1.0 - tarnish) * 0.35 + micro * 0.10);
            let b = lerp(0.24, 0.38, brush * 0.50 + (1.0 - tarnish) * 0.38 + micro * 0.12);
            let i = (y * w + x) as usize;
            heights[i] = 0.54 + (brush - 0.5) * 0.10 + (micro - 0.5) * 0.05 - (tarnish * 0.08);
            albedo[i * 4] = to_u8(r);
            albedo[i * 4 + 1] = to_u8(g);
            albedo[i * 4 + 2] = to_u8(b);
            albedo[i * 4 + 3] = 255;
        }
    }
    let normal = height_to_normal(&heights, w, h, 1.45);
    TextureSet { width: w, height: h, albedo, normal }
}

fn make_iron() -> TextureSet {
    let (w, h) = (512u32, 512u32);
    let mut albedo = vec![0u8; (w * h * 4) as usize];
    let mut heights = vec![0.5_f32; (w * h) as usize];
    for y in 0..h {
        let v = y as f32 / h as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;
            let brush = tile_fbm(u * 0.6, v * 6.0, 6, 4, 41);
            let grain = tile_fbm(u, v, 12, 3, 59);
            let shade = lerp(0.18, 0.34, brush * 0.55 + grain * 0.45);
            let i = (y * w + x) as usize;
            heights[i] = 0.5 + (grain - 0.5) * 0.14 + (brush - 0.5) * 0.08;
            albedo[i * 4] = to_u8(shade * 0.96);
            albedo[i * 4 + 1] = to_u8(shade * 1.00);
            albedo[i * 4 + 2] = to_u8(shade * 1.08);
            albedo[i * 4 + 3] = 255;
        }
    }
    let normal = height_to_normal(&heights, w, h, 1.4);
    TextureSet { width: w, height: h, albedo, normal }
}

fn make_copper() -> TextureSet {
    let (w, h) = (512u32, 512u32);
    let mut albedo = vec![0u8; (w * h * 4) as usize];
    let mut heights = vec![0.5_f32; (w * h) as usize];
    for y in 0..h {
        let v = y as f32 / h as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;
            // Authentic hammered Victorian bronze-copper with 100% tileable organic verdigris mineral streaks
            let warp = (tile_fbm(u, v, 4, 3, 67) - 0.5) * 0.08;
            let streak = tile_fbm(u * 3.0 + warp, v * 0.5, 4, 4, 71);
            let macro_ox = tile_fbm(u, v, 5, 3, 79);
            let patina_mask = smooth_t(((streak * 0.65 + macro_ox * 0.35 - 0.44) / 0.34).clamp(0.0, 1.0));
            let hammer = tile_fbm(u, v, 20, 3, 83);
            let micro = tile_noise(u, v, 48, 89);

            // Dark warm bronze-brown hammered base -> delicate mineral teal-green verdigris streaks
            let base_r = lerp(0.28, 0.46, hammer * 0.65 + micro * 0.35);
            let base_g = lerp(0.18, 0.29, hammer * 0.65 + micro * 0.35);
            let base_b = lerp(0.12, 0.19, hammer * 0.65 + micro * 0.35);

            let verd_r = lerp(0.21, 0.33, micro);
            let verd_g = lerp(0.41, 0.54, hammer);
            let verd_b = lerp(0.36, 0.48, hammer);

            let r = lerp(base_r, verd_r, patina_mask * 0.78);
            let g = lerp(base_g, verd_g, patina_mask * 0.78);
            let b = lerp(base_b, verd_b, patina_mask * 0.78);
            let i = (y * w + x) as usize;
            heights[i] = 0.54 + (hammer - 0.5) * 0.16 + (micro - 0.5) * 0.06 - patina_mask * 0.12;
            albedo[i * 4] = to_u8(r);
            albedo[i * 4 + 1] = to_u8(g);
            albedo[i * 4 + 2] = to_u8(b);
            albedo[i * 4 + 3] = 255;
        }
    }
    let normal = height_to_normal(&heights, w, h, 2.0);
    TextureSet { width: w, height: h, albedo, normal }
}

fn make_cobble() -> TextureSet {
    let (w, h) = (512u32, 512u32);
    let mut albedo = vec![0u8; (w * h * 4) as usize];
    let mut heights = vec![0.0_f32; (w * h) as usize];
    for y in 0..h {
        let v = y as f32 / h as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;
            let warp_u = u + (tile_fbm(u, v, 4, 3, 101) - 0.5) * 0.032;
            let warp_v = v + (tile_fbm(u, v, 4, 3, 107) - 0.5) * 0.032;
            let (_d1, edge, cid) = tile_voronoi(warp_u, warp_v, 7, 113);
            let grain = tile_fbm(u, v, 14, 4, 127);
            let speckle = tile_noise(u, v, 64, 139);
            let moss_n = smooth_t(((tile_fbm(u, v, 6, 3, 149) - 0.48) / 0.32).clamp(0.0, 1.0));

            // Natural weathered flagstones with pale sandy grit mortar & mossy edges (no black ink outlines)
            let stone_mask = smooth_t(((edge - 0.025) / 0.075).clamp(0.0, 1.0));
            let bevel = smooth_t((edge / 0.20).clamp(0.0, 1.0));
            let h_val = stone_mask * (0.58 + 0.32 * bevel + (grain - 0.5) * 0.14 + (speckle - 0.5) * 0.06)
                + (1.0 - stone_mask) * (0.16 + speckle * 0.08);

            let tone = lerp(0.36, 0.57, cid * 0.55 + grain * 0.45) * lerp(0.90, 1.08, speckle);
            let warm = (cid - 0.5) * 0.07;
            let sr = tone + warm;
            let sg = tone + warm * 0.45;
            let sb = tone - warm * 0.35;

            let sand = lerp(0.28, 0.38, grain * 0.6 + speckle * 0.4);
            let mr = lerp(sand + 0.02, 0.17, moss_n * 0.65);
            let mg = lerp(sand + 0.01, 0.26, moss_n * 0.65);
            let mb = lerp(sand - 0.03, 0.12, moss_n * 0.65);

            let i = (y * w + x) as usize;
            heights[i] = h_val;
            albedo[i * 4] = to_u8(lerp(mr, sr, stone_mask));
            albedo[i * 4 + 1] = to_u8(lerp(mg, sg, stone_mask));
            albedo[i * 4 + 2] = to_u8(lerp(mb, sb, stone_mask));
            albedo[i * 4 + 3] = 255;
        }
    }
    let normal = height_to_normal(&heights, w, h, 3.6);
    TextureSet { width: w, height: h, albedo, normal }
}

fn make_stone() -> TextureSet {
    let (w, h) = (512u32, 512u32);
    let mut albedo = vec![0u8; (w * h * 4) as usize];
    let mut heights = vec![0.5_f32; (w * h) as usize];
    for y in 0..h {
        let v = y as f32 / h as f32;
        let row = (v * 6.0).floor() as i32;
        let rv = (v * 6.0).fract();
        for x in 0..w {
            let u = x as f32 / w as f32;
            // Subtle chiseled domain warp so ashlar limestone courses look hand-dressed, not CAD-drawn
            let chip = (tile_fbm(u, v, 12, 3, 203) - 0.5) * 0.014;
            let u_off = u + if row % 2 == 1 { 0.5 / 3.0 } else { 0.0 };
            let col = (u_off * 3.0).floor() as i32;
            let ru = (u_off * 3.0).fract();

            let ex = (ru.min(1.0 - ru) + chip).max(0.0);
            let ey = (rv.min(1.0 - rv) + chip).max(0.0);
            let block_mask = smooth_t((ex / 0.020).clamp(0.0, 1.0)) * smooth_t((ey / 0.036).clamp(0.0, 1.0));
            let bevel = smooth_t((ex / 0.055).clamp(0.0, 1.0)) * smooth_t((ey / 0.095).clamp(0.0, 1.0));
            let cid = hash2(col, row, 12, 211);
            let weather = tile_fbm(u, v, 8, 5, 223);
            let pit = tile_noise(u, v, 48, 227);
            let lichen = smooth_t(((tile_fbm(u, v, 5, 3, 229) - 0.62) / 0.26).clamp(0.0, 1.0));

            let base = lerp(0.42, 0.60, cid * 0.45 + weather * 0.45 + pit * 0.10);
            let cool_warm = (cid - 0.5) * 0.05;
            let sr = lerp(base + 0.03 + cool_warm, 0.27, lichen * 0.42);
            let sg = lerp(base + 0.01 + cool_warm * 0.4, 0.34, lichen * 0.42);
            let sb = lerp(base - 0.03 - cool_warm * 0.5, 0.22, lichen * 0.42);

            // Pale dusty coastal lime-sand mortar (cavity shading handles depth darkening naturally!)
            let mr = lerp(0.35, 0.42, pit);
            let mg = lerp(0.34, 0.40, pit);
            let mb = lerp(0.30, 0.36, pit);

            let i = (y * w + x) as usize;
            heights[i] = block_mask * (0.58 + 0.24 * bevel + (weather - 0.5) * 0.18 + (pit - 0.5) * 0.08)
                + (1.0 - block_mask) * (0.20 + pit * 0.06);
            albedo[i * 4] = to_u8(lerp(mr, sr, block_mask));
            albedo[i * 4 + 1] = to_u8(lerp(mg, sg, block_mask));
            albedo[i * 4 + 2] = to_u8(lerp(mb, sb, block_mask));
            albedo[i * 4 + 3] = 255;
        }
    }
    let normal = height_to_normal(&heights, w, h, 2.8);
    TextureSet { width: w, height: h, albedo, normal }
}

fn make_brick() -> TextureSet {
    let (w, h) = (512u32, 512u32);
    let mut albedo = vec![0u8; (w * h * 4) as usize];
    let mut heights = vec![0.2_f32; (w * h) as usize];
    for y in 0..h {
        let v = y as f32 / h as f32;
        let row = (v * 12.0).floor() as i32;
        let rv = (v * 12.0).fract();
        for x in 0..w {
            let u = x as f32 / w as f32;
            let u_off = u + if row % 2 == 1 { 0.5 / 6.0 } else { 0.0 };
            let col = (u_off * 6.0).floor() as i32;
            let ru = (u_off * 6.0).fract();

            let ex = ru.min(1.0 - ru);
            let ey = rv.min(1.0 - rv);
            let brick_m = smooth_t((ex / 0.032).clamp(0.0, 1.0)) * smooth_t((ey / 0.068).clamp(0.0, 1.0));
            let cid = hash2(col, row, 24, 307);
            let grit = tile_fbm(u, v, 16, 4, 313);
            let soot = tile_fbm(u, v, 4, 3, 331);

            let br = lerp(0.36, 0.58, cid * 0.65 + grit * 0.35) * lerp(0.68, 1.08, soot);
            let bg = lerp(0.14, 0.25, cid * 0.5 + grit * 0.5) * lerp(0.68, 1.08, soot);
            let bb = lerp(0.09, 0.16, cid * 0.4 + grit * 0.6) * lerp(0.70, 1.06, soot);

            let mortar = lerp(0.19, 0.30, grit);
            let i = (y * w + x) as usize;
            heights[i] = brick_m * (0.7 + (grit - 0.5) * 0.22) + (1.0 - brick_m) * 0.12;
            albedo[i * 4] = to_u8(lerp(mortar + 0.02, br, brick_m));
            albedo[i * 4 + 1] = to_u8(lerp(mortar, bg, brick_m));
            albedo[i * 4 + 2] = to_u8(lerp(mortar - 0.02, bb, brick_m));
            albedo[i * 4 + 3] = 255;
        }
    }
    let normal = height_to_normal(&heights, w, h, 3.2);
    TextureSet { width: w, height: h, albedo, normal }
}

fn make_wood() -> TextureSet {
    let (w, h) = (512u32, 512u32);
    let mut albedo = vec![0u8; (w * h * 4) as usize];
    let mut heights = vec![0.5_f32; (w * h) as usize];
    for y in 0..h {
        let v = y as f32 / h as f32;
        let plank = (v * 6.0).floor() as i32;
        let pv = (v * 6.0).fract();
        let pid = hash2(plank, 0, 12, 401);
        let knot_u = 0.18 + hash2(plank, 3, 12, 443) * 0.64;
        let knot_v = 0.28 + hash2(plank, 7, 12, 457) * 0.44;
        for x in 0..w {
            let u = x as f32 / w as f32;
            let ey = pv.min(1.0 - pv);
            let seam = smooth_t((ey / 0.022).clamp(0.0, 1.0));
            let kd = ((u - knot_u) * 2.2).hypot(pv - knot_v);
            let knot_bump = (1.0 - smooth_t((kd / 0.14).clamp(0.0, 1.0))) * 0.35;
            let warp = tile_fbm(u, v * 2.0, 4, 4, 419 + plank as u32 * 13) + knot_bump;
            let ring = (((pv * 11.0 + warp * 4.8 + pid * 3.0) * TAU).sin() * 0.5 + 0.5).powf(0.85);
            let fine = tile_fbm(u * 2.0, v * 20.0, 8, 3, 431);
            // Recessed iron nail heads near plank ends
            let end_u = u.min(1.0 - u);
            let nail_d = ((end_u - 0.045) * 6.0).hypot((pv - 0.22).abs().min((pv - 0.78).abs()));
            let nail = 1.0 - smooth_t((nail_d / 0.045).clamp(0.0, 1.0));

            // Salt-weathered maritime oak/cedar palette (desaturated realism)
            let tone = lerp(0.76, 1.14, pid) * lerp(0.80, 1.10, ring * 0.55 + fine * 0.45);
            let salt = lerp(0.85, 1.0, seam);
            let r = lerp(0.32 * tone * salt, 0.14, nail * 0.85);
            let g = lerp(0.24 * tone * salt, 0.14, nail * 0.85);
            let b = lerp(0.17 * tone * salt, 0.15, nail * 0.85);

            let i = (y * w + x) as usize;
            heights[i] = seam * (0.58 + (ring - 0.5) * 0.13 + (fine - 0.5) * 0.10 - knot_bump * 0.3) - nail * 0.25;
            albedo[i * 4] = to_u8(r);
            albedo[i * 4 + 1] = to_u8(g);
            albedo[i * 4 + 2] = to_u8(b);
            albedo[i * 4 + 3] = 255;
        }
    }
    let normal = height_to_normal(&heights, w, h, 2.3);
    TextureSet { width: w, height: h, albedo, normal }
}

fn make_turf() -> TextureSet {
    let (w, h) = (512u32, 512u32);
    let mut albedo = vec![0u8; (w * h * 4) as usize];
    let mut heights = vec![0.5_f32; (w * h) as usize];
    for y in 0..h {
        let v = y as f32 / h as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;
            let macro_n = tile_fbm(u, v, 5, 5, 503);
            let blade = tile_fbm(u * 3.0, v * 0.9, 28, 3, 521);
            let wisp = smooth_t(((tile_fbm(u, v, 10, 3, 541) - 0.58) / 0.28).clamp(0.0, 1.0));
            let peat = smooth_t(((tile_fbm(u, v, 7, 3, 557) - 0.64) / 0.24).clamp(0.0, 1.0));
            // Muted coastal turf: damp olive-green, dry golden fescue wisps, dark peat flecks
            let mut r = lerp(0.14, 0.28, macro_n * 0.60 + blade * 0.40);
            let mut g = lerp(0.22, 0.36, macro_n * 0.58 + blade * 0.42);
            let mut b = lerp(0.10, 0.18, macro_n * 0.65 + blade * 0.35);
            r = lerp(r, 0.40, wisp * 0.45);
            g = lerp(g, 0.35, wisp * 0.45);
            b = lerp(b, 0.19, wisp * 0.45);
            r = lerp(r, 0.11, peat * 0.55);
            g = lerp(g, 0.09, peat * 0.55);
            b = lerp(b, 0.07, peat * 0.55);
            let i = (y * w + x) as usize;
            heights[i] = 0.48 + (blade - 0.5) * 0.42 + (macro_n - 0.5) * 0.22 - peat * 0.18;
            albedo[i * 4] = to_u8(r);
            albedo[i * 4 + 1] = to_u8(g);
            albedo[i * 4 + 2] = to_u8(b);
            albedo[i * 4 + 3] = 255;
        }
    }
    let normal = height_to_normal(&heights, w, h, 2.8);
    TextureSet { width: w, height: h, albedo, normal }
}

fn make_cliff_rock() -> TextureSet {
    let (w, h) = (512u32, 512u32);
    let mut albedo = vec![0u8; (w * h * 4) as usize];
    let mut heights = vec![0.5_f32; (w * h) as usize];
    for y in 0..h {
        let v = y as f32 / h as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;
            // Domain-warped stratified volcanic basalt + ridge-noise fractures (zero Voronoi grid lines!)
            let wx = (tile_fbm(u, v, 4, 3, 601) - 0.5) * 0.16;
            let wy = (tile_fbm(u, v, 4, 3, 607) - 0.5) * 0.10;
            let strata = tile_fbm(u * 0.45 + wx, v * 3.8 + wy, 5, 5, 613);
            let ridge_src = tile_fbm(u + wx * 1.4, v + wy * 1.4, 6, 4, 619);
            let ridge = (1.0 - (ridge_src * 2.0 - 1.0).abs()).powf(8.0);
            let fine = tile_fbm(u, v, 24, 3, 631);
            let speckle = tile_noise(u, v, 64, 641);
            let lichen = smooth_t(((tile_fbm(u, v, 5, 3, 647) - 0.64) / 0.25).clamp(0.0, 1.0));

            let tone = lerp(0.16, 0.36, strata * 0.55 + fine * 0.30 + speckle * 0.15) * (1.0 - ridge * 0.46);
            let r = lerp(tone * 1.03, 0.26, lichen * 0.35);
            let g = lerp(tone * 1.01, 0.30, lichen * 0.35);
            let b = lerp(tone * 0.99, 0.22, lichen * 0.35);
            let i = (y * w + x) as usize;
            heights[i] = (0.38 + strata * 0.34 + fine * 0.18 + speckle * 0.08 - ridge * 0.42).clamp(0.0, 1.0);
            albedo[i * 4] = to_u8(r);
            albedo[i * 4 + 1] = to_u8(g);
            albedo[i * 4 + 2] = to_u8(b);
            albedo[i * 4 + 3] = 255;
        }
    }
    let normal = height_to_normal(&heights, w, h, 3.8);
    TextureSet { width: w, height: h, albedo, normal }
}

fn make_foliage() -> TextureSet {
    let (w, h) = (512u32, 512u32);
    let mut albedo = vec![0u8; (w * h * 4) as usize];
    let mut heights = vec![0.5_f32; (w * h) as usize];
    for y in 0..h {
        let v = y as f32 / h as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;
            // High-res layered directional conifer needle sprays with deep inner twig shadows
            let spray1 = tile_fbm(u * 1.6 + v * 0.7, v * 5.0, 10, 4, 701);
            let spray2 = tile_fbm(u * 1.6 - v * 0.7, v * 5.5, 12, 4, 709);
            let needle = tile_noise(u * 2.5, v * 10.0, 32, 719);
            let clump = tile_fbm(u, v, 7, 3, 727);
            let frond = (spray1.max(spray2) * 0.65 + needle * 0.35) * lerp(0.55, 1.15, clump);

            let r = lerp(0.022, 0.095, frond);
            let g = lerp(0.165, 0.440, frond);
            let b = lerp(0.055, 0.165, frond);
            let i = (y * w + x) as usize;
            heights[i] = (0.18 + frond * 0.76).clamp(0.0, 1.0);
            albedo[i * 4] = to_u8(r);
            albedo[i * 4 + 1] = to_u8(g);
            albedo[i * 4 + 2] = to_u8(b);
            albedo[i * 4 + 3] = 255;
        }
    }
    let normal = height_to_normal(&heights, w, h, 3.8);
    TextureSet { width: w, height: h, albedo, normal }
}

#[inline]
fn frond_hash(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(747796405).wrapping_add(2891336453);
    x = ((x >> ((x >> 28).wrapping_add(4))) ^ x).wrapping_mul(277803737);
    x ^= x >> 22;
    (x & 0x00ff_ffff) as f32 / 16_777_215.0
}

fn make_pine_bark() -> TextureSet {
    let (w, h) = (512u32, 512u32);
    let mut albedo = vec![0u8; (w * h * 4) as usize];
    let mut heights = vec![0.4_f32; (w * h) as usize];
    for y in 0..h {
        let v = y as f32 / h as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;
            let warp = tile_fbm(u, v, 4, 4, 811) * 0.14;
            let ridge_src = tile_fbm(u * 14.0 + warp * 0.6, v * 2.5, 16, 4, 821);
            let plate_break = tile_fbm(u * 4.5, v * 8.0 + warp * 0.8, 8, 3, 829);
            let fine = tile_fbm(u * 20.0, v * 10.0, 24, 3, 839);
            let furrow = smooth_t(((ridge_src * 0.72 + plate_break * 0.28) - 0.24) / 0.56);
            let scale_cracks = smooth_t((tile_noise(u * 9.0, v * 18.0, 24, 853) - 0.18) / 0.55);
            let h_val = (0.08 + 0.84 * furrow * (0.68 + 0.32 * scale_cracks) + (fine - 0.5) * 0.12).clamp(0.0, 1.0);

            // Deep charcoal-cinnamon fissures, scaly gray-brown outer bark plates, subtle lichen flecks
            let inner = [0.24_f32, 0.12, 0.06];
            let outer = [lerp(0.16, 0.29, plate_break), lerp(0.12, 0.22, plate_break), lerp(0.09, 0.16, plate_break)];
            let mut r = lerp(inner[0] * lerp(0.45, 0.95, fine), outer[0], furrow);
            let mut g = lerp(inner[1] * lerp(0.45, 0.95, fine), outer[1], furrow);
            let mut b = lerp(inner[2] * lerp(0.45, 0.95, fine), outer[2], furrow);

            let lichen = smooth_t(((tile_fbm(u * 3.0, v * 3.0, 10, 3, 863) - 0.66) / 0.20).clamp(0.0, 1.0)) * furrow;
            r = lerp(r, 0.22, lichen * 0.55);
            g = lerp(g, 0.28, lichen * 0.55);
            b = lerp(b, 0.21, lichen * 0.55);

            let i = (y * w + x) as usize;
            heights[i] = h_val;
            albedo[i * 4] = to_u8(r);
            albedo[i * 4 + 1] = to_u8(g);
            albedo[i * 4 + 2] = to_u8(b);
            albedo[i * 4 + 3] = 255;
        }
    }
    let normal = height_to_normal(&heights, w, h, 5.2);
    TextureSet { width: w, height: h, albedo, normal }
}

fn make_pine_frond() -> TextureSet {
    let (w, h) = (1024u32, 1024u32);
    let iw = w as i32;
    let ih = h as i32;
    let bmin = 12i32;
    let bmax_x = iw - 13;
    let bmax_y = ih - 13;
    let mut albedo = vec![0u8; (w * h * 4) as usize];
    let mut heights = vec![0.15_f32; (w * h) as usize];

    struct TwigSeg {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        bend: f32,
        r0: f32,
        r1: f32,
        needle_scale: f32,
        seed: u32,
    }

    let eval_twig = |seg: &TwigSeg, t: f32| -> (f32, f32, f32, f32) {
        let dx = seg.x1 - seg.x0;
        let dy = seg.y1 - seg.y0;
        let len = dx.hypot(dy).max(1e-4);
        let nx = -dy / len;
        let ny = dx / len;
        let arch = (t * PI).sin() * seg.bend;
        let x = seg.x0 + dx * t + nx * arch;
        let y = seg.y0 + dy * t + ny * arch;
        let d_arch = (t * PI).cos() * PI * seg.bend;
        let tx = dx + nx * d_arch;
        let ty = dy + ny * d_arch;
        let tlen = tx.hypot(ty).max(1e-4);
        (x, y, tx / tlen, ty / tlen)
    };

    let paint_twig = |buf: &mut [u8], hbuf: &mut [f32], seg: &TwigSeg| {
        let dx = seg.x1 - seg.x0;
        let dy = seg.y1 - seg.y0;
        let len = dx.hypot(dy);
        let steps = (len * 1.1).ceil().max(4.0) as u32;
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let (cx, cy, _, _) = eval_twig(seg, t);
            let rad = lerp(seg.r0, seg.r1, t);
            let pad = rad.ceil() as i32 + 1;
            let bx0 = (cx.floor() as i32 - pad).max(bmin);
            let bx1 = (cx.ceil() as i32 + pad).min(bmax_x);
            let by0 = (cy.floor() as i32 - pad).max(bmin);
            let by1 = (cy.ceil() as i32 + pad).min(bmax_y);
            let bark_v = frond_hash(seg.seed.wrapping_add(s.wrapping_mul(17)));
            let r_col = lerp(0.18, 0.30, bark_v);
            let g_col = lerp(0.10, 0.17, bark_v);
            let b_col = lerp(0.055, 0.095, bark_v);
            for py in by0..=by1 {
                for px in bx0..=bx1 {
                    let d = (px as f32 - cx).hypot(py as f32 - cy);
                    if d <= rad + 0.35 {
                        let cross = (1.0 - (d / rad.max(0.5)).powi(2)).max(0.0).sqrt();
                        let idx = (py as u32 * w + px as u32) as usize;
                        buf[idx * 4] = to_u8(r_col * (0.76 + 0.28 * cross));
                        buf[idx * 4 + 1] = to_u8(g_col * (0.76 + 0.28 * cross));
                        buf[idx * 4 + 2] = to_u8(b_col * (0.76 + 0.28 * cross));
                        buf[idx * 4 + 3] = 255;
                        hbuf[idx] = hbuf[idx].max(lerp(0.46, 0.66, cross));
                    }
                }
            }
        }
        // Tiny reddish-brown terminal shoot bud at twig apex
        let pad = 4i32;
        let bx0 = (seg.x1.floor() as i32 - pad).max(bmin);
        let bx1 = (seg.x1.ceil() as i32 + pad).min(bmax_x);
        let by0 = (seg.y1.floor() as i32 - pad).max(bmin);
        let by1 = (seg.y1.ceil() as i32 + pad).min(bmax_y);
        for py in by0..=by1 {
            for px in bx0..=bx1 {
                if (px as f32 - seg.x1).hypot(py as f32 - seg.y1) <= 3.2 {
                    let idx = (py as u32 * w + px as u32) as usize;
                    buf[idx * 4] = to_u8(0.34);
                    buf[idx * 4 + 1] = to_u8(0.16);
                    buf[idx * 4 + 2] = to_u8(0.08);
                    buf[idx * 4 + 3] = 255;
                    hbuf[idx] = 0.72;
                }
            }
        }
    };

    let paint_needle = |buf: &mut [u8],
                        hbuf: &mut [f32],
                        x0: f32,
                        y0: f32,
                        dir_x: f32,
                        dir_y: f32,
                        len: f32,
                        half_w: f32,
                        curve: f32,
                        c_base: [f32; 3],
                        c_tip: [f32; 3],
                        h_val: f32| {
        let perp_x = -dir_y;
        let perp_y = dir_x;
        let ex = x0 + dir_x * len + perp_x * curve;
        let ey = y0 + dir_y * len + perp_y * curve;
        let mx = x0 + dir_x * len * 0.5 + perp_x * curve * 0.6;
        let my = y0 + dir_y * len * 0.5 + perp_y * curve * 0.6;
        let pad = half_w.ceil() as i32 + 1;
        let min_x = (x0.min(ex).min(mx).floor() as i32 - pad).max(bmin);
        let max_x = (x0.max(ex).max(mx).ceil() as i32 + pad).min(bmax_x);
        let min_y = (y0.min(ey).min(my).floor() as i32 - pad).max(bmin);
        let max_y = (y0.max(ey).max(my).ceil() as i32 + pad).min(bmax_y);
        let inv_len = 1.0 / len.max(1e-4);

        for py in min_y..=max_y {
            let vy = py as f32 - y0;
            for px in min_x..=max_x {
                let vx = px as f32 - x0;
                let u = (vx * dir_x + vy * dir_y) * inv_len;
                if u < -0.02 || u > 1.02 {
                    continue;
                }
                let uc = u.clamp(0.0, 1.0);
                let lat = vx * perp_x + vy * perp_y - curve * uc * uc;
                let taper = (1.0 - uc.powf(1.5)).max(0.0);
                let hw = half_w * (0.24 + 0.76 * taper);
                let ad = lat.abs();
                if ad <= hw + 0.25 {
                    let cross = (1.0 - ad / hw.max(0.35)).clamp(0.0, 1.0);
                    let idx = (py as u32 * w + px as u32) as usize;
                    let nr = lerp(c_base[0], c_tip[0], uc);
                    let ng = lerp(c_base[1], c_tip[1], uc);
                    let nb = lerp(c_base[2], c_tip[2], uc);
                    let shade = 0.85 + 0.20 * cross;
                    buf[idx * 4] = to_u8(nr * shade);
                    buf[idx * 4 + 1] = to_u8(ng * shade);
                    buf[idx * 4 + 2] = to_u8(nb * shade);
                    buf[idx * 4 + 3] = 255;
                    hbuf[idx] = h_val * (0.72 + 0.28 * cross);
                }
            }
        }
    };

    let populate_twig_needles = |buf: &mut [u8], hbuf: &mut [f32], seg: &TwigSeg, upper: bool| {
        let len = (seg.x1 - seg.x0).hypot(seg.y1 - seg.y0);
        let n_steps = (len / 2.6).max(6.0) as u32;
        for s in 0..=n_steps {
            let t = s as f32 / n_steps as f32;
            let (px, py, tx, ty) = eval_twig(seg, t);
            let base_ang = ty.atan2(tx);
            let tip_taper = if t > 0.80 { 1.0 - (t - 0.80) * 2.2 } else { 1.0 };
            let stem_seed = seg.seed.wrapping_add(s.wrapping_mul(31)).wrapping_add(if upper { 9001 } else { 0 });

            // Left & right crisp sub-millimeter Sitka spruce needles (24°..68° forward from twig)
            for (side_i, &side) in [-1.0_f32, 1.0_f32].iter().enumerate() {
                let sd = stem_seed.wrapping_add((side_i as u32 + 1).wrapping_mul(131));
                let r0 = frond_hash(sd);
                let r1 = frond_hash(sd.wrapping_add(7));
                let r2 = frond_hash(sd.wrapping_add(19));
                let r3 = frond_hash(sd.wrapping_add(41));
                let splay = (24.0 + r0 * 44.0).to_radians() * side;
                let na = base_ang + splay;
                let nlen = lerp(26.0, 58.0, r1) * seg.needle_scale * tip_taper.max(0.38);
                let nhw = lerp(1.1, 1.9, r2);
                let ncurve = (r3 - 0.5) * 6.5 * side;
                if upper {
                    let bright_tip = frond_hash(sd.wrapping_add(73)) > 0.78;
                    let c_base = [0.028 + r0 * 0.014, 0.165 + r1 * 0.042, 0.064 + r2 * 0.020];
                    let c_tip = if bright_tip {
                        [0.140, 0.415, 0.215] // pale silvery-blue new-growth shoot tip
                    } else {
                        [0.105 + r0 * 0.02, 0.355 + r2 * 0.04, 0.142 + r1 * 0.025]
                    };
                    let hv = lerp(0.68, 0.99, r3);
                    paint_needle(buf, hbuf, px, py, na.cos(), na.sin(), nlen, nhw, ncurve, c_base, c_tip, hv);
                } else {
                    let c_base = [0.009, 0.048, 0.020];
                    let c_tip = [0.026 + r0 * 0.01, 0.125 + r1 * 0.02, 0.048 + r2 * 0.01];
                    let hv = lerp(0.24, 0.40, r3);
                    paint_needle(buf, hbuf, px, py, na.cos(), na.sin(), nlen * 1.06, nhw * 1.12, ncurve, c_base, c_tip, hv);
                }
            }

            // Forward top-ridge needle (±14°)
            if upper || (s % 2 == 0) {
                let sd = stem_seed.wrapping_add(509);
                let r0 = frond_hash(sd);
                let r1 = frond_hash(sd.wrapping_add(13));
                let r2 = frond_hash(sd.wrapping_add(29));
                let na = base_ang + (r0 - 0.5) * 28.0_f32.to_radians();
                let nlen = lerp(24.0, 48.0, r1) * seg.needle_scale * tip_taper.max(0.40);
                let nhw = lerp(1.05, 1.75, r2);
                if upper {
                    let c_base = [0.036, 0.185, 0.072];
                    let c_tip = if r2 > 0.72 { [0.142, 0.420, 0.218] } else { [0.112, 0.368, 0.148] };
                    paint_needle(buf, hbuf, px, py, na.cos(), na.sin(), nlen, nhw, (r0 - 0.5) * 4.2, c_base, c_tip, lerp(0.76, 0.99, r1));
                } else {
                    paint_needle(buf, hbuf, px, py, na.cos(), na.sin(), nlen, nhw, (r0 - 0.5) * 3.4, [0.009, 0.048, 0.020], [0.026, 0.122, 0.046], 0.30);
                }
            }
        }
    };

    // 1024x1024 Sitka spruce bough skeleton (2x scaled): main spine + 8 lateral pairs + secondary twigs
    let mut twigs: Vec<TwigSeg> = Vec::with_capacity(64);
    let main_spine = TwigSeg {
        x0: 512.0,
        y0: 1004.0,
        x1: 512.0,
        y1: 44.0,
        bend: 9.0,
        r0: 14.4,
        r1: 3.2,
        needle_scale: 0.96,
        seed: 101,
    };
    let lateral_ts: [f32; 8] = [0.11, 0.22, 0.33, 0.44, 0.55, 0.66, 0.77, 0.88];
    let lateral_lens: [f32; 8] = [348.0, 390.0, 372.0, 336.0, 292.0, 236.0, 172.0, 104.0];
    let mut lateral_indices: Vec<(usize, usize)> = Vec::new();

    for (pi, (&lt, &ll)) in lateral_ts.iter().zip(lateral_lens.iter()).enumerate() {
        let splay_deg = lerp(55.0, 29.0, pi as f32 / 7.0);
        for (si, &side) in [-1.0_f32, 1.0_f32].iter().enumerate() {
            let sd = 1000u32 + (pi as u32) * 97 + (si as u32) * 43;
            let stag = (si as f32 - 0.5) * 0.028;
            let t_attach = (lt + stag).clamp(0.08, 0.91);
            let (ax, ay, _, _) = eval_twig(&main_spine, t_attach);
            let jitter_deg = (frond_hash(sd) - 0.5) * 7.0;
            let ang = -std::f32::consts::FRAC_PI_2 + (splay_deg + jitter_deg).to_radians() * side;
            let seg_len = ll * lerp(0.92, 1.06, frond_hash(sd + 5));
            let ex = (ax + ang.cos() * seg_len).clamp(52.0, 972.0);
            let ey = (ay + ang.sin() * seg_len).clamp(48.0, 976.0);
            let seg = TwigSeg {
                x0: ax,
                y0: ay,
                x1: ex,
                y1: ey,
                bend: side * (12.0 + frond_hash(sd + 9) * 16.0),
                r0: lerp(8.4, 4.0, pi as f32 / 7.0),
                r1: 2.0,
                needle_scale: lerp(0.96, 0.72, pi as f32 / 7.0),
                seed: sd,
            };
            let idx = twigs.len();
            twigs.push(seg);
            lateral_indices.push((idx, pi));
        }
    }

    let mut sub_twigs: Vec<TwigSeg> = Vec::with_capacity(48);
    for &(l_idx, pi) in &lateral_indices {
        if pi >= 6 {
            continue;
        }
        let parent = &twigs[l_idx];
        let p_pairs = if pi < 3 { 3 } else { 2 };
        for sp in 0..p_pairs {
            let pt = lerp(0.28, 0.74, sp as f32 / (p_pairs - 1).max(1) as f32);
            let (ax, ay, tx, ty) = eval_twig(parent, pt);
            let base_ang = ty.atan2(tx);
            for (si, &side) in [-1.0_f32, 1.0_f32].iter().enumerate() {
                let sd = 4000u32 + (l_idx as u32) * 193 + (sp as u32) * 53 + (si as u32) * 19;
                let splay = lerp(34.0, 46.0, frond_hash(sd)).to_radians() * side;
                let slen = lerp(88.0, 176.0, frond_hash(sd + 3)) * (1.0 - pi as f32 * 0.10) * (1.0 - pt * 0.30);
                let ex = (ax + (base_ang + splay).cos() * slen).clamp(48.0, 976.0);
                let ey = (ay + (base_ang + splay).sin() * slen).clamp(44.0, 980.0);
                sub_twigs.push(TwigSeg {
                    x0: ax,
                    y0: ay,
                    x1: ex,
                    y1: ey,
                    bend: side * 6.0,
                    r0: 3.8,
                    r1: 1.5,
                    needle_scale: 0.76,
                    seed: sd,
                });
            }
        }
    }
    twigs.push(main_spine);

    // Layer 1: Deep shadow under-needles
    for seg in twigs.iter().chain(sub_twigs.iter()) {
        populate_twig_needles(&mut albedo, &mut heights, seg, false);
    }

    // Layer 2: Woody stems + reddish-brown shoot buds
    for seg in twigs.iter().chain(sub_twigs.iter()) {
        paint_twig(&mut albedo, &mut heights, seg);
    }

    // Layer 3: Sunlit mature Sitka spruce needles + silvery-blue new-growth tips
    for seg in twigs.iter().chain(sub_twigs.iter()) {
        populate_twig_needles(&mut albedo, &mut heights, seg, true);
    }

    // 3-pass RGB edge dilation into transparent texels (fast border skip)
    let mut tmp = albedo.clone();
    for _ in 0..3 {
        tmp.copy_from_slice(&albedo);
        for y in 0..ih {
            let y0 = (y - 1).max(0);
            let y1 = (y + 1).min(ih - 1);
            for x in 0..iw {
                let idx = (y as u32 * w + x as u32) as usize;
                if tmp[idx * 4 + 3] > 0 {
                    continue;
                }
                let x0 = (x - 1).max(0);
                let x1 = (x + 1).min(iw - 1);
                let mut sum = [0u32; 3];
                let mut cnt = 0u32;
                for ny in y0..=y1 {
                    for nx in x0..=x1 {
                        let ni = (ny as u32 * w + nx as u32) as usize;
                        if tmp[ni * 4 + 3] > 0 {
                            sum[0] += tmp[ni * 4] as u32;
                            sum[1] += tmp[ni * 4 + 1] as u32;
                            sum[2] += tmp[ni * 4 + 2] as u32;
                            cnt += 1;
                        }
                    }
                }
                if cnt > 0 {
                    albedo[idx * 4] = (sum[0] / cnt) as u8;
                    albedo[idx * 4 + 1] = (sum[1] / cnt) as u8;
                    albedo[idx * 4 + 2] = (sum[2] / cnt) as u8;
                    albedo[idx * 4 + 3] = 0;
                }
            }
        }
    }

    let normal = height_to_normal(&heights, w, h, 4.8);
    TextureSet { width: w, height: h, albedo, normal }
}

fn make_soft_puff() -> TextureSet {
    let (w, h) = (128u32, 128u32);
    let mut albedo = vec![0u8; (w * h * 4) as usize];
    let c = 64.0_f32;
    for y in 0..h {
        for x in 0..w {
            let d = ((x as f32 - c).powi(2) + (y as f32 - c).powi(2)).sqrt() / 62.0;
            let a = (1.0 - d).clamp(0.0, 1.0).powi(2);
            let idx = ((y * w + x) * 4) as usize;
            albedo[idx] = 255;
            albedo[idx + 1] = 255;
            albedo[idx + 2] = 255;
            albedo[idx + 3] = to_u8(a);
        }
    }
    TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
}

fn make_steam_cloud() -> TextureSet {
    let (w, h) = (256u32, 256u32);
    let mut albedo = vec![0u8; (w * h * 4) as usize];
    let c = 128.0_f32;
    for y in 0..h {
        let v = y as f32 / h as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;
            let dx = x as f32 - c;
            let dy = y as f32 - c;
            let r = (dx * dx + dy * dy).sqrt() / 118.0;
            // Multi-octave FBM turbulence breaks circular edge into billowy cumulus curls
            let turb = tile_fbm(u, v, 5, 4, 911);
            let detail = tile_fbm(u * 2.0, v * 2.0, 6, 3, 929);
            let warp_r = r + (turb - 0.5) * 0.42 + (detail - 0.5) * 0.16;
            // Zero alpha strictly before r = 0.96 so no quad edges ever show
            let border = 1.0 - smooth_t(((r - 0.68) / 0.28).clamp(0.0, 1.0));
            let puff = (1.0 - smooth_t(((warp_r - 0.22) / 0.68).clamp(0.0, 1.0))) * border;
            let a = (puff * puff * (0.75 + turb * 0.45)).clamp(0.0, 1.0);

            // Built-in directional top-down cloud shading (warm sunlit crest vs. cool slate underside)
            let top_lit = smooth_t(((1.0 - v) * 0.72 + turb * 0.46 - 0.12).clamp(0.0, 1.0));
            let cr = lerp(0.64, 0.98, top_lit);
            let cg = lerp(0.68, 0.96, top_lit);
            let cb = lerp(0.76, 0.92, top_lit);

            let idx = ((y * w + x) * 4) as usize;
            albedo[idx] = to_u8(cr);
            albedo[idx + 1] = to_u8(cg);
            albedo[idx + 2] = to_u8(cb);
            albedo[idx + 3] = to_u8(a);
        }
    }
    TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
}

// --- Smooth TrueType Signage & High-Res 512x512 Analog Gauges ---

pub fn make_plaque_rgba(
    title: &str,
    subtitle: &str,
    bg: [u8; 4],
    border: [u8; 4],
    text: [u8; 3],
    sub: [u8; 3],
    w: u32,
    h: u32,
) -> Vec<u8> {
    let mut buf = vec![0u8; (w * h * 4) as usize];
    fill_rect(&mut buf, w, h, 0, 0, w as i32, h as i32, bg);
    let b_th = (h / 26).max(4) as i32;
    stroke_rect(&mut buf, w, h, b_th, b_th, w as i32 - b_th * 2, h as i32 - b_th * 2, b_th, border);
    stroke_rect(&mut buf, w, h, b_th * 3, b_th * 3, w as i32 - b_th * 6, h as i32 - b_th * 6, 2, [border[0], border[1], border[2], 170]);

    let display_font = epaint_default_fonts::UBUNTU_LIGHT;
    let tech_font = epaint_default_fonts::HACK_REGULAR;
    let max_w = w as f32 * 0.84;

    if subtitle.is_empty() {
        draw_ttf_centered(&mut buf, w, h, display_font, title, h as f32 * 0.5, h as f32 * 0.62, max_w, text, 1.5);
    } else {
        draw_ttf_centered(&mut buf, w, h, display_font, title, h as f32 * 0.36, h as f32 * 0.36, max_w, text, 3.0);
        draw_ttf_centered(&mut buf, w, h, tech_font, subtitle, h as f32 * 0.72, h as f32 * 0.21, max_w, sub, 1.0);
    }
    buf
}

pub fn render_gauge_rgba(label: &str, value: i32, target: i32, solved: bool) -> (u32, u32, Vec<u8>) {
    let (w, h) = (512u32, 512u32);
    let mut buf = vec![0u8; (w * h * 4) as usize];
    let cx = 256.0_f32;
    let cy = 256.0_f32;
    let r = 236.0_f32;

    // Smooth radial ivory/parchment dial face with subtle bezel vignette
    for y in 0..h {
        for x in 0..w {
            let d = (x as f32 - cx).hypot(y as f32 - cy);
            let idx = ((y * w + x) * 4) as usize;
            if d > r + 4.0 {
                buf[idx] = 28; buf[idx + 1] = 18; buf[idx + 2] = 10; buf[idx + 3] = 255;
                continue;
            }
            let frac = (d / r).clamp(0.0, 1.0);
            let vig = 1.0 - frac.powf(3.2) * 0.28;
            let (br, bg, bb) = if solved { (0.86, 0.99, 0.88) } else { (0.95, 0.90, 0.78) };
            let rim = smooth_t(((r - d) / 4.0).clamp(0.0, 1.0));
            buf[idx] = to_u8(lerp(0.24, br * vig, rim));
            buf[idx + 1] = to_u8(lerp(0.15, bg * vig, rim));
            buf[idx + 2] = to_u8(lerp(0.08, bb * vig, rim));
            buf[idx + 3] = 255;
        }
    }

    let start_a = PI * 0.75;
    let span = PI * 1.5;

    // Smooth anti-aliased colored gauge arcs (fixed danger zone above 7.5; target glows green only when solved)
    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let d = dx.hypot(dy);
            if d < 166.0 || d > 202.0 { continue; }
            let mut ang = dy.atan2(dx);
            if ang < start_a { ang += TAU; }
            if ang > start_a + span { continue; }
            let val = ((ang - start_a) / span) * 9.0;
            if solved && (val - target as f32).abs() <= 0.42 {
                let edge = smooth_t((1.0 - ((d - 184.0).abs() - 10.0).max(0.0) / 4.0).clamp(0.0, 1.0));
                blend_px(&mut buf, w, h, x as i32, y as i32, [28, 166, 86], 0.92 * edge);
            } else if val >= 7.5 {
                let edge = smooth_t((1.0 - ((d - 184.0).abs() - 5.0).max(0.0) / 3.0).clamp(0.0, 1.0));
                blend_px(&mut buf, w, h, x as i32, y as i32, [196, 52, 38], 0.85 * edge);
            }
        }
    }

    // Fine anti-aliased tick marks & TrueType numerals 0..9
    for i in 0..=18 {
        let major = i % 2 == 0;
        let a = start_a + (i as f32 / 18.0) * span;
        let r_in = if major { 164.0 } else { 176.0 };
        let r_out = 202.0;
        let col = if solved && i == target * 2 { [16, 128, 60] } else { [42, 26, 12] };
        draw_aa_line(
            &mut buf, w, h,
            cx + a.cos() * r_in, cy + a.sin() * r_in,
            cx + a.cos() * r_out, cy + a.sin() * r_out,
            if solved && i == target * 2 { 6.5 } else if major { 4.2 } else { 2.0 },
            col,
        );
    }
    let font_num = epaint_default_fonts::HACK_REGULAR;
    for i in 0..=9 {
        let a = start_a + (i as f32 / 9.0) * span;
        let col = if solved && i == target { [14, 120, 56] } else { [44, 28, 14] };
        draw_ttf_at(&mut buf, w, h, font_num, &i.to_string(), cx + a.cos() * 136.0, cy + a.sin() * 136.0, 34.0, col);
    }

    // Smooth TrueType label & live pressure readout
    draw_ttf_centered(&mut buf, w, h, epaint_default_fonts::UBUNTU_LIGHT, label, 336.0, 38.0, 260.0, [48, 30, 14], 2.0);
    let val_col = if solved {
        [14, 124, 58]
    } else if value > 7 {
        [180, 42, 30]
    } else {
        [72, 48, 22]
    };
    draw_ttf_centered(&mut buf, w, h, font_num, &format!("{} BAR", value), 392.0, 48.0, 280.0, val_col, 1.0);
    (w, h, buf)
}

pub fn render_astrolabe_readout_rgba(steps: [usize; 3]) -> (u32, u32, Vec<u8>) {
    let (w, h) = (1024u32, 320u32);
    let mut buf = vec![0u8; (w * h * 4) as usize];
    fill_rect(&mut buf, w, h, 0, 0, w as i32, h as i32, [15, 28, 48, 255]);
    stroke_rect(&mut buf, w, h, 8, 8, w as i32 - 16, h as i32 - 16, 10, [216, 176, 92, 255]);
    let labels = ["SOLAR", "LUNAR", "AETHER"];
    let colors = [[255, 132, 112], [112, 194, 255], [90, 240, 184]];
    for i in 0..3 {
        let cx = 180.0 + i as f32 * 332.0;
        draw_ttf_at(&mut buf, w, h, epaint_default_fonts::UBUNTU_LIGHT, labels[i], cx, 88.0, 56.0, colors[i]);
        draw_ttf_at(&mut buf, w, h, epaint_default_fonts::HACK_REGULAR, COMPASS_LABELS[steps[i] % 8], cx, 205.0, 112.0, [255, 245, 224]);
    }
    (w, h, buf)
}

pub fn render_valve_plaque_rgba(idx: usize, deltas: [i32; 3]) -> (u32, u32, Vec<u8>) {
    let name = VALVE_NAMES[idx.min(3)].1;
    let tally = GameState::valve_tally_str(deltas);
    let buf = make_plaque_rgba(
        name,
        &tally,
        [28, 18, 10, 255],
        [220, 178, 92, 255],
        [246, 228, 184],
        [208, 180, 128],
        512,
        192,
    );
    (512, 192, buf)
}

pub fn render_pipe_plaque_rgba(pipe_idx: usize, stop_idx: usize) -> (u32, u32, Vec<u8>) {
    let roman = ["I", "II", "III", "IV"][pipe_idx.min(3)];
    let note = ORGAN_NOTES[stop_idx.min(ORGAN_NOTES.len() - 1)].0;
    let buf = make_plaque_rgba(
        &format!("PIPE {}", roman),
        note,
        [20, 34, 28, 255],
        [216, 176, 92, 255],
        [224, 198, 144],
        [112, 255, 208],
        512,
        192,
    );
    (512, 192, buf)
}

pub fn render_chronometer_dial_rgba(hour: usize, quarter: usize, tide: usize, solved: bool) -> (u32, u32, Vec<u8>) {
    let (w, h) = (512u32, 512u32);
    let mut buf = vec![0u8; (w * h * 4) as usize];
    let cx = 256.0_f32;
    let cy = 256.0_f32;
    let r = 236.0_f32;

    for y in 0..h {
        for x in 0..w {
            let d = (x as f32 - cx).hypot(y as f32 - cy);
            let idx = ((y * w + x) * 4) as usize;
            if d > r + 4.0 {
                buf[idx] = 28; buf[idx + 1] = 18; buf[idx + 2] = 12; buf[idx + 3] = 255;
                continue;
            }
            let frac = (d / r).clamp(0.0, 1.0);
            let vig = 1.0 - frac.powf(3.0) * 0.28;
            let (br, bg, bb) = if solved { (0.94, 0.87, 1.00) } else { (0.96, 0.91, 0.78) };
            let rim = smooth_t(((r - d) / 4.5).clamp(0.0, 1.0));
            buf[idx] = to_u8(lerp(0.24, br * vig, rim));
            buf[idx + 1] = to_u8(lerp(0.16, bg * vig, rim));
            buf[idx + 2] = to_u8(lerp(0.10, bb * vig, rim));
            buf[idx + 3] = 255;
        }
    }

    let font_num = epaint_default_fonts::HACK_REGULAR;
    let numerals = ["XII", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI"];
    for i in 0..12 {
        let a = (i as f32 / 12.0) * TAU - PI * 0.5;
        let major = i % 3 == 0;
        draw_aa_line(
            &mut buf, w, h,
            cx + a.cos() * if major { 184.0 } else { 194.0 },
            cy + a.sin() * if major { 184.0 } else { 194.0 },
            cx + a.cos() * 214.0,
            cy + a.sin() * 214.0,
            if major { 6.5 } else { 3.5 },
            if solved { [92, 42, 168] } else { [42, 26, 12] },
        );
        draw_ttf_at(
            &mut buf, w, h, font_num, numerals[i],
            cx + a.cos() * 150.0, cy + a.sin() * 150.0,
            if major { 30.0 } else { 22.0 },
            [42, 26, 14],
        );
    }

    // Engraved bottom tide phase window
    fill_rect(&mut buf, w, h, 146, 326, 220, 62, [24, 16, 34, 255]);
    stroke_rect(&mut buf, w, h, 146, 326, 220, 62, 4, if solved { [198, 132, 255, 255] } else { [216, 176, 92, 255] });
    let tide_lbl = CHRONO_TIDES[tide.min(3)].0;
    draw_ttf_centered(
        &mut buf, w, h, font_num,
        &format!("TIDE: {}", tide_lbl),
        357.0, 28.0, 196.0,
        if solved { [230, 196, 255] } else { [248, 224, 164] },
        1.0,
    );

    // Crisp hour & minute hands matching actual Chronometer dial state
    let hr = (hour % 12) as f32;
    let q = (quarter % 4) as f32;
    let h_ang = ((hr + q * 0.25) / 12.0) * TAU - PI * 0.5;
    let m_ang = (q / 4.0) * TAU - PI * 0.5;
    draw_aa_line(&mut buf, w, h, cx, cy, cx + h_ang.cos() * 102.0, cy + h_ang.sin() * 102.0, 11.0, [32, 20, 12]);
    draw_aa_line(&mut buf, w, h, cx, cy, cx + m_ang.cos() * 144.0, cy + m_ang.sin() * 144.0, 7.0, if solved { [124, 52, 212] } else { [156, 108, 36] });
    draw_ttf_centered(
        &mut buf, w, h, font_num,
        &format!("{}:{:}", hour, CHRONO_QUARTERS[quarter.min(3)]),
        196.0, 26.0, 180.0,
        if solved { [112, 46, 196] } else { [76, 52, 26] },
        1.0,
    );

    (w, h, buf)
}

pub fn render_beacon_seal_rgba(conduit_id: usize, roman_idx: usize, lit: bool) -> (u32, u32, Vec<u8>) {
    let roman = ["I", "II", "III", "IV"][roman_idx.min(3)];
    let col = CONDUIT_SYMBOLS[conduit_id.min(3)].2;
    let rgb = [to_u8(col[0]), to_u8(col[1]), to_u8(col[2])];
    let text = if lit { roman } else { "·" };
    let buf = make_plaque_rgba(
        text,
        "",
        if lit { [24, 18, 12, 255] } else { [28, 22, 16, 255] },
        if lit { [rgb[0], rgb[1], rgb[2], 255] } else { [130, 102, 58, 255] },
        if lit { rgb } else { [128, 112, 88] },
        if lit { [240, 224, 184] } else { [108, 92, 72] },
        256,
        256,
    );
    (256, 256, buf)
}

pub fn render_vault_seal_rgba(slot: usize, symbol: usize, unlocked: bool) -> (u32, u32, Vec<u8>) {
    let roman = ["I", "II", "III", "IV"][slot.min(3)];
    let sym = CONDUIT_SYMBOLS[symbol.min(3)];
    let rgb = [to_u8(sym.2[0]), to_u8(sym.2[1]), to_u8(sym.2[2])];
    let buf = make_plaque_rgba(
        &format!("SEAL {}", roman),
        sym.0,
        if unlocked { [24, 34, 24, 255] } else { [22, 18, 28, 255] },
        if unlocked { [102, 242, 182, 255] } else { [rgb[0], rgb[1], rgb[2], 255] },
        [244, 228, 188],
        rgb,
        512,
        256,
    );
    (512, 256, buf)
}

pub fn generate_texture_set(id: TexId) -> TextureSet {
    let dark = [28, 18, 10, 255];
    let border = [220, 178, 92, 255];
    let cream = [246, 228, 184];
    let sub = [208, 180, 128];

    let plaque = |w: u32, h: u32, title: &str, subtitle: &str| TextureSet {
        width: w,
        height: h,
        albedo: make_plaque_rgba(title, subtitle, dark, border, cream, sub, w, h),
        normal: flat_normal(w, h),
    };

    match id {
        TexId::White => TextureSet { width: 4, height: 4, albedo: [255, 255, 255, 255].repeat(16), normal: flat_normal(4, 4) },
        TexId::Brass => make_brass(),
        TexId::Copper => make_copper(),
        TexId::Cobble => make_cobble(),
        TexId::Stone => make_stone(),
        TexId::Brick => make_brick(),
        TexId::Wood => make_wood(),
        TexId::Iron => make_iron(),
        TexId::Turf => make_turf(),
        TexId::GaugeAlpha => {
            let (w, h, albedo) = render_gauge_rgba("ALPHA", 0, 6, false);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::GaugeBeta => {
            let (w, h, albedo) = render_gauge_rgba("BETA", 0, 6, false);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::GaugeGamma => {
            let (w, h, albedo) = render_gauge_rgba("GAMMA", 0, 6, false);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::AstrolabeReadout => {
            let (w, h, albedo) = render_astrolabe_readout_rgba([6, 3, 1]);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::SignArch => plaque(1024, 320, "AETHERIUM", "YULE ON THE CLOCKWORK ISLE"),
        TexId::SignFoundry => plaque(1024, 320, "BOILER FOUNDRY", "STEAM MANIFOLD"),
        TexId::SignConservatory => plaque(1024, 320, "CONSERVATORY", "THE HARMONIC ORGAN"),
        TexId::SignObservatory => plaque(1024, 320, "OBSERVATORY", "CELESTIAL ASTROLABE"),
        TexId::SignSanctum => plaque(1024, 320, "CHRONO-VAULT", "LINKING ENGINE"),
        TexId::SignMaster => plaque(768, 224, "NORTH BRIDGE", "IGNITION"),
        TexId::SignVentReset => plaque(512, 192, "BLEED VALVE", "VENT"),
        TexId::SignPhono => plaque(512, 192, "PHONOGRAPH", "CLARA — 1894"),
        TexId::SignSoundOrgan => plaque(512, 192, "GREAT ORGAN", "RELEASE"),
        TexId::ValvePlaque0 => {
            let (w, h, albedo) = render_valve_plaque_rgba(0, [3, 2, 0]);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::ValvePlaque1 => {
            let (w, h, albedo) = render_valve_plaque_rgba(1, [2, 3, 2]);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::ValvePlaque2 => {
            let (w, h, albedo) = render_valve_plaque_rgba(2, [1, 3, 3]);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::ValvePlaque3 => {
            let (w, h, albedo) = render_valve_plaque_rgba(3, [2, 1, 3]);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::PipePlaque0 => {
            let (w, h, albedo) = render_pipe_plaque_rgba(0, 1);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::PipePlaque1 => {
            let (w, h, albedo) = render_pipe_plaque_rgba(1, 0);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::PipePlaque2 => {
            let (w, h, albedo) = render_pipe_plaque_rgba(2, 4);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::PipePlaque3 => {
            let (w, h, albedo) = render_pipe_plaque_rgba(3, 2);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::CompassN => TextureSet { width: 256, height: 256, albedo: make_plaque_rgba("N", "", [15, 28, 48, 255], border, cream, sub, 256, 256), normal: flat_normal(256, 256) },
        TexId::CompassE => TextureSet { width: 256, height: 256, albedo: make_plaque_rgba("E", "", [15, 28, 48, 255], border, cream, sub, 256, 256), normal: flat_normal(256, 256) },
        TexId::CompassS => TextureSet { width: 256, height: 256, albedo: make_plaque_rgba("S", "", [15, 28, 48, 255], border, cream, sub, 256, 256), normal: flat_normal(256, 256) },
        TexId::CompassW => TextureSet { width: 256, height: 256, albedo: make_plaque_rgba("W", "", [15, 28, 48, 255], border, cream, sub, 256, 256), normal: flat_normal(256, 256) },
        TexId::SoftPuff => make_soft_puff(),
        TexId::CliffRock => make_cliff_rock(),
        TexId::Foliage => make_foliage(),
        TexId::PineFrond => make_pine_frond(),
        TexId::PineBark => make_pine_bark(),
        TexId::SteamCloud => make_steam_cloud(),
        TexId::ChronometerDial => {
            let (w, h, albedo) = render_chronometer_dial_rgba(12, 0, 0, false);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::SignChrono => plaque(512, 192, "CHRONOMETER", "HARBOR WATCH"),
        TexId::BeaconSeal0 => {
            let (w, h, albedo) = render_beacon_seal_rgba(0, 0, false);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::BeaconSeal1 => {
            let (w, h, albedo) = render_beacon_seal_rgba(1, 1, false);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::BeaconSeal2 => {
            let (w, h, albedo) = render_beacon_seal_rgba(2, 2, false);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::BeaconSeal3 => {
            let (w, h, albedo) = render_beacon_seal_rgba(3, 3, false);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::VaultSeal0 => {
            let (w, h, albedo) = render_vault_seal_rgba(0, 0, false);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::VaultSeal1 => {
            let (w, h, albedo) = render_vault_seal_rgba(1, 1, false);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::VaultSeal2 => {
            let (w, h, albedo) = render_vault_seal_rgba(2, 2, false);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::VaultSeal3 => {
            let (w, h, albedo) = render_vault_seal_rgba(3, 3, false);
            TextureSet { width: w, height: h, albedo, normal: flat_normal(w, h) }
        }
        TexId::SignLighthouse => plaque(512, 144, "HARBOR LIGHTHOUSE", "FRESNEL BEACON"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn px_r(buf: &[u8], w: u32, x: f32, y: f32) -> u8 {
        let idx = ((y.round() as u32 * w + x.round() as u32) * 4) as usize;
        buf[idx]
    }

    fn hand_pt(hour_pos: f32, radius: f32) -> (f32, f32) {
        let a = (hour_pos / 12.0) * TAU - PI * 0.5;
        (256.0 + a.cos() * radius, 256.0 + a.sin() * radius)
    }

    #[test]
    fn chronometer_hour_hand_points_to_exact_hour() {
        let (w, _, buf2) = render_chronometer_dial_rgba(2, 0, 1, false);
        let (x2, y2) = hand_pt(2.0, 62.0);
        let (x1, y1) = hand_pt(1.0, 62.0);
        assert!(px_r(&buf2, w, x2, y2) < 60, "hour=2 hand should be drawn at II");
        assert!(px_r(&buf2, w, x1, y1) > 180, "hour=2 should leave I clear parchment");

        let (w, _, buf3) = render_chronometer_dial_rgba(3, 0, 0, false);
        let (x3, y3) = hand_pt(3.0, 68.0);
        let (x2b, y2b) = hand_pt(2.0, 68.0);
        assert!(px_r(&buf3, w, x3, y3) < 60, "hour=3 hand should be drawn at III");
        assert!(px_r(&buf3, w, x2b, y2b) > 180, "hour=3 should leave II clear parchment");

        let (w, _, buf12) = render_chronometer_dial_rgba(12, 1, 2, false);
        let (x12, y12) = hand_pt(0.25, 84.0);
        let (x11, y11) = hand_pt(11.0, 84.0);
        assert!(px_r(&buf12, w, x12, y12) < 60, "hour=12:15 hand should point just past XII");
        assert!(px_r(&buf12, w, x11, y11) > 180, "hour=12:15 should leave XI clear parchment");
    }
}
