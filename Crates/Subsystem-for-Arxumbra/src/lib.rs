#![allow(non_snake_case)]

pub use bevy;
pub use bevy::prelude::bevy_main;
pub use mimalloc::MiMalloc;

use bevy::asset::{AssetId, AssetMode, AssetMetaCheck, AssetPlugin, Assets, RenderAssetUsages, UnapprovedPathMode};
use bevy::camera::CameraPlugin;
use bevy::core_pipeline::CorePipelinePlugin;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::diagnostic::FrameCountPlugin;
use bevy::image::{Image, ImagePlugin, ImageSamplerDescriptor};
use bevy::input::InputPlugin;
use bevy::mesh::MeshPlugin;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::{SpriteAlphaMode, SpritePlugin};
use bevy::sprite_render::SpriteRenderPlugin;
use bevy::time::TimePlugin;
use bevy::transform::TransformPlugin;
use bevy::window::{CursorGrabMode, CursorOptions, ExitCondition, PrimaryWindow, WindowMode, WindowPlugin, WindowResized};
#[cfg(not(target_os = "android"))]
use bevy::window::MonitorSelection;
use bevy::winit::{UpdateMode, WinitPlugin, WinitSettings};
use core::marker::PhantomData;
use core::time::Duration;

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct PercentageRect {
    pub x: f32,
    pub y: f32,
    pub w_factor: f32,
    pub h_factor: f32,
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct PackedRgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

#[repr(C, align(32))]
#[derive(Clone, Copy)]
pub struct SpriteBlueprint {
    pub rect: PercentageRect,
    pub color: PackedRgb,
    pub name: &'static str,
    pub icon: &'static [u8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorldDesc {
    pub sprites: &'static [SpriteBlueprint],
    pub spawns: &'static [usize],
}

#[repr(C)]
#[derive(Resource)]
struct Scene(&'static [WorldDesc]);

#[repr(C)]
#[derive(Component, Clone, Copy)]
struct Rect(PercentageRect);

#[repr(u8)]
#[derive(Component, Clone, Copy)]
enum HudRole {
    Emblem = 0,
    Title = 1,
    Rule = 2,
}

#[inline(always)]
const fn platform_title() -> &'static str {
    #[cfg(target_os = "android")]
    {
        "Android-Subsystem-for-Arxumbra"
    }
    #[cfg(target_os = "linux")]
    {
        "Linux-Subsystem-for-Arxumbra"
    }
    #[cfg(target_os = "macos")]
    {
        "macOS-Subsystem-for-Arxumbra"
    }
    #[cfg(target_os = "windows")]
    {
        "Windows-Subsystem-for-Arxumbra"
    }
    #[cfg(not(any(target_os = "android", target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        "Subsystem-for-Arxumbra"
    }
}

#[inline(always)]
const fn glyph_rows(ch: u8) -> [u8; 7] {
    match ch {
        b'-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        b'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        b'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        b'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        b'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        b'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        b'a' => [0x00, 0x00, 0x0E, 0x01, 0x0F, 0x11, 0x0F],
        b'b' => [0x10, 0x10, 0x1E, 0x11, 0x11, 0x11, 0x1E],
        b'c' => [0x00, 0x00, 0x0E, 0x11, 0x10, 0x11, 0x0E],
        b'd' => [0x01, 0x01, 0x0F, 0x11, 0x11, 0x11, 0x0F],
        b'e' => [0x00, 0x00, 0x0E, 0x11, 0x1F, 0x10, 0x0E],
        b'f' => [0x06, 0x09, 0x08, 0x1E, 0x08, 0x08, 0x08],
        b'i' => [0x04, 0x00, 0x0C, 0x04, 0x04, 0x04, 0x0E],
        b'm' => [0x00, 0x00, 0x1A, 0x15, 0x15, 0x15, 0x15],
        b'n' => [0x00, 0x00, 0x1E, 0x11, 0x11, 0x11, 0x11],
        b'o' => [0x00, 0x00, 0x0E, 0x11, 0x11, 0x11, 0x0E],
        b'r' => [0x00, 0x00, 0x16, 0x19, 0x10, 0x10, 0x10],
        b's' => [0x00, 0x00, 0x0F, 0x10, 0x0E, 0x01, 0x1E],
        b't' => [0x08, 0x08, 0x1E, 0x08, 0x08, 0x09, 0x06],
        b'u' => [0x00, 0x00, 0x11, 0x11, 0x11, 0x13, 0x0D],
        b'w' => [0x00, 0x00, 0x11, 0x11, 0x15, 0x15, 0x0A],
        b'x' => [0x00, 0x00, 0x11, 0x0A, 0x04, 0x0A, 0x11],
        b'y' => [0x00, 0x00, 0x11, 0x11, 0x0F, 0x01, 0x0E],
        _ => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    }
}

#[inline(always)]
fn clamp01(x: f32) -> f32 {
    if x < 0.0 {
        0.0
    } else if x > 1.0 {
        1.0
    } else {
        x
    }
}

#[inline(always)]
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = clamp01((x - e0) / (e1 - e0));
    t * t * (3.0 - 2.0 * t)
}

#[inline(always)]
fn build_emblem_rgba(size: u32) -> Vec<u8> {
    let mut out = vec![0u8; (size * size * 4) as usize];
    let inv = 2.0 / size as f32;
    let mut y = 0u32;
    while y < size {
        let ny = (y as f32 + 0.5) * inv - 1.0;
        let mut x = 0u32;
        while x < size {
            let nx = (x as f32 + 0.5) * inv - 1.0;
            let rad = (nx * nx + ny * ny).sqrt();
            let ring = (rad - 0.80).abs() - 0.055;
            let ex = nx - 0.30;
            let ey = ny + 0.30;
            let notch = 1.0 - smoothstep(0.32, 0.36, (ex * ex + ey * ey).sqrt());
            let a_ring = (1.0 - smoothstep(-0.02, 0.02, ring)) * (1.0 - 0.72 * notch);
            let manhattan = nx.abs() + ny.abs();
            let a_core = 1.0 - smoothstep(-0.02, 0.02, manhattan - 0.44);
            let a_hole = 1.0 - smoothstep(-0.02, 0.02, manhattan - 0.24);
            let shell = a_core * (1.0 - a_hole);
            let bx = nx.clamp(-0.58, 0.58);
            let bar_d = ((nx - bx) * (nx - bx) + ny * ny).sqrt() - 0.028;
            let a_bar = (1.0 - smoothstep(-0.018, 0.018, bar_d)) * (1.0 - a_hole);
            let dx = nx - 0.56;
            let dy = ny + 0.56;
            let a_dot = 1.0 - smoothstep(-0.02, 0.02, (dx * dx + dy * dy).sqrt() - 0.085);
            let mut alpha = a_ring * 0.92;
            if shell > alpha {
                alpha = shell;
            }
            if a_bar * 0.82 > alpha {
                alpha = a_bar * 0.82;
            }
            if a_dot > alpha {
                alpha = a_dot;
            }
            let hi = if shell > a_dot { shell } else { a_dot };
            let lum = (clamp01(0.88 + 0.12 * hi) * 255.0) as u8;
            let a = (clamp01(alpha) * 255.0) as u8;
            let idx = ((y * size + x) * 4) as usize;
            out[idx] = lum;
            out[idx + 1] = lum;
            out[idx + 2] = lum;
            out[idx + 3] = a;
            x += 1;
        }
        y += 1;
    }
    out
}

#[inline(always)]
fn build_title_rgba(text: &str) -> (u32, u32, Vec<u8>) {
    let bytes = text.as_bytes();
    let scale = 2u32;
    let w = (bytes.len() as u32) * 6 * scale;
    let h = 7 * scale;
    let mut out = vec![0u8; (w * h * 4) as usize];
    let mut i = 0usize;
    while i < bytes.len() {
        let rows = glyph_rows(bytes[i]);
        let mut r = 0u32;
        while r < 7 {
            let bits = rows[r as usize];
            let mut c = 0u32;
            while c < 5 {
                if ((bits >> (4 - c)) & 1) != 0 {
                    let mut dy = 0u32;
                    while dy < scale {
                        let py = r * scale + dy;
                        let mut dx = 0u32;
                        while dx < scale {
                            let px = ((i as u32) * 6 + c) * scale + dx;
                            let idx = ((py * w + px) * 4) as usize;
                            out[idx] = 242;
                            out[idx + 1] = 242;
                            out[idx + 2] = 242;
                            out[idx + 3] = 255;
                            dx += 1;
                        }
                        dy += 1;
                    }
                }
                c += 1;
            }
            r += 1;
        }
        i += 1;
    }
    (w, h, out)
}

#[inline(always)]
const fn hex_nibble(b: u8) -> u8 {
    match b {
        b'0'..=b'9' => b - b'0',
        b'a'..=b'f' => b - b'a' + 10,
        b'A'..=b'F' => b - b'A' + 10,
        _ => 255,
    }
}

#[inline(always)]
pub const fn parse_rgb(src: &str) -> PackedRgb {
    let b = src.as_bytes();
    if b.len() != 6 {
        return PackedRgb { r: 0.0, g: 0.0, b: 0.0 };
    }
    let r0 = hex_nibble(b[0]);
    let r1 = hex_nibble(b[1]);
    let g0 = hex_nibble(b[2]);
    let g1 = hex_nibble(b[3]);
    let b0 = hex_nibble(b[4]);
    let b1 = hex_nibble(b[5]);
    if (r0 | r1 | g0 | g1 | b0 | b1) > 15 {
        return PackedRgb { r: 0.0, g: 0.0, b: 0.0 };
    }
    const INV_255: f32 = 1.0 / 255.0;
    PackedRgb {
        r: ((r0 << 4) | r1) as f32 * INV_255,
        g: ((g0 << 4) | g1) as f32 * INV_255,
        b: ((b0 << 4) | b1) as f32 * INV_255,
    }
}

#[inline(always)]
pub const fn str_eq(a: &str, b: &str) -> bool {
    let x = a.as_bytes();
    let y = b.as_bytes();
    if x.len() != y.len() {
        return false;
    }
    let mut i = 0;
    while i < x.len() {
        if x[i] != y[i] {
            return false;
        }
        i += 1;
    }
    true
}

#[inline(always)]
pub const fn index_of(table: &[SpriteBlueprint], name: &str) -> usize {
    let mut i = 0;
    while i < table.len() {
        if str_eq(table[i].name, name) {
            return i;
        }
        i += 1;
    }
    panic!("unknown sprite")
}

#[inline(always)]
pub const fn project(r: PercentageRect, w: f32, h: f32) -> (f32, f32, f32, f32) {
    (r.x, r.y, w * r.w_factor, h * r.h_factor)
}

#[inline(always)]
fn hud_layout(role: HudRole, ww: f32, wh: f32, tw: f32, th: f32) -> (f32, f32, f32, f32) {
    let panel_w = ww * 0.333;
    let pad = 18.0;
    let icon_sz = (wh * 0.06).clamp(36.0, 56.0);
    let icon_x = pad;
    let icon_y = pad;
    match role {
        HudRole::Emblem => (icon_x, icon_y, icon_sz, icon_sz),
        HudRole::Title => {
            let max_w = (panel_w - (icon_x + icon_sz + 12.0 + pad)).max(60.0);
            let aspect = if tw > 0.0 { th / tw } else { 0.04 };
            let draw_w = max_w.min(tw * 1.15);
            let draw_h = (draw_w * aspect).max(10.0);
            let tx = icon_x + icon_sz + 12.0;
            let ty = icon_y + (icon_sz - draw_h) * 0.5;
            (tx, ty, draw_w, draw_h)
        }
        HudRole::Rule => {
            let rw = (panel_w - pad * 2.0).max(20.0);
            (pad, icon_y + icon_sz + 14.0, rw, 1.0)
        }
    }
}

#[inline(always)]
fn spawn_all(
    mut commands: Commands,
    scene: Res<Scene>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
) {
    commands.spawn((Camera2d, Tonemapping::None));
    let Some(window) = windows.iter().next() else {
        return;
    };
    let ww = window.width();
    let wh = window.height();
    let hw = ww * 0.5;
    let hh = wh * 0.5;
    let default_img: Handle<Image> = Handle::Uuid(AssetId::<Image>::DEFAULT_UUID, PhantomData);
    let mut z = 0usize;
    for world in scene.0 {
        for &si in world.spawns {
            let bp = &world.sprites[si];
            let (x, y, w, h) = project(bp.rect, ww, wh);
            let image = if bp.icon.is_empty() {
                default_img.clone()
            } else {
                images.add(Image::new(
                    Extent3d {
                        width: 64,
                        height: 64,
                        depth_or_array_layers: 1,
                    },
                    TextureDimension::D2,
                    bp.icon.to_vec(),
                    TextureFormat::Rgba8UnormSrgb,
                    RenderAssetUsages::RENDER_WORLD,
                ))
            };
            commands.spawn((
                Sprite {
                    image,
                    texture_atlas: None,
                    color: Color::srgb(bp.color.r, bp.color.g, bp.color.b),
                    flip_x: false,
                    flip_y: false,
                    custom_size: Some(Vec2::new(w, h)),
                    rect: None,
                    image_mode: SpriteImageMode::Auto,
                    alpha_mode: SpriteAlphaMode::Blend,
                },
                Transform {
                    translation: Vec3::new(x + w * 0.5 - hw, hh - (y + h * 0.5), z as f32),
                    rotation: Quat::IDENTITY,
                    scale: Vec3::ONE,
                },
                Rect(bp.rect),
            ));
            z += 1;
        }
    }

    let title_str = platform_title();
    let (tw, th, title_rgba) = build_title_rgba(title_str);
    let emblem_rgba = build_emblem_rgba(128);
    let emblem_handle = images.add(Image::new(
        Extent3d {
            width: 128,
            height: 128,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        emblem_rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    ));
    let title_handle = images.add(Image::new(
        Extent3d {
            width: tw,
            height: th,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        title_rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    ));

    let (ex, ey, ew, eh) = hud_layout(HudRole::Emblem, ww, wh, tw as f32, th as f32);
    commands.spawn((
        Sprite {
            image: emblem_handle,
            texture_atlas: None,
            color: Color::srgb(1.0, 1.0, 1.0),
            flip_x: false,
            flip_y: false,
            custom_size: Some(Vec2::new(ew, eh)),
            rect: None,
            image_mode: SpriteImageMode::Auto,
            alpha_mode: SpriteAlphaMode::Blend,
        },
        Transform {
            translation: Vec3::new(ex + ew * 0.5 - hw, hh - (ey + eh * 0.5), (z + 1) as f32),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        HudRole::Emblem,
    ));

    let (tx, ty, dw, dh) = hud_layout(HudRole::Title, ww, wh, tw as f32, th as f32);
    commands.spawn((
        Sprite {
            image: title_handle,
            texture_atlas: None,
            color: Color::srgb(1.0, 1.0, 1.0),
            flip_x: false,
            flip_y: false,
            custom_size: Some(Vec2::new(dw, dh)),
            rect: None,
            image_mode: SpriteImageMode::Auto,
            alpha_mode: SpriteAlphaMode::Blend,
        },
        Transform {
            translation: Vec3::new(tx + dw * 0.5 - hw, hh - (ty + dh * 0.5), (z + 2) as f32),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        HudRole::Title,
    ));

    let (rx, ry, rw, rh) = hud_layout(HudRole::Rule, ww, wh, tw as f32, th as f32);
    commands.spawn((
        Sprite {
            image: default_img,
            texture_atlas: None,
            color: Color::srgb(0.16, 0.16, 0.16),
            flip_x: false,
            flip_y: false,
            custom_size: Some(Vec2::new(rw, rh)),
            rect: None,
            image_mode: SpriteImageMode::Auto,
            alpha_mode: SpriteAlphaMode::Blend,
        },
        Transform {
            translation: Vec3::new(rx + rw * 0.5 - hw, hh - (ry + rh * 0.5), (z + 3) as f32),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        },
        HudRole::Rule,
    ));
}

#[inline(always)]
fn resize(
    mut events: MessageReader<WindowResized>,
    mut sprites: Query<(&Rect, &mut Sprite, &mut Transform), Without<HudRole>>,
    mut hud: Query<(&HudRole, &mut Sprite, &mut Transform), Without<Rect>>,
) {
    let Some(e) = events.read().last() else {
        return;
    };
    let hw = e.width * 0.5;
    let hh = e.height * 0.5;
    for (rect, mut sprite, mut transform) in &mut sprites {
        let (x, y, w, h) = project(rect.0, e.width, e.height);
        sprite.custom_size = Some(Vec2::new(w, h));
        transform.translation.x = x + w * 0.5 - hw;
        transform.translation.y = hh - (y + h * 0.5);
    }
    let tw = (platform_title().len() as f32) * 12.0;
    let th = 14.0;
    for (role, mut sprite, mut transform) in &mut hud {
        let (x, y, w, h) = hud_layout(*role, e.width, e.height, tw, th);
        sprite.custom_size = Some(Vec2::new(w, h));
        transform.translation.x = x + w * 0.5 - hw;
        transform.translation.y = hh - (y + h * 0.5);
    }
}

#[inline(always)]
pub fn run(worlds: &'static [WorldDesc]) {
    let mut primary = Window::default();
    #[cfg(target_os = "android")]
    {
        primary.mode = WindowMode::Windowed;
    }
    #[cfg(not(target_os = "android"))]
    {
        primary.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
    }
    primary.decorations = false;

    let mut app = App::new();
    app.add_plugins((
        bevy::app::TaskPoolPlugin {
            task_pool_options: bevy::app::TaskPoolOptions {
                min_total_threads: 1,
                max_total_threads: usize::MAX,
                io: bevy::app::TaskPoolThreadAssignmentPolicy {
                    min_threads: 1,
                    max_threads: 4,
                    percent: 0.25,
                    on_thread_spawn: None,
                    on_thread_destroy: None,
                },
                async_compute: bevy::app::TaskPoolThreadAssignmentPolicy {
                    min_threads: 1,
                    max_threads: 4,
                    percent: 0.25,
                    on_thread_spawn: None,
                    on_thread_destroy: None,
                },
                compute: bevy::app::TaskPoolThreadAssignmentPolicy {
                    min_threads: 1,
                    max_threads: usize::MAX,
                    percent: 1.0,
                    on_thread_spawn: None,
                    on_thread_destroy: None,
                },
            },
        },
        TimePlugin,
        TransformPlugin,
        FrameCountPlugin,
        InputPlugin,
        WindowPlugin {
            primary_window: Some(primary),
            primary_cursor_options: Some(CursorOptions {
                visible: true,
                grab_mode: CursorGrabMode::None,
                hit_test: true,
            }),
            exit_condition: ExitCondition::OnAllClosed,
            close_when_requested: true,
        },
        AssetPlugin {
            file_path: String::from("assets"),
            processed_file_path: String::from("imported_assets/Default"),
            watch_for_changes_override: None,
            use_asset_processor_override: None,
            mode: AssetMode::Unprocessed,
            meta_check: AssetMetaCheck::Never,
            unapproved_path_mode: UnapprovedPathMode::Forbid,
        },
        WinitPlugin {
            run_on_any_thread: false,
        },
        bevy::a11y::AccessibilityPlugin,
    ))
    .add_plugins((
        RenderPlugin::default(),
        ImagePlugin {
            default_sampler: ImageSamplerDescriptor::nearest(),
        },
        MeshPlugin,
        CameraPlugin,
        CorePipelinePlugin,
        SpritePlugin,
        SpriteRenderPlugin,
    ));

    #[cfg(not(target_os = "android"))]
    app.add_plugins(bevy::render::pipelined_rendering::PipelinedRenderingPlugin);

    #[cfg(target_os = "android")]
    app.insert_resource(WinitSettings {
        focused_mode: UpdateMode::Continuous,
        unfocused_mode: UpdateMode::Reactive {
            wait: Duration::from_secs(1),
            react_to_device_events: false,
            react_to_user_events: true,
            react_to_window_events: true,
        },
    });
    #[cfg(not(target_os = "android"))]
    app.insert_resource(WinitSettings {
        focused_mode: UpdateMode::Reactive {
            wait: Duration::from_secs(5),
            react_to_device_events: true,
            react_to_user_events: true,
            react_to_window_events: true,
        },
        unfocused_mode: UpdateMode::Reactive {
            wait: Duration::from_secs(60),
            react_to_device_events: false,
            react_to_user_events: true,
            react_to_window_events: true,
        },
    });

    app.insert_resource(ClearColor(Color::srgb(0.031, 0.031, 0.031)))
        .insert_resource(Scene(worlds))
        .add_systems(Startup, spawn_all)
        .add_systems(Update, resize)
        .run();
}

#[macro_export]
macro_rules! bootstrap {
    (@icon ()) => { &[] };
    (@icon ($icon:expr)) => { $icon };
    (@done ($($worlds:tt)*)) => {
        #[global_allocator]
        static ALLOCATOR: $crate::MiMalloc = $crate::MiMalloc;
        static WORLDS: &[$crate::WorldDesc] = &[$($worlds)*];
        #[cfg(target_os = "android")]
        use $crate::bevy;
        #[cfg(not(target_os = "android"))]
        #[inline(always)]
        fn main() {
            $crate::run(WORLDS);
        }
        #[cfg(target_os = "android")]
        #[$crate::bevy::prelude::bevy_main]
        fn main() {
            $crate::run(WORLDS);
        }
    };
    (@roots ($($worlds:tt)*) Subsystem_for_Arxumbra::world_initialization($name:literal) { $($body:tt)* } $($rest:tt)*) => {
        $crate::bootstrap! { @world ($($worlds)*) ($($rest)*) ($name) () () () ($($body)*) }
    };
    (@roots ($($worlds:tt)*) , $($rest:tt)*) => {
        $crate::bootstrap! { @roots ($($worlds)*) $($rest)* }
    };
    (@roots ($($worlds:tt)*)) => {
        $crate::bootstrap! { @done ($($worlds)*) }
    };
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($init_name:literal) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) (, $($body:tt)*)) => {
        $crate::bootstrap! { @world ($($worlds)*) ($($rest)*) ($init_name) ($($checks)*) ($($inits)*) ($($spawns)*) ($($body)*) }
    };
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($init_name:literal) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) (Subsystem_for_Arxumbra::sprite_initialization($sname:literal) { x: $x:expr, y: $y:expr, w: $w:expr, h: $h:expr, c: $color:tt $(, i: $icon:expr)? $(,)? } $($body:tt)*)) => {
        $crate::bootstrap! { @world ($($worlds)*) ($($rest)*) ($init_name)
            ($($checks)* const _: () = assert!((($w as f32) >= 0.0) && (($w as f32) <= 100.0) && (($h as f32) >= 0.0) && (($h as f32) <= 100.0));)
            ($($inits)* $crate::SpriteBlueprint {
                name: $sname,
                icon: $crate::bootstrap!(@icon ($($icon)?)),
                rect: $crate::PercentageRect {
                    x: ($x as f32),
                    y: ($y as f32),
                    w_factor: ($w as f32) * 0.01,
                    h_factor: ($h as f32) * 0.01,
                },
                color: $crate::parse_rgb(stringify!($color)),
            },)
            ($($spawns)*)
            ($($body)*) }
    };
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($init_name:literal) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) (Subsystem_for_Arxumbra::world_spawning($wname:literal) { $(Subsystem_for_Arxumbra::sprite_spawning($pname:literal) {} $(,)?)* } $($body:tt)*)) => {
        $crate::bootstrap! { @world ($($worlds)*) ($($rest)*) ($init_name)
            ($($checks)* const _: () = assert!($crate::str_eq($wname, $init_name));)
            ($($inits)*)
            ($($spawns)* $($crate::index_of(BLUEPRINTS, $pname),)*)
            ($($body)*) }
    };
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($init_name:literal) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) ()) => {
        $crate::bootstrap! { @roots ($($worlds)* {
            $($checks)*
            const BLUEPRINTS: &[$crate::SpriteBlueprint] = &[$($inits)*];
            const SPAWNS: &[usize] = &[$($spawns)*];
            $crate::WorldDesc { sprites: BLUEPRINTS, spawns: SPAWNS }
        },) $($rest)* }
    };
    ($($t:tt)*) => {
        $crate::bootstrap! { @roots () $($t)* }
    };
}
