#![allow(non_snake_case)]

pub use bevy;
pub use bevy::prelude::bevy_main;
pub use mimalloc::MiMalloc;

use bevy::asset::{AssetId, RenderAssetUsages};
use bevy::image::Image;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode, WindowResized};
use core::marker::PhantomData;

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

#[repr(C)]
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

#[inline(always)]
const fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[inline(always)]
pub const fn parse_rgb(src: &str) -> PackedRgb {
    let b = src.as_bytes();
    if b.len() != 6 {
        return PackedRgb { r: 0.0, g: 0.0, b: 0.0 };
    }
    match (
        hex_nibble(b[0]),
        hex_nibble(b[1]),
        hex_nibble(b[2]),
        hex_nibble(b[3]),
        hex_nibble(b[4]),
        hex_nibble(b[5]),
    ) {
        (Some(r1), Some(r0), Some(g1), Some(g0), Some(b1), Some(b0)) => PackedRgb {
            r: ((r1 << 4) | r0) as f32 / 255.0,
            g: ((g1 << 4) | g0) as f32 / 255.0,
            b: ((b1 << 4) | b0) as f32 / 255.0,
        },
        _ => PackedRgb { r: 0.0, g: 0.0, b: 0.0 },
    }
}

#[inline(always)]
pub const fn str_eq(a: &str, b: &str) -> bool {
    let (x, y) = (a.as_bytes(), b.as_bytes());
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
    panic!("dsl: unknown sprite")
}

#[inline(always)]
pub fn project(rect: PercentageRect, win_w: f32, win_h: f32) -> (f32, f32, f32, f32) {
    (rect.x, rect.y, win_w * rect.w_factor, win_h * rect.h_factor)
}

#[inline(always)]
fn spawn_all(
    mut commands: Commands,
    scene: Res<Scene>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<bevy::asset::Assets<Image>>,
) {
    commands.spawn((Camera2d, bevy::render::view::Tonemapping::None));
    for window in &windows {
        let (win_w, win_h) = (window.width(), window.height());
        let (half_w, half_h) = (win_w * 0.5, win_h * 0.5);
        for world in scene.0 {
            for (idx, &sprite_index) in world.spawns.iter().enumerate() {
                let bp = &world.sprites[sprite_index];
                let (x, y, width, height) = project(bp.rect, win_w, win_h);
                let image = if bp.icon.is_empty() {
                    Handle::Uuid(AssetId::<Image>::DEFAULT_UUID, PhantomData)
                } else {
                    images.add(Image::new(
                        Extent3d { width: 64, height: 64, depth_or_array_layers: 1 },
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
                        custom_size: Some(Vec2::new(width, height)),
                        rect: None,
                        image_mode: SpriteImageMode::Auto,
                        alpha_mode: bevy::sprite::SpriteAlphaMode::Blend,
                    },
                    Transform::from_xyz(
                        x + width * 0.5 - half_w,
                        half_h - (y + height * 0.5),
                        idx as f32,
                    ),
                    Rect(bp.rect),
                ));
            }
        }
    }
}

#[inline(always)]
fn resize(
    mut events: MessageReader<WindowResized>,
    mut sprites: Query<(&Rect, &mut Sprite, &mut Transform)>,
) {
    let Some(event) = events.read().last() else {
        return;
    };
    let (win_w, win_h) = (event.width, event.height);
    let (half_w, half_h) = (win_w * 0.5, win_h * 0.5);
    for (rect, mut sprite, mut transform) in &mut sprites {
        let (x, y, width, height) = project(rect.0, win_w, win_h);
        sprite.custom_size = Some(Vec2::new(width, height));
        transform.translation.x = x + width * 0.5 - half_w;
        transform.translation.y = half_h - (y + height * 0.5);
    }
}

#[inline(always)]
pub fn run(worlds: &'static [WorldDesc]) {
    let mut window_plugin = WindowPlugin::default();
    if let Some(window) = window_plugin.primary_window.as_mut() {
        #[cfg(target_os = "android")]
        {
            window.mode = WindowMode::Windowed;
            window.decorations = false;
        }
        #[cfg(not(target_os = "android"))]
        {
            window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
            window.decorations = false;
        }
    }
    #[cfg(target_os = "android")]
    let winit_settings = bevy::winit::WinitSettings::game();
    #[cfg(not(target_os = "android"))]
    let winit_settings = bevy::winit::WinitSettings::desktop_app();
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
        bevy::time::TimePlugin,
        bevy::transform::TransformPlugin,
        bevy::input::InputPlugin,
        window_plugin,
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
        bevy::image::ImagePlugin {
            default_sampler: bevy::image::ImageSamplerDescriptor::nearest(),
        },
        bevy::mesh::MeshPlugin,
        bevy::camera::CameraPlugin,
        bevy::core_pipeline::CorePipelinePlugin,
        bevy::sprite::SpritePlugin,
        bevy::sprite_render::SpriteRenderPlugin,
    ));
    #[cfg(not(target_os = "android"))]
    app.add_plugins(bevy::render::pipelined_rendering::PipelinedRenderingPlugin);
    app.insert_resource(winit_settings)
        .insert_resource(ClearColor(Color::srgb(0.0, 0.0, 0.0)))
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
        fn main() { $crate::run(WORLDS); }
        #[cfg(target_os = "android")]
        #[$crate::bevy::prelude::bevy_main]
        #[inline(always)]
        fn main() { $crate::run(WORLDS); }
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
                rect: $crate::PercentageRect { x: ($x as f32), y: ($y as f32), w_factor: ($w as f32) * 0.01, h_factor: ($h as f32) * 0.01 },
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
    ($($t:tt)*) => { $crate::bootstrap! { @roots () $($t)* } };
}
