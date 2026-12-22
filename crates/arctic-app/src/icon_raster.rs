// Dependency-free app icon rasterizer. Shared by the app (window icon) and
// `build.rs` (the .exe icon) via `include!`, so it must not use crates.
//
// The Kia mark (logo option 1, "Bold K"): a white geometric "K" with a
// mint dot at the foot of its lower arm, on a black rounded square.
// Simple and bold enough to stay crisp at 16px.

/// Supersampling grid per axis (SS × SS samples per pixel).
const SS: u32 = 4;
const BLACK: [f32; 3] = [10.0, 10.0, 11.0];
const WHITE: [f32; 3] = [255.0, 255.0, 255.0];
const MINT: [f32; 3] = [99.0, 230.0, 176.0];

/// RGBA (unpremultiplied) icon, `size`×`size`.
pub fn app_icon_rgba(size: u32) -> Vec<u8> {
    let n = size as f32;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            // Accumulate premultiplied color over supersamples so layer
            // edges (square, K, dot) anti-alias against each other.
            let mut acc = [0.0f32; 4];
            for sy in 0..SS {
                for sx in 0..SS {
                    let u = (x as f32 + (sx as f32 + 0.5) / SS as f32) / n - 0.5;
                    let v = (y as f32 + (sy as f32 + 0.5) / SS as f32) / n - 0.5;
                    if let Some(c) = sample(u, v) {
                        acc[0] += c[0];
                        acc[1] += c[1];
                        acc[2] += c[2];
                        acc[3] += 1.0;
                    }
                }
            }
            let samples = (SS * SS) as f32;
            if acc[3] > 0.0 {
                rgba.extend_from_slice(&[
                    (acc[0] / acc[3]) as u8,
                    (acc[1] / acc[3]) as u8,
                    (acc[2] / acc[3]) as u8,
                    (acc[3] / samples * 255.0) as u8,
                ]);
            } else {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }
    rgba
}

/// Topmost layer color at center-relative point (u, v), in icon units.
fn sample(u: f32, v: f32) -> Option<[f32; 3]> {
    // Mint dot capping the lower arm.
    if (u - 0.245).hypot(v - 0.285) <= 0.058 {
        return Some(MINT);
    }
    if inside_k(u, v) {
        return Some(WHITE);
    }
    if inside_rounded_square(u, v) {
        return Some(BLACK);
    }
    None
}

/// Bold "K": stem plus upper and lower diagonal arms, round caps.
fn inside_k(u: f32, v: f32) -> bool {
    const W: f32 = 0.072; // half stroke width
    dist_to_segment(u, v, -0.205, -0.30, -0.205, 0.30) <= W
        || dist_to_segment(u, v, 0.235, -0.30, -0.125, 0.015) <= W
        || dist_to_segment(u, v, -0.09, -0.015, 0.225, 0.275) <= W
}

/// Black rounded square filling the icon (small margin, generous corners).
fn inside_rounded_square(u: f32, v: f32) -> bool {
    const HALF: f32 = 0.485;
    const R: f32 = 0.21;
    let qx = u.abs() - (HALF - R);
    let qy = v.abs() - (HALF - R);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) <= R
}

fn dist_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (abx, aby) = (bx - ax, by - ay);
    let len_sq = (abx * abx + aby * aby).max(f32::EPSILON);
    let t = (((px - ax) * abx + (py - ay) * aby) / len_sq).clamp(0.0, 1.0);
    let (qx, qy) = (ax + abx * t - px, ay + aby * t - py);
    (qx * qx + qy * qy).sqrt()
}

/// Windows .ico with the encoded frames at the given sizes.
#[allow(dead_code)]
pub fn ico_bytes(sizes: &[u32], encode: impl FnMut(u32) -> Vec<u8>) -> Vec<u8> {
    let images: Vec<Vec<u8>> = sizes.iter().copied().map(encode).collect();
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (&size, image) in sizes.iter().zip(&images) {
        let dim = if size >= 256 { 0 } else { size as u8 };
        out.extend_from_slice(&[dim, dim, 0, 0, 1, 0, 32, 0]);
        out.extend_from_slice(&(image.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += image.len() as u32;
    }
    for image in images {
        out.extend_from_slice(&image);
    }
    out
}

/// BITMAPINFOHEADER + bottom-up BGRA pixels + (empty) AND mask.
#[allow(dead_code)]
pub fn bmp_entry(size: u32) -> Vec<u8> {
    let rgba = app_icon_rgba(size);
    let mask_row = size.div_ceil(32) * 4;
    let mut out = Vec::new();
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(size as i32).to_le_bytes());
    out.extend_from_slice(&(size as i32 * 2).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&[0u8; 24]);
    for y in (0..size).rev() {
        for x in 0..size {
            let i = ((y * size + x) * 4) as usize;
            out.extend_from_slice(&[rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
        }
    }
    out.extend(std::iter::repeat_n(0u8, (mask_row * size) as usize));
    out
}
