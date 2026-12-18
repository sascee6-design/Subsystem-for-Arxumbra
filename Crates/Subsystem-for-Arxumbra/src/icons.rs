const FLASK_BUFFER: [u8; 16384] = rasterize_flask();

pub const FLASK: &[u8] = &FLASK_BUFFER;

#[inline(always)]
const fn clamp01(value: f32) -> f32 {
    if value < 0.0 {
        0.0
    } else if value > 1.0 {
        1.0
    } else {
        value
    }
}

#[inline(always)]
const fn rect_sdf(px: f32, py: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let mut distance = x0 - px;
    let edge = px - x1;
    if edge > distance {
        distance = edge;
    }
    let edge = y0 - py;
    if edge > distance {
        distance = edge;
    }
    let edge = py - y1;
    if edge > distance {
        distance = edge;
    }
    distance
}

#[inline(always)]
const fn body_sdf(px: f32, py: f32) -> f32 {
    let top = 19.0 - py;
    let bottom = py - 54.0;
    let left = -(35.0 * (px - 27.0) + 19.0 * (py - 19.0)) / 39.824617;
    let right = (35.0 * (px - 37.0) - 19.0 * (py - 19.0)) / 39.824617;
    let mut distance = top;
    if bottom > distance {
        distance = bottom;
    }
    if left > distance {
        distance = left;
    }
    if right > distance {
        distance = right;
    }
    distance
}

#[inline(always)]
const fn glass_sdf(px: f32, py: f32) -> f32 {
    let rim = rect_sdf(px, py, 21.0, 2.0, 43.0, 6.0);
    let neck = rect_sdf(px, py, 27.0, 6.0, 37.0, 19.0);
    let body = body_sdf(px, py);
    let mut distance = rim;
    if neck < distance {
        distance = neck;
    }
    if body < distance {
        distance = body;
    }
    distance
}

#[inline(always)]
const fn liquid_sdf(px: f32, py: f32) -> f32 {
    let left = -(35.0 * (px - 27.0) + 19.0 * (py - 19.0)) / 39.824617 + 4.0;
    let right = (35.0 * (px - 37.0) - 19.0 * (py - 19.0)) / 39.824617 + 4.0;
    let top = 30.0 - py;
    let bottom = py - 51.0;
    let mut distance = left;
    if right > distance {
        distance = right;
    }
    if top > distance {
        distance = top;
    }
    if bottom > distance {
        distance = bottom;
    }
    distance
}

#[inline(always)]
const fn rasterize_flask() -> [u8; 16384] {
    let mut buffer = [0u8; 16384];
    let mut y = 0usize;
    while y < 64 {
        let mut x = 0usize;
        while x < 64 {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let glass_distance = glass_sdf(px, py);
            let glass_absolute = if glass_distance < 0.0 {
                -glass_distance
            } else {
                glass_distance
            };
            let mut glass = clamp01(1.9 - glass_absolute);
            let rim_fill = clamp01(0.5 - rect_sdf(px, py, 21.0, 2.0, 43.0, 6.0));
            if rim_fill > glass {
                glass = rim_fill;
            }
            let liquid = clamp01(0.5 - liquid_sdf(px, py));
            let depth = clamp01((py - 30.0) / 21.0);
            let glow_x = px - 32.0;
            let glow_y = py - 40.5;
            let glow = clamp01(1.0 - (glow_x * glow_x + glow_y * glow_y) / 169.0);
            let boost = glow * glow * 0.6;
            let base_red = 14.0 + 60.0 * depth;
            let base_green = 165.0 + 57.0 * depth;
            let base_blue = 233.0 - 105.0 * depth;
            let liquid_red = base_red + (255.0 - base_red) * boost;
            let liquid_green = base_green + (255.0 - base_green) * boost;
            let liquid_blue = base_blue + (255.0 - base_blue) * boost;
            let liquid_visible = liquid * (1.0 - glass);
            let alpha = glass + liquid_visible;
            let denominator = if alpha > 0.0 { alpha } else { 1.0 };
            let red = (255.0 * glass + liquid_red * liquid_visible) / denominator;
            let green = (255.0 * glass + liquid_green * liquid_visible) / denominator;
            let blue = (255.0 * glass + liquid_blue * liquid_visible) / denominator;
            let offset = (y * 64 + x) * 4;
            buffer[offset] = (red + 0.5) as u8;
            buffer[offset + 1] = (green + 0.5) as u8;
            buffer[offset + 2] = (blue + 0.5) as u8;
            buffer[offset + 3] = (alpha * 255.0 + 0.5) as u8;
            x += 1;
        }
        y += 1;
    }
    buffer
}
