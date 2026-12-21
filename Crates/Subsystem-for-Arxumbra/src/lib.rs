#![allow(non_snake_case)]

pub use bevy;
pub use bevy::prelude::bevy_main;
pub use mimalloc::MiMalloc;

use bevy::app::{TaskPoolOptions, TaskPoolPlugin, TaskPoolThreadAssignmentPolicy};
use bevy::asset::RenderAssetUsages;
use bevy::image::Image;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::{PrimaryWindow, WindowResized};
#[cfg(not(target_os = "android"))]
use bevy::window::{MonitorSelection, WindowMode};

#[derive(Clone, Copy)]
pub struct PercentageRect {
    pub x: f32,
    pub y: f32,
    pub w_factor: f32,
    pub h_factor: f32,
}

#[derive(Clone, Copy)]
pub struct PackedRgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

#[derive(Clone, Copy)]
pub struct SpriteBlueprint {
    pub rect: PercentageRect,
    pub color: PackedRgb,
    pub name: &'static str,
    pub icon: &'static [u8],
}

#[derive(Clone, Copy)]
pub struct WorldDesc {
    pub sprites: &'static [SpriteBlueprint],
    pub spawns: &'static [usize],
}

#[derive(Resource)]
struct Worlds(&'static [WorldDesc]);

#[derive(Component, Clone, Copy)]
struct Place(PercentageRect);

const BLACK: PackedRgb = PackedRgb { r: 0.0, g: 0.0, b: 0.0 };

const fn hex(b: u8) -> u8 {
    match b {
        b'0'..=b'9' => b - b'0',
        b'a'..=b'f' => b - b'a' + 10,
        b'A'..=b'F' => b - b'A' + 10,
        _ => 255,
    }
}

pub const fn parse_rgb(src: &str) -> PackedRgb {
    let b = src.as_bytes();
    if b.len() != 6 {
        return BLACK;
    }
    let mut v = [0.0f32; 3];
    let mut i = 0;
    while i < 3 {
        let (h, l) = (hex(b[2 * i]), hex(b[2 * i + 1]));
        if (h | l) > 15 {
            return BLACK;
        }
        v[i] = ((h << 4) | l) as f32 / 255.0;
        i += 1;
    }
    PackedRgb { r: v[0], g: v[1], b: v[2] }
}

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
pub fn project(r: PercentageRect, w: f32, h: f32) -> (f32, f32, f32, f32) {
    (r.x, r.y, w * r.w_factor, h * r.h_factor)
}

#[inline(always)]
fn layout(r: PercentageRect, w: f32, h: f32) -> (Vec2, f32, f32) {
    let (x, y, sw, sh) = project(r, w, h);
    (Vec2::new(sw, sh), x + (sw - w) * 0.5, (h - sh) * 0.5 - y)
}

fn spawn_all(
    mut commands: Commands,
    worlds: Res<Worlds>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<bevy::asset::Assets<Image>>,
) {
    commands.spawn((Camera2d, bevy::core_pipeline::tonemapping::Tonemapping::None));
    let Some(window) = windows.iter().next() else {
        return;
    };
    let (w, h) = (window.width(), window.height());
    for world in worlds.0 {
        for (z, &i) in world.spawns.iter().enumerate() {
            let bp = &world.sprites[i];
            let (size, x, y) = layout(bp.rect, w, h);
            let mut sprite = Sprite {
                color: Color::srgb(bp.color.r, bp.color.g, bp.color.b),
                custom_size: Some(size),
                alpha_mode: bevy::sprite::SpriteAlphaMode::Blend,
                ..default()
            };
            if !bp.icon.is_empty() {
                sprite.image = images.add(Image::new(
                    Extent3d { width: 64, height: 64, depth_or_array_layers: 1 },
                    TextureDimension::D2,
                    bp.icon.to_vec(),
                    TextureFormat::Rgba8UnormSrgb,
                    RenderAssetUsages::RENDER_WORLD,
                ));
            }
            commands.spawn((sprite, Transform::from_xyz(x, y, z as f32), Place(bp.rect)));
        }
    }
}

fn resize(mut events: MessageReader<WindowResized>, mut sprites: Query<(&Place, &mut Sprite, &mut Transform)>) {
    let Some(e) = events.read().last() else {
        return;
    };
    for (place, mut sprite, mut transform) in &mut sprites {
        let (size, x, y) = layout(place.0, e.width, e.height);
        sprite.custom_size = Some(size);
        transform.translation.x = x;
        transform.translation.y = y;
    }
}

fn pool(max_threads: usize, percent: f32) -> TaskPoolThreadAssignmentPolicy {
    TaskPoolThreadAssignmentPolicy {
        min_threads: 1,
        max_threads,
        percent,
        on_thread_spawn: None,
        on_thread_destroy: None,
    }
}

pub fn run(worlds: &'static [WorldDesc]) {
    let mut window_plugin = WindowPlugin::default();
    if let Some(win) = window_plugin.primary_window.as_mut() {
        #[cfg(not(target_os = "android"))]
        {
            win.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
        }
        win.decorations = false;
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
    .insert_resource(Worlds(worlds))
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
