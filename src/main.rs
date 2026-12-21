#![allow(long_running_const_eval)]

use bevy::app::{TaskPoolOptions, TaskPoolPlugin, TaskPoolThreadAssignmentPolicy};
use bevy::asset::RenderAssetUsages;
use bevy::image::Image;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::{PrimaryWindow, WindowResized};
#[cfg(not(target_os = "android"))]
use bevy::window::{MonitorSelection, WindowMode};
use mimalloc::MiMalloc;

#[global_allocator]
static ALLOCATOR: MiMalloc = MiMalloc;

#[derive(Clone, Copy)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

#[derive(Clone, Copy)]
struct SpriteSpec {
    rect: Rect,
    color: u32,
    icon: bool,
}

#[derive(Component, Clone, Copy)]
struct Place {
    rect: Rect,
    square: bool,
}

// Compile-time Yin-Yang. These constants live directly in main.rs.
const SIZE: usize = 128;
const SAMPLES: usize = 2;
const OUT: usize = SIZE * SIZE * 4;
const DARK: [f32; 3] = [40.0, 35.0, 29.0];
const LIGHT: [f32; 3] = [238.0, 231.0, 216.0];
const BACKGROUND: [f32; 3] = [200.0, 189.0, 167.0];
const STROKE: [f32; 3] = [40.0, 35.0, 29.0];
const COS: f32 = 0.37460659;
const SIN: f32 = -0.92718385;
const ROTATE: bool = true;
const BACKGROUND_ALPHA: f32 = 0.0;
const SCALE: f32 = 0.92;
const DOT_RATIO: f32 = 0.125;
const STROKE_RATIO: f32 = 0.018;
const CORNER_RATIO: f32 = 0.22;

static YIN_YANG: [u8; OUT] = rasterize();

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


// Spawn order is the array order. No modules, worlds, indices or library crate.
static SCENE: [SpriteSpec; 3] = [
    SpriteSpec {
        rect: Rect { x: 0.0, y: 0.0, w: 1.0, h: 1.0 },
        color: 0x0a0a0d,
        icon: false,
    },
    SpriteSpec {
        rect: Rect { x: 0.0, y: 0.0, w: 0.333, h: 1.0 },
        color: 0x18181f,
        icon: false,
    },
    SpriteSpec {
        rect: Rect { x: 24.0, y: 24.0, w: 0.16, h: 0.16 },
        color: 0xffffff,
        icon: true,
    },
];

#[inline(always)]
fn color(hex: u32) -> Color {
    Color::srgb(
        ((hex >> 16) & 255) as f32 / 255.0,
        ((hex >> 8) & 255) as f32 / 255.0,
        (hex & 255) as f32 / 255.0,
    )
}

#[inline(always)]
fn layout(place: Place, width: f32, height: f32) -> (Vec2, f32, f32) {
    let rect = place.rect;
    let projected_w = width * rect.w;
    let projected_h = height * rect.h;
    let size = if place.square {
        Vec2::splat(projected_w.min(projected_h))
    } else {
        Vec2::new(projected_w, projected_h)
    };
    (
        size,
        rect.x + (projected_w - width) * 0.5,
        (height - projected_h) * 0.5 - rect.y,
    )
}

fn setup(
    mut commands: Commands,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
) {
    commands.spawn((Camera2d, bevy::core_pipeline::tonemapping::Tonemapping::None));
    let Some(window) = windows.iter().next() else { return; };
    let (width, height) = (window.width(), window.height());

    for (z, spec) in SCENE.iter().enumerate() {
        let place = Place { rect: spec.rect, square: spec.icon };
        let (size, x, y) = layout(place, width, height);
        let mut sprite = Sprite {
            color: color(spec.color),
            custom_size: Some(size),
            alpha_mode: bevy::sprite::SpriteAlphaMode::Blend,
            ..default()
        };
        if spec.icon {
            sprite.image = images.add(Image::new(
                Extent3d { width: SIZE as u32, height: SIZE as u32, depth_or_array_layers: 1 },
                TextureDimension::D2,
                YIN_YANG.to_vec(),
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::RENDER_WORLD,
            ));
        }
        commands.spawn((sprite, Transform::from_xyz(x, y, z as f32), place));
    }
}

fn resize(
    mut events: MessageReader<WindowResized>,
    mut sprites: Query<(&Place, &mut Sprite, &mut Transform)>,
) {
    let Some(event) = events.read().last() else { return; };
    for (&place, mut sprite, mut transform) in &mut sprites {
        let (size, x, y) = layout(place, event.width, event.height);
        sprite.custom_size = Some(size);
        transform.translation.x = x;
        transform.translation.y = y;
    }
}

#[inline(always)]
fn pool(max_threads: usize, percent: f32) -> TaskPoolThreadAssignmentPolicy {
    TaskPoolThreadAssignmentPolicy {
        min_threads: 1,
        max_threads,
        percent,
        on_thread_spawn: None,
        on_thread_destroy: None,
    }
}

fn run() {
    let mut window = WindowPlugin::default();
    if let Some(primary) = window.primary_window.as_mut() {
        #[cfg(not(target_os = "android"))]
        {
            primary.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
        }
        primary.decorations = false;
    }

    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin {
            task_pool_options: TaskPoolOptions {
                min_total_threads: 1,
                max_total_threads: usize::MAX,
                io: pool(4, 0.25),
                async_compute: pool(4, 0.25),
                compute: pool(usize::MAX, 1.0),
            },
        },
        bevy::time::TimePlugin,
        bevy::transform::TransformPlugin,
        bevy::diagnostic::FrameCountPlugin,
        bevy::input::InputPlugin,
        window,
        bevy::asset::AssetPlugin {
            file_path: String::from("assets"),
            processed_file_path: String::from("imported_assets/Default"),
            watch_for_changes_override: None,
            use_asset_processor_override: None,
            mode: bevy::asset::AssetMode::Unprocessed,
            meta_check: bevy::asset::AssetMetaCheck::Never,
            unapproved_path_mode: bevy::asset::UnapprovedPathMode::Forbid,
        },
        bevy::winit::WinitPlugin { run_on_any_thread: false },
        bevy::a11y::AccessibilityPlugin,
    ))
    .add_plugins((
        bevy::render::RenderPlugin::default(),
        bevy::image::ImagePlugin { default_sampler: bevy::image::ImageSamplerDescriptor::nearest() },
        bevy::mesh::MeshPlugin,
        bevy::camera::CameraPlugin,
        bevy::core_pipeline::CorePipelinePlugin,
        bevy::sprite::SpritePlugin,
        bevy::sprite_render::SpriteRenderPlugin,
    ));

    #[cfg(not(target_os = "android"))]
    app.add_plugins(bevy::render::pipelined_rendering::PipelinedRenderingPlugin);

    app.insert_resource(if cfg!(target_os = "android") {
        bevy::winit::WinitSettings::game()
    } else {
        bevy::winit::WinitSettings::desktop_app()
    })
    .insert_resource(ClearColor(Color::BLACK))
    .add_systems(Startup, setup)
    .add_systems(Update, resize)
    .run();
}

#[cfg(not(target_os = "android"))]
fn main() {
    run();
}

#[cfg(target_os = "android")]
#[bevy::prelude::bevy_main]
fn main() {
    run();
}
