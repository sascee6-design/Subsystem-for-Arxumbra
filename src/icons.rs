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
const fn abs32(value: f32) -> f32 {
    if value < 0.0 { -value } else { value }
}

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
    max32(max32(x0 - px, px - x1), max32(y0 - py, py - y1))
}

#[inline(always)]
const fn body_sdf(px: f32, py: f32) -> f32 {
    max32(
        max32(19.0 - py, py - 54.0),
        max32(
            -(35.0 * (px - 27.0) + 19.0 * (py - 19.0)) / 39.824617,
            (35.0 * (px - 37.0) - 19.0 * (py - 19.0)) / 39.824617,
        ),
    )
}

#[inline(always)]
const fn glass_sdf(px: f32, py: f32) -> f32 {
    min32(
        min32(
            rect_sdf(px, py, 21.0, 2.0, 43.0, 6.0),
            rect_sdf(px, py, 27.0, 6.0, 37.0, 19.0),
        ),
        body_sdf(px, py),
    )
}

#[inline(always)]
const fn liquid_sdf(px: f32, py: f32) -> f32 {
    max32(
        max32(
            max32(
                -(35.0 * (px - 27.0) + 19.0 * (py - 19.0)) / 39.824617 + 4.0,
                (35.0 * (px - 37.0) - 19.0 * (py - 19.0)) / 39.824617 + 4.0,
            ),
            30.0 - py,
        ),
        py - 51.0,
    )
}

#[inline(always)]
const fn glass_value(px: f32, py: f32) -> f32 {
    max32(
        clamp01(1.9 - abs32(glass_sdf(px, py))),
        clamp01(0.5 - rect_sdf(px, py, 21.0, 2.0, 43.0, 6.0)),
    )
}

#[inline(always)]
const fn liquid_value(px: f32, py: f32) -> f32 {
    clamp01(0.5 - liquid_sdf(px, py))
}

#[inline(always)]
const fn depth_value(py: f32) -> f32 {
    clamp01((py - 30.0) / 21.0)
}

#[inline(always)]
const fn glow_value(px: f32, py: f32) -> f32 {
    clamp01(1.0 - ((px - 32.0) * (px - 32.0) + (py - 40.5) * (py - 40.5)) / 169.0)
}

#[inline(always)]
const fn boost_value(px: f32, py: f32) -> f32 {
    glow_value(px, py) * glow_value(px, py) * 0.6
}

#[inline(always)]
const fn liquid_red(px: f32, py: f32) -> f32 {
    base_red(depth_value(py)) + (255.0 - base_red(depth_value(py))) * boost_value(px, py)
}

#[inline(always)]
const fn base_red(depth: f32) -> f32 {
    14.0 + 60.0 * depth
}

#[inline(always)]
const fn liquid_green(px: f32, py: f32) -> f32 {
    base_green(depth_value(py)) + (255.0 - base_green(depth_value(py))) * boost_value(px, py)
}

#[inline(always)]
const fn base_green(depth: f32) -> f32 {
    165.0 + 57.0 * depth
}

#[inline(always)]
const fn liquid_blue(px: f32, py: f32) -> f32 {
    base_blue(depth_value(py)) + (255.0 - base_blue(depth_value(py))) * boost_value(px, py)
}

#[inline(always)]
const fn base_blue(depth: f32) -> f32 {
    233.0 - 105.0 * depth
}

#[inline(always)]
const fn liquid_visible(glass: f32, liquid: f32) -> f32 {
    liquid * (1.0 - glass)
}

#[inline(always)]
const fn alpha_value(glass: f32, liquid: f32) -> f32 {
    glass + liquid_visible(glass, liquid)
}

#[inline(always)]
const fn denominator(glass: f32, liquid: f32) -> f32 {
    if alpha_value(glass, liquid) > 0.0 {
        alpha_value(glass, liquid)
    } else {
        1.0
    }
}

#[inline(always)]
const fn pixel_red(px: f32, py: f32, glass: f32, liquid: f32) -> f32 {
    (255.0 * glass + liquid_red(px, py) * liquid_visible(glass, liquid))
        / denominator(glass, liquid)
}

#[inline(always)]
const fn pixel_green(px: f32, py: f32, glass: f32, liquid: f32) -> f32 {
    (255.0 * glass + liquid_green(px, py) * liquid_visible(glass, liquid))
        / denominator(glass, liquid)
}

#[inline(always)]
const fn pixel_blue(px: f32, py: f32, glass: f32, liquid: f32) -> f32 {
    (255.0 * glass + liquid_blue(px, py) * liquid_visible(glass, liquid))
        / denominator(glass, liquid)
}

#[inline(always)]
const fn compose_pixel(px: f32, py: f32, glass: f32, liquid: f32) -> [u8; 4] {
    [
        (pixel_red(px, py, glass, liquid) + 0.5) as u8,
        (pixel_green(px, py, glass, liquid) + 0.5) as u8,
        (pixel_blue(px, py, glass, liquid) + 0.5) as u8,
        (alpha_value(glass, liquid) * 255.0 + 0.5) as u8,
    ]
}

#[inline(always)]
const fn flask_pixel(x: usize, y: usize) -> [u8; 4] {
    compose_pixel(
        x as f32 + 0.5,
        y as f32 + 0.5,
        glass_value(x as f32 + 0.5, y as f32 + 0.5),
        liquid_value(x as f32 + 0.5, y as f32 + 0.5),
    )
}

#[inline(always)]
const fn set_flask_pixel(
    mut buffer: [u8; 16384],
    x: usize,
    y: usize,
    pixel: [u8; 4],
) -> [u8; 16384] {
    buffer[(y * 64 + x) * 4] = pixel[0];
    buffer[(y * 64 + x) * 4 + 1] = pixel[1];
    buffer[(y * 64 + x) * 4 + 2] = pixel[2];
    buffer[(y * 64 + x) * 4 + 3] = pixel[3];
    buffer
}

#[inline(always)]
const fn rasterize_flask_rows(mut buffer: [u8; 16384], mut y: usize, mut x: usize) -> [u8; 16384] {
    while y < 64 {
        while x < 64 {
            buffer = set_flask_pixel(buffer, x, y, flask_pixel(x, y));
            x += 1;
        }
        x = 0;
        y += 1;
    }
    buffer
}

#[inline(always)]
const fn rasterize_flask() -> [u8; 16384] {
    rasterize_flask_rows([0u8; 16384], 0, 0)
}
