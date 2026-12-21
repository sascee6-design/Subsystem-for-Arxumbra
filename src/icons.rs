// Generated locally by Arxumbra Icon Lab. No runtime assets.
#![allow(long_running_const_eval)]

use Subsystem_for_Arxumbra::Icon;

pub const SIZE: usize = 128;
const SAMPLES: usize = 2;
const OUT: usize = SIZE * SIZE * 4;
const DARK: [f32; 3] = [16.0, 18.0, 16.0];
const LIGHT: [f32; 3] = [242.0, 244.0, 236.0];
const BACKGROUND: [f32; 3] = [223.0, 255.0, 87.0];
const STROKE: [f32; 3] = [16.0, 18.0, 16.0];
const COS: f32 = 1.0;
const SIN: f32 = 0.0;
const ROTATE: bool = false;
const BACKGROUND_ALPHA: f32 = 0.0;
const SCALE: f32 = 0.92;
const DOT_RATIO: f32 = 0.0;
const STROKE_RATIO: f32 = 0.018;
const CORNER_RATIO: f32 = 0.22;

static BUFFER: [u8; OUT] = rasterize();
pub const YIN_YANG: Icon = Icon { side: SIZE as u32, rgba: &BUFFER };

#[inline(always)]
const fn inside_round_rect(x: f32, y: f32, size: f32, radius: f32) -> bool {
    if x < 0.0 || y < 0.0 || x >= size || y >= size { return false; }
    if radius <= 0.0 { return true; }
    let cx = if x < radius { radius } else if x >= size - radius { size - radius } else { x };
    let cy = if y < radius { radius } else if y >= size - radius { size - radius } else { y };
    let dx = x - cx;
    let dy = y - cy;
    dx * dx + dy * dy <= radius * radius
}

#[inline(always)]
const fn accumulate(out: &mut [f32; 4], color: [f32; 3], alpha: f32) {
    out[0] += color[0] * alpha;
    out[1] += color[1] * alpha;
    out[2] += color[2] * alpha;
    out[3] += alpha;
}

const fn rasterize() -> [u8; OUT] {
    let mut pixels = [0u8; OUT];
    let size = SIZE as f32;
    let center = size * 0.5;
    let radius = center * SCALE;
    let half = radius * 0.5;
    let dot = radius * DOT_RATIO;
    let ring = radius * STROKE_RATIO;
    let outer2 = radius * radius;
    let half2 = half * half;
    let dot2 = dot * dot;
    let inner = radius - ring;
    let inner2 = inner * inner;
    let corner = size * CORNER_RATIO;
    let inv_samples = 1.0 / SAMPLES as f32;
    let inv_total = 1.0 / (SAMPLES * SAMPLES) as f32;
    let mut y = 0usize;
    while y < SIZE {
        let mut x = 0usize;
        while x < SIZE {
            let mut sum = [0.0f32; 4];
            let mut sy = 0usize;
            while sy < SAMPLES {
                let mut sx = 0usize;
                while sx < SAMPLES {
                    let px = x as f32 + (sx as f32 + 0.5) * inv_samples;
                    let py = y as f32 + (sy as f32 + 0.5) * inv_samples;
                    let mut sample = [0.0f32; 4];
                    if BACKGROUND_ALPHA > 0.0 && inside_round_rect(px, py, size, corner) {
                        accumulate(&mut sample, BACKGROUND, BACKGROUND_ALPHA);
                    }
                    let dx = px - center;
                    let dy = py - center;
                    let qx = if ROTATE { COS * dx - SIN * dy } else { dx };
                    let qy = if ROTATE { SIN * dx + COS * dy } else { dy };
                    let distance2 = qx * qx + qy * qy;
                    if distance2 <= outer2 {
                        let top_y = qy + half;
                        let bottom_y = qy - half;
                        let in_top = qx * qx + top_y * top_y <= half2;
                        let in_bottom = qx * qx + bottom_y * bottom_y <= half2;
                        let mut color = if qx < 0.0 || in_top { DARK } else { LIGHT };
                        if in_bottom { color = LIGHT; }
                        if ring > 0.0 && distance2 >= inner2 { color = STROKE; }
                        if dot > 0.0 {
                            if qx * qx + top_y * top_y <= dot2 { color = LIGHT; }
                            if qx * qx + bottom_y * bottom_y <= dot2 { color = DARK; }
                        }
                        sample = [color[0] * 255.0, color[1] * 255.0, color[2] * 255.0, 255.0];
                    }
                    sum[0] += sample[0];
                    sum[1] += sample[1];
                    sum[2] += sample[2];
                    sum[3] += sample[3];
                    sx += 1;
                }
                sy += 1;
            }
            let offset = (y * SIZE + x) * 4;
            let color_scale = if sum[3] > 0.0 { 255.0 / sum[3] } else { 0.0 };
            pixels[offset] = (sum[0] * color_scale + 0.5) as u8;
            pixels[offset + 1] = (sum[1] * color_scale + 0.5) as u8;
            pixels[offset + 2] = (sum[2] * color_scale + 0.5) as u8;
            pixels[offset + 3] = (sum[3] * inv_total + 0.5) as u8;
            x += 1;
        }
        y += 1;
    }
    pixels
}
