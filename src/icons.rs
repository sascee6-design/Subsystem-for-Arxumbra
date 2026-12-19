const FLASK_BUFFER: [u8; 16384] = rasterize_flask();

pub const FLASK: &[u8] = &FLASK_BUFFER;
pub use FLASK as flask;

#[inline(always)]
const fn max32(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

#[inline(always)]
const fn min32(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

#[inline(always)]
const fn clamp01(v: f32) -> f32 {
    if v < 0.0 { 0.0 } else if v > 1.0 { 1.0 } else { v }
}

#[inline(always)]
const fn rect_sdf(px: f32, py: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    max32(max32(x0 - px, px - x1), max32(y0 - py, py - y1))
}

#[inline(always)]
const fn rasterize_flask() -> [u8; 16384] {
    let mut buf = [0u8; 16384];
    let mut y = 0usize;
    while y < 64 {
        let py = y as f32 + 0.5;
        let depth = clamp01((py - 30.0) / 21.0);
        let br = 14.0 + 60.0 * depth;
        let bg = 165.0 + 57.0 * depth;
        let bb = 233.0 - 105.0 * depth;
        let dy = py - 40.5;
        let dy2 = dy * dy;
        let mut x = 0usize;
        while x < 64 {
            let px = x as f32 + 0.5;
            let d1 = -(35.0 * (px - 27.0) + 19.0 * (py - 19.0)) / 39.824617;
            let d2 = (35.0 * (px - 37.0) - 19.0 * (py - 19.0)) / 39.824617;
            let rim = rect_sdf(px, py, 21.0, 2.0, 43.0, 6.0);
            let neck = rect_sdf(px, py, 27.0, 6.0, 37.0, 19.0);
            let body = max32(max32(19.0 - py, py - 54.0), max32(d1, d2));
            let gd = min32(min32(rim, neck), body);
            let abs_gd = if gd < 0.0 { -gd } else { gd };
            let glass = max32(clamp01(1.9 - abs_gd), clamp01(0.5 - rim));
            let ld = max32(max32(max32(d1 + 4.0, d2 + 4.0), 30.0 - py), py - 51.0);
            let liq = clamp01(0.5 - ld);
            let dx = px - 32.0;
            let g = clamp01(1.0 - (dx * dx + dy2) / 169.0);
            let boost = g * g * 0.6;
            let lv = liq * (1.0 - glass);
            let a = glass + lv;
            let den = if a > 0.0 { a } else { 1.0 };
            let o = (y * 64 + x) * 4;
            buf[o] = ((255.0 * glass + (br + (255.0 - br) * boost) * lv) / den + 0.5) as u8;
            buf[o + 1] = ((255.0 * glass + (bg + (255.0 - bg) * boost) * lv) / den + 0.5) as u8;
            buf[o + 2] = ((255.0 * glass + (bb + (255.0 - bb) * boost) * lv) / den + 0.5) as u8;
            buf[o + 3] = (a * 255.0 + 0.5) as u8;
            x += 1;
        }
        y += 1;
    }
    buf
}
