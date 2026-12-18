#![allow(non_snake_case)]
#![allow(stable_features)]
#![feature(const_fn_floating_point_arithmetic)]

use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode, WindowResized};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PackedRgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PercentageRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpriteBlueprint {
    pub name: &'static str,
    pub rect: PercentageRect,
    pub color: PackedRgb,
}

#[repr(C)]
pub struct WorldDesc {
    pub sprites: &'static [SpriteBlueprint],
    pub spawns: &'static [usize],
}

#[derive(Resource)]
struct Scene(&'static [WorldDesc]);

#[derive(Component)]
struct Rect(PercentageRect);

#[inline(always)]
const fn nibble(byte: u8) -> u16 {
    match byte {
        b'0'..=b'9' => (byte - b'0') as u16,
        b'a'..=b'f' => (byte - b'a') as u16 + 10,
        b'A'..=b'F' => (byte - b'A') as u16 + 10,
        _ => 65535,
    }
}

#[inline(always)]
pub const fn parse_rgb(src: &str) -> PackedRgb {
    let bytes = src.as_bytes();
    if bytes.len() != 6 {
        return PackedRgb { r: 0.0, g: 0.0, b: 0.0 };
    }
    let n0 = nibble(bytes[0]);
    let n1 = nibble(bytes[1]);
    let n2 = nibble(bytes[2]);
    let n3 = nibble(bytes[3]);
    let n4 = nibble(bytes[4]);
    let n5 = nibble(bytes[5]);
    if (n0 | n1 | n2 | n3 | n4 | n5) > 15 {
        return PackedRgb { r: 0.0, g: 0.0, b: 0.0 };
    }
    PackedRgb {
        r: (((n0 << 4) | n1) as u8) as f32 / 255.0,
        g: (((n2 << 4) | n3) as u8) as f32 / 255.0,
        b: (((n4 << 4) | n5) as u8) as f32 / 255.0,
    }
}

#[inline(always)]
pub const fn index_of(table: &[SpriteBlueprint], name: &str) -> usize {
    let n = name.as_bytes();
    let mut i = 0;
    while i < table.len() {
        let b = table[i].name.as_bytes();
        let mut j = 0;
        let mut hit = b.len() == n.len();
        while hit && j < n.len() {
            if b[j] != n[j] {
                hit = false;
            }
            j += 1;
        }
        if hit {
            return i;
        }
        i += 1;
    }
    panic!("dsl: unknown sprite")
}

#[inline(always)]
fn spawn_all(mut commands: Commands, scene: Res<Scene>, windows: Query<&Window, With<PrimaryWindow>>) {
    commands.spawn(Camera2d);
    for window in windows.iter() {
        for world in scene.0.iter() {
            for &i in world.spawns.iter() {
                commands.spawn((
                    Sprite {
                        color: Color::srgb(
                            world.sprites[i].color.r,
                            world.sprites[i].color.g,
                            world.sprites[i].color.b,
                        ),
                        custom_size: Some(Vec2::new(
                            window.width() * (world.sprites[i].rect.w * 0.01),
                            window.height() * (world.sprites[i].rect.h * 0.01),
                        )),
                        ..Default::default()
                    },
                    Transform::from_xyz(world.sprites[i].rect.x, world.sprites[i].rect.y, 0.0),
                    Rect(world.sprites[i].rect),
                ));
            }
        }
    }
}

#[inline(always)]
fn resize(mut events: MessageReader<WindowResized>, mut sprites: Query<(&Rect, &mut Sprite, &mut Transform)>) {
    for event in events.read() {
        for (rect, mut sprite, mut transform) in sprites.iter_mut() {
            sprite.custom_size = Some(Vec2::new(
                event.width * (rect.0.w * 0.01),
                event.height * (rect.0.h * 0.01),
            ));
            transform.translation.x = rect.0.x;
            transform.translation.y = rect.0.y;
        }
    }
}

#[inline(always)]
pub fn run(worlds: &'static [WorldDesc]) {
    App::new()
        .add_plugins((
            bevy::app::PanicHandlerPlugin,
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
            WindowPlugin {
                primary_window: Some(Window {
                    mode: WindowMode::BorderlessFullscreen(MonitorSelection::Current),
                    decorations: false,
                    ..Default::default()
                }),
                ..Default::default()
            },
            bevy::asset::AssetPlugin {
                file_path: "assets".to_string(),
                processed_file_path: "imported_assets/Default".to_string(),
                watch_for_changes_override: None,
                use_asset_processor_override: None,
                mode: bevy::asset::AssetMode::Unprocessed,
                meta_check: bevy::asset::AssetMetaCheck::Always,
                unapproved_path_mode: bevy::asset::UnapprovedPathMode::Forbid,
            },
            bevy::winit::WinitPlugin { run_on_any_thread: false },
        ))
        .add_plugins((
            bevy::render::RenderPlugin::default(),
            bevy::image::ImagePlugin {
                default_sampler: bevy::image::ImageSamplerDescriptor::linear(),
            },
            bevy::mesh::MeshPlugin,
            bevy::camera::CameraPlugin,
            bevy::render::pipelined_rendering::PipelinedRenderingPlugin,
            bevy::core_pipeline::CorePipelinePlugin,
            bevy::sprite::SpritePlugin,
            bevy::sprite_render::SpriteRenderPlugin,
        ))
        .insert_resource(bevy::winit::WinitSettings::desktop_app())
        .insert_resource(ClearColor(Color::srgb(0.0, 0.0, 0.0)))
        .insert_resource(Scene(worlds))
        .add_systems(Startup, spawn_all)
        .add_systems(Update, resize)
        .run();
}

#[bevy_main]
pub fn main() {
    run(&[]);
}

#[macro_export]
macro_rules! Bootstrap {
    (@done ($($worlds:tt)*)) => {{
        static WORLDS: &[Subsystem_for_Arxumbra::WorldDesc] = &[$($worlds)*];
        Subsystem_for_Arxumbra::run(WORLDS)
    }};
    (@roots ($($worlds:tt)*) Subsystem_for_Arxumbra::World_initialization($name:literal) { $($body:tt)* } $($rest:tt)*) => {
        $crate::Bootstrap! { @world ($($worlds)*) ($($rest)*) () () () ($($body)*) }
    };
    (@roots ($($worlds:tt)*) , $($rest:tt)*) => {
        $crate::Bootstrap! { @roots ($($worlds)*) $($rest)* }
    };
    (@roots ($($worlds:tt)*)) => {
        $crate::Bootstrap! { @done ($($worlds)*) }
    };
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) (, $($body:tt)*)) => {
        $crate::Bootstrap! { @world ($($worlds)*) ($($rest)*) ($($checks)*) ($($inits)*) ($($spawns)*) ($($body)*) }
    };
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) (Subsystem_for_Arxumbra::Sprite_initialization($sname:literal) { X: $x:expr, Y: $y:expr, W: $w:expr, H: $h:expr, C: $color:tt $(,)? } $($body:tt)*)) => {
        $crate::Bootstrap! { @world ($($worlds)*) ($($rest)*)
            ($($checks)* const _: () = assert!(($w >= 0) && ($w <= 100) && ($h >= 0) && ($h <= 100));)
            ($($inits)* Subsystem_for_Arxumbra::SpriteBlueprint {
                name: $sname,
                rect: Subsystem_for_Arxumbra::PercentageRect {
                    x: ($x as f32),
                    y: ($y as f32),
                    w: ($w as f32),
                    h: ($h as f32),
                },
                color: Subsystem_for_Arxumbra::parse_rgb(stringify!($color)),
            },)
            ($($spawns)*)
            ($($body)*) }
    };
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) (Subsystem_for_Arxumbra::World_spawning($wname:literal) { $(Subsystem_for_Arxumbra::Sprite_spawning($pname:literal) {} $(,)?)* } $($body:tt)*)) => {
        $crate::Bootstrap! { @world ($($worlds)*) ($($rest)*) ($($checks)*) ($($inits)*)
            ($($spawns)* $(Subsystem_for_Arxumbra::index_of(BLUEPRINTS, $pname),)*)
            ($($body)*) }
    };
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) ()) => {
        $crate::Bootstrap! { @roots ($($worlds)* {
            $($checks)*
            const BLUEPRINTS: &[Subsystem_for_Arxumbra::SpriteBlueprint] = &[$($inits)*];
            const SPAWNS: &[usize] = &[$($spawns)*];
            Subsystem_for_Arxumbra::WorldDesc { sprites: BLUEPRINTS, spawns: SPAWNS }
        },) $($rest)* }
    };
    ($($t:tt)*) => {
        $crate::Bootstrap! { @roots () $($t)* }
    };
}
