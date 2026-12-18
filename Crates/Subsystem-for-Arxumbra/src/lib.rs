#![allow(non_snake_case)]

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
    pub w_factor: f32,
    pub h_factor: f32,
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

#[repr(C)]
#[derive(Resource)]
struct Scene(&'static [WorldDesc]);

#[repr(C)]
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
    panic!("dsl: unknown sprite")
}

#[inline(always)]
fn project(rect: PercentageRect, win_w: f32, win_h: f32) -> (f32, f32, f32, f32) {
    (
        (rect.x + (win_w * rect.w_factor) * 0.5) - (win_w * 0.5),
        (win_h * 0.5) - (rect.y + (win_h * rect.h_factor) * 0.5),
        win_w * rect.w_factor,
        win_h * rect.h_factor,
    )
}

#[inline(always)]
fn spawn_all(mut commands: Commands, scene: Res<Scene>, windows: Query<&Window, With<PrimaryWindow>>) {
    commands.spawn(Camera2d);
    windows.iter().for_each(|window| {
        scene.0.iter().for_each(|world| {
            world.spawns.iter().enumerate().for_each(|(idx, &i)| {
                (|(wx, wy, sw, sh): (f32, f32, f32, f32)| {
                    commands.spawn((
                        Sprite {
                            image: Handle::Uuid(
                                bevy::asset::AssetId::<bevy::image::Image>::DEFAULT_UUID,
                                core::marker::PhantomData,
                            ),
                            texture_atlas: None,
                            color: Color::srgb(
                                world.sprites[i].color.r,
                                world.sprites[i].color.g,
                                world.sprites[i].color.b,
                            ),
                            flip_x: false,
                            flip_y: false,
                            custom_size: Some(Vec2::new(sw, sh)),
                            rect: None,
                            image_mode: bevy::sprite::SpriteImageMode::Auto,
                            alpha_mode: bevy::sprite::SpriteAlphaMode::Blend,
                        },
                        Transform::from_xyz(wx, wy, idx as f32),
                        Rect(world.sprites[i].rect),
                    ));
                })(project(world.sprites[i].rect, window.width(), window.height()));
            });
        });
    });
}

#[inline(always)]
fn resize(mut events: MessageReader<WindowResized>, mut sprites: Query<(&Rect, &mut Sprite, &mut Transform)>) {
    events.read().for_each(|event| {
        sprites.iter_mut().for_each(|(rect, mut sprite, mut transform)| {
            (|(wx, wy, sw, sh): (f32, f32, f32, f32)| {
                sprite.custom_size = Some(Vec2::new(sw, sh));
                transform.translation.x = wx;
                transform.translation.y = wy;
            })(project(rect.0, event.width, event.height));
        });
    });
}

#[inline(always)]
fn winit_settings() -> bevy::winit::WinitSettings {
    #[cfg(target_os = "android")]
    return bevy::winit::WinitSettings::game();
    #[cfg(not(target_os = "android"))]
    bevy::winit::WinitSettings::desktop_app()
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
            (|mut p: WindowPlugin| {
                match p.primary_window.as_mut() {
                    Some(w) => {
                        w.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
                        w.decorations = false;
                    }
                    None => {}
                }
                p
            })(WindowPlugin::default()),
            bevy::asset::AssetPlugin {
                file_path: String::from("assets"),
                processed_file_path: String::from("imported_assets/Default"),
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
        .insert_resource(winit_settings())
        .insert_resource(ClearColor(Color::srgb(0.0, 0.0, 0.0)))
        .insert_resource(bevy::a11y::AccessibilityRequested::default())
        .insert_resource(bevy::a11y::ManageAccessibilityUpdates::default())
        .insert_resource(bevy::diagnostic::FrameCount::default())
        .insert_resource(Scene(worlds))
        .add_systems(Startup, spawn_all)
        .add_systems(Update, resize)
        .run();
}

#[macro_export]
macro_rules! Bootstrap {
    (@done ($($worlds:tt)*)) => {{
        static WORLDS: &[$crate::WorldDesc] = &[$($worlds)*];
        $crate::run(WORLDS)
    }};
    (@roots ($($worlds:tt)*) Subsystem_for_Arxumbra::World_initialization($name:literal) { $($body:tt)* } $($rest:tt)*) => {
        $crate::Bootstrap! { @world ($($worlds)*) ($($rest)*) ($name) () () () ($($body)*) }
    };
    (@roots ($($worlds:tt)*) , $($rest:tt)*) => {
        $crate::Bootstrap! { @roots ($($worlds)*) $($rest)* }
    };
    (@roots ($($worlds:tt)*)) => {
        $crate::Bootstrap! { @done ($($worlds)*) }
    };
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($init_name:literal) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) (, $($body:tt)*)) => {
        $crate::Bootstrap! { @world ($($worlds)*) ($($rest)*) ($init_name) ($($checks)*) ($($inits)*) ($($spawns)*) ($($body)*) }
    };
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($init_name:literal) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) (Subsystem_for_Arxumbra::Sprite_initialization($sname:literal) { X: $x:expr, Y: $y:expr, W: $w:expr, H: $h:expr, C: $color:tt $(,)? } $($body:tt)*)) => {
        $crate::Bootstrap! { @world ($($worlds)*) ($($rest)*) ($init_name)
            ($($checks)* const _: () = assert!((($w as f32) >= 0.0) && (($w as f32) <= 100.0) && (($h as f32) >= 0.0) && (($h as f32) <= 100.0));)
            ($($inits)* $crate::SpriteBlueprint {
                name: $sname,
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
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($init_name:literal) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) (Subsystem_for_Arxumbra::World_spawning($wname:literal) { $(Subsystem_for_Arxumbra::Sprite_spawning($pname:literal) {} $(,)?)* } $($body:tt)*)) => {
        $crate::Bootstrap! { @world ($($worlds)*) ($($rest)*) ($init_name)
            ($($checks)* const _: () = assert!($crate::str_eq($wname, $init_name));)
            ($($inits)*)
            ($($spawns)* $($crate::index_of(BLUEPRINTS, $pname),)*)
            ($($body)*) }
    };
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($init_name:literal) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) ()) => {
        $crate::Bootstrap! { @roots ($($worlds)* {
            $($checks)*
            const BLUEPRINTS: &[$crate::SpriteBlueprint] = &[$($inits)*];
            const SPAWNS: &[usize] = &[$($spawns)*];
            $crate::WorldDesc { sprites: BLUEPRINTS, spawns: SPAWNS }
        },) $($rest)* }
    };
    ($($t:tt)*) => {
        $crate::Bootstrap! { @roots () $($t)* }
    };
}

#[bevy_main]
#[inline(always)]
pub fn main() {
    Bootstrap! {
        Subsystem_for_Arxumbra::World_initialization( "Home" ) {
            Subsystem_for_Arxumbra::Sprite_initialization( "Background" ) {
                X: 0,
                Y: 0,
                W: 100,
                H: 100,
                C: 0A0A0D
            },
            Subsystem_for_Arxumbra::Sprite_initialization( "Panel" ) {
                X: 0,
                Y: 0,
                W: 33.3,
                H: 100,
                C: 18181F
            },

            Subsystem_for_Arxumbra::World_spawning( "Home" ) {
                Subsystem_for_Arxumbra::Sprite_spawning( "Background" ) {},
                Subsystem_for_Arxumbra::Sprite_spawning( "Panel" ) {}
            }
        }
    };
}
