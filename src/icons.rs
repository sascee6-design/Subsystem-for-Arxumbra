const FLASK_BUFFER: [u8; 16384] = rasterize_flask();
pub const FLASK: &[u8] = &FLASK_BUFFER;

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
    let mut i = 0;
    while i < 4096 {
        let px = (i & 63) as f32 + 0.5;
        let py = (i >> 6) as f32 + 0.5;
        let sl = -(35.0 * (px - 27.0) + 19.0 * (py - 19.0)) / 39.824617;
        let sr = (35.0 * (px - 37.0) - 19.0 * (py - 19.0)) / 39.824617;
        let rim = rect_sdf(px, py, 21.0, 2.0, 43.0, 6.0);
        let neck = rect_sdf(px, py, 27.0, 6.0, 37.0, 19.0);
        let body = max32(max32(19.0 - py, py - 54.0), max32(sl, sr));
        let gs = min32(min32(rim, neck), body);
        let abs_gs = if gs < 0.0 { -gs } else { gs };
        let glass = max32(clamp01(1.9 - abs_gs), clamp01(0.5 - rim));
        let ls = max32(max32(max32(sl + 4.0, sr + 4.0), 30.0 - py), py - 51.0);
        let liq = clamp01(0.5 - ls);
        let lv = liq * (1.0 - glass);
        let a = glass + lv;
        if a > 0.0 {
            let d = clamp01((py - 30.0) / 21.0);
            let gl = clamp01(1.0 - ((px - 32.0) * (px - 32.0) + (py - 40.5) * (py - 40.5)) / 169.0);
            let boost = gl * gl * 0.6;
            let br = 14.0 + 60.0 * d;
            let bg = 165.0 + 57.0 * d;
            let bb = 233.0 - 105.0 * d;
            let lr = br + (255.0 - br) * boost;
            let lg = bg + (255.0 - bg) * boost;
            let lb = bb + (255.0 - bb) * boost;
            let o = i * 4;
            buf[o] = ((255.0 * glass + lr * lv) / a + 0.5) as u8;
            buf[o + 1] = ((255.0 * glass + lg * lv) / a + 0.5) as u8;
            buf[o + 2] = ((255.0 * glass + lb * lv) / a + 0.5) as u8;
            buf[o + 3] = (a * 255.0 + 0.5) as u8;
        }
        i += 1;
    }
    buf
}
