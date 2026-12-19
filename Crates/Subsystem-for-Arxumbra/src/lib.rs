#![allow(non_snake_case)]

pub use bevy;
pub use bevy::prelude::bevy_main;
pub use mimalloc::MiMalloc;
pub mod glyphs;

use bevy::asset::{AssetId, RenderAssetUsages};
use bevy::image::Image;
use bevy::input::mouse::{MouseButton, MouseButtonInput};
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::{CursorMoved, MonitorSelection, PrimaryWindow, WindowMode, WindowResized};
use core::marker::PhantomData;

#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct SpriteBlueprint {
    pub name: &'static str,
    pub icon: &'static [u8],
    pub rect: PercentageRect,
    pub color: PackedRgb,
    pub text: &'static str,
    pub text_image: &'static glyphs::GlyphRaster,
    pub text_color: PackedRgb,
    pub click: bool,
}

#[repr(C)]
#[derive(Component, Clone, Copy)]
pub struct Clickable {
    pub base: PackedRgb,
    pub pressed: bool,
}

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

#[repr(C)]
#[derive(Component, Clone, Copy)]
struct TextSprite {
    size: Vec2,
}

#[repr(C)]
#[derive(Resource)]
struct PointerState {
    position: Vec2,
    pressed: bool,
}

#[inline(always)]
const fn digit(byte: u8) -> bool {
    byte >= b'0' && byte <= b'9'
}

#[inline(always)]
const fn upper(byte: u8) -> bool {
    byte >= b'A' && byte <= b'F'
}

#[inline(always)]
const fn lower(byte: u8) -> bool {
    byte >= b'a' && byte <= b'f'
}

#[inline(always)]
const fn nibble(byte: u8) -> u16 {
    (digit(byte) as u16) * (byte.wrapping_sub(b'0') as u16)
        + (upper(byte) as u16) * (byte.wrapping_sub(b'A' - 10) as u16)
        + (lower(byte) as u16) * (byte.wrapping_sub(b'a' - 10) as u16)
        + (1 - (digit(byte) || upper(byte) || lower(byte)) as u16) * 65535
}

#[inline(always)]
const fn rgb_gate(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8) -> u8 {
    (((nibble(a) | nibble(b) | nibble(c) | nibble(d) | nibble(e) | nibble(f)) >> 4) == 0) as u8
}

#[inline(always)]
const fn rgb_byte(high: u8, low: u8) -> u8 {
    (((nibble(high) << 4) | nibble(low)) & 255) as u8
}

#[inline(always)]
pub const fn parse_rgb(src: &str) -> PackedRgb {
    match src.as_bytes() {
        [a, b, c, d, e, f] => PackedRgb {
            r: ((rgb_gate(*a, *b, *c, *d, *e, *f) * rgb_byte(*a, *b)) as f32) / 255.0,
            g: ((rgb_gate(*a, *b, *c, *d, *e, *f) * rgb_byte(*c, *d)) as f32) / 255.0,
            b: ((rgb_gate(*a, *b, *c, *d, *e, *f) * rgb_byte(*e, *f)) as f32) / 255.0,
        },
        _ => PackedRgb { r: 0.0, g: 0.0, b: 0.0 },
    }
}

#[inline(always)]
const fn str_eq_inner(x: &[u8], y: &[u8], mut i: usize) -> bool {
    if x.len() != y.len() {
        return false;
    }
    while i < x.len() {
        if x[i] != y[i] {
            return false;
        }
        i += 1;
    }
    true
}

#[inline(always)]
pub const fn str_eq(a: &str, b: &str) -> bool {
    str_eq_inner(a.as_bytes(), b.as_bytes(), 0)
}

#[inline(always)]
const fn index_of_inner(table: &[SpriteBlueprint], name: &str, mut i: usize) -> usize {
    while i < table.len() {
        if str_eq(table[i].name, name) {
            return i;
        }
        i += 1;
    }
    panic!("dsl: unknown sprite")
}

#[inline(always)]
pub const fn index_of(table: &[SpriteBlueprint], name: &str) -> usize {
    index_of_inner(table, name, 0)
}

#[inline(always)]
pub fn project(rect: PercentageRect, win_w: f32, win_h: f32) -> (f32, f32, f32, f32) {
    (rect.x, rect.y, win_w * rect.w_factor, win_h * rect.h_factor)
}

#[inline(always)]
fn default_image() -> Handle<Image> {
    Handle::Uuid(AssetId::<Image>::DEFAULT_UUID, PhantomData)
}

#[inline(always)]
fn tint(base: PackedRgb, factor: f32) -> Color {
    Color::srgb(
        (base.r * factor).min(1.0),
        (base.g * factor).min(1.0),
        (base.b * factor).min(1.0),
    )
}

#[inline(always)]
fn text_size(blueprint: &SpriteBlueprint) -> Vec2 {
    Vec2::new(
        blueprint.text_image.width as f32 * glyphs::TEXT_SCALE,
        blueprint.text_image.height as f32 * glyphs::TEXT_SCALE,
    )
}

#[inline(always)]
fn finish_spawn(
    mut entity: EntityCommands<'_>,
    images: &mut bevy::asset::Assets<Image>,
    blueprint: &SpriteBlueprint,
    idx: usize,
    window_width: f32,
    window_height: f32,
    projected: (f32, f32, f32, f32),
) {
    if blueprint.click {
        entity.insert(Clickable {
            base: blueprint.color,
            pressed: false,
        });
    }
    (|(wx, wy, sw, sh): (f32, f32, f32, f32)| {
        if !blueprint.text.is_empty() {
            entity.commands().spawn((
                Sprite {
                    image: images.add(glyphs::image_from_raster(blueprint.text_image)),
                    texture_atlas: None,
                    color: Color::srgb(
                        blueprint.text_color.r,
                        blueprint.text_color.g,
                        blueprint.text_color.b,
                    ),
                    flip_x: false,
                    flip_y: false,
                    custom_size: Some(text_size(blueprint)),
                    rect: None,
                    image_mode: SpriteImageMode::Auto,
                    alpha_mode: bevy::sprite::SpriteAlphaMode::Blend,
                },
                Transform::from_xyz(
                    wx + sw * 0.5 - window_width * 0.5,
                    window_height * 0.5 - (wy + sh * 0.5),
                    idx as f32 + 0.5,
                ),
                Rect(blueprint.rect),
                TextSprite {
                    size: text_size(blueprint),
                },
            ));
        }
    })(projected);
}

#[inline(always)]
fn spawn_all(
    mut commands: Commands,
    scene: Res<Scene>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<bevy::asset::Assets<Image>>,
) {
    commands.spawn((Camera2d, bevy::core_pipeline::tonemapping::Tonemapping::None));
    windows.iter().for_each(|window| {
        scene.0.iter().for_each(|world| {
            world.spawns.iter().enumerate().map(|(idx, &i)| (idx, &world.sprites[i])).for_each(|(idx, blueprint)| {
                (|(wx, wy, sw, sh): (f32, f32, f32, f32)| {
                    finish_spawn(
                        commands.spawn((
                            Sprite {
                                image: if blueprint.icon.is_empty() {
                                    default_image()
                                } else {
                                    images.add(Image::new(
                                        Extent3d {
                                            width: 64,
                                            height: 64,
                                            depth_or_array_layers: 1,
                                        },
                                        TextureDimension::D2,
                                        blueprint.icon.to_vec(),
                                        TextureFormat::Rgba8UnormSrgb,
                                        RenderAssetUsages::RENDER_WORLD,
                                    ))
                                },
                                texture_atlas: None,
                                color: Color::srgb(
                                    blueprint.color.r,
                                    blueprint.color.g,
                                    blueprint.color.b,
                                ),
                                flip_x: false,
                                flip_y: false,
                                custom_size: Some(Vec2::new(sw, sh)),
                                rect: None,
                                image_mode: SpriteImageMode::Auto,
                                alpha_mode: bevy::sprite::SpriteAlphaMode::Blend,
                            },
                            Transform::from_xyz(
                                wx + sw * 0.5 - window.width() * 0.5,
                                window.height() * 0.5 - (wy + sh * 0.5),
                                idx as f32,
                            ),
                            Rect(blueprint.rect),
                        )),
                        &mut images,
                        blueprint,
                        idx,
                        window.width(),
                        window.height(),
                        (wx, wy, sw, sh),
                    );
                })(project(blueprint.rect, window.width(), window.height()));
            });
        });
    });
}

#[inline(always)]
fn resize(
    mut events: MessageReader<WindowResized>,
    mut sprites: Query<(&Rect, &mut Sprite, &mut Transform, Option<&TextSprite>)>,
) {
    events.read().for_each(|event| {
        sprites.iter_mut().for_each(|(rect, mut sprite, mut transform, text)| {
            (|(wx, wy, sw, sh): (f32, f32, f32, f32)| {
                match text {
                    Some(text) => sprite.custom_size = Some(text.size),
                    None => sprite.custom_size = Some(Vec2::new(sw, sh)),
                }
                transform.translation.x = wx + sw * 0.5 - event.width * 0.5;
                transform.translation.y = event.height * 0.5 - (wy + sh * 0.5);
            })(project(rect.0, event.width, event.height));
        });
    });
}

#[inline(always)]
fn interact_clickable(
    mut cursor: MessageReader<CursorMoved>,
    mut mouse: MessageReader<MouseButtonInput>,
    mut touch: MessageReader<TouchInput>,
    mut pointer: ResMut<PointerState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut sprites: Query<(&Rect, &mut Clickable, &mut Sprite)>,
) {
    cursor.read().for_each(|event| {
        pointer.position = event.position;
    });
    mouse.read().for_each(|event| {
        if event.button == MouseButton::Left {
            pointer.pressed = event.state == ButtonState::Pressed;
        }
    });
    touch.read().for_each(|event| {
        pointer.position = event.position;
        pointer.pressed = matches!(event.phase, TouchPhase::Started | TouchPhase::Moved);
    });
    windows.iter().for_each(|window| {
        sprites.iter_mut().for_each(|(rect, mut clickable, mut sprite)| {
            (|(x, y, w, h): (f32, f32, f32, f32)| {
                if pointer.position.x >= x
                    && pointer.position.x < x + w
                    && pointer.position.y >= y
                    && pointer.position.y < y + h
                {
                    clickable.pressed = pointer.pressed;
                    sprite.color = tint(
                        clickable.base,
                        if pointer.pressed { 0.72 } else { 1.18 },
                    );
                } else {
                    clickable.pressed = false;
                    sprite.color = tint(clickable.base, 1.0);
                }
            })(project(rect.0, window.width(), window.height()));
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
            bevy::a11y::AccessibilityPlugin,
            bevy::diagnostic::FrameCountPlugin,
        ))
        .add_plugins((
            bevy::render::RenderPlugin::default(),
            bevy::image::ImagePlugin {
                default_sampler: bevy::image::ImageSamplerDescriptor::nearest(),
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
        .insert_resource(Scene(worlds))
        .insert_resource(PointerState {
            position: Vec2::ZERO,
            pressed: false,
        })
        .add_systems(Startup, spawn_all)
        .add_systems(Update, (resize, interact_clickable).chain())
        .run();
}

#[macro_export]
macro_rules! Bootstrap {
    (@icon ()) => {
        &[]
    };
    (@icon ($icon:expr)) => {
        $icon
    };
    (@click ()) => {
        false
    };
    (@click ($click:expr)) => {
        $click
    };
    (@text ()) => {
        ""
    };
    (@text ($text:literal)) => {
        $text
    };
    (@text_image ()) => {
        $crate::Bootstrap!(@text_image (""))
    };
    (@text_image ($text:literal)) => {{
        const RASTER_DATA: [u8; $crate::glyphs::rasterized_len($text)] =
            $crate::glyphs::rasterize_fixed($text);
        const RASTER: $crate::glyphs::GlyphRaster =
            $crate::glyphs::GlyphRaster::new($text, &RASTER_DATA);
        &RASTER
    }};
    (@text_color ()) => {
        $crate::parse_rgb("FFFFFF")
    };
    (@text_color ($color:tt)) => {
        $crate::parse_rgb(stringify!($color))
    };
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
        #[ $crate::bevy::prelude::bevy_main ]
        #[inline(always)]
        fn main() {
            $crate::run(WORLDS);
        }
    };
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
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($init_name:literal) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) (Subsystem_for_Arxumbra::Sprite_initialization($sname:literal) { X: $x:expr, Y: $y:expr, W: $w:expr, H: $h:expr, C: $color:tt $(, I: $icon:expr)? $(, Click: $click:expr)? $(, T: $text:literal)? $(, TC: $text_color:tt)? $(,)? } $($body:tt)*)) => {
        $crate::Bootstrap! { @world ($($worlds)*) ($($rest)*) ($init_name)
            ($($checks)* const _: () = assert!((($w as f32) >= 0.0) && (($w as f32) <= 100.0) && (($h as f32) >= 0.0) && (($h as f32) <= 100.0));)
            ($($inits)* $crate::SpriteBlueprint {
                name: $sname,
                icon: $crate::Bootstrap!(@icon ($($icon)?)),
                rect: $crate::PercentageRect {
                    x: ($x as f32),
                    y: ($y as f32),
                    w_factor: ($w as f32) * 0.01,
                    h_factor: ($h as f32) * 0.01,
                },
                color: $crate::parse_rgb(stringify!($color)),
                text: $crate::Bootstrap!(@text ($($text)?)),
                text_image: $crate::Bootstrap!(@text_image ($($text)?)),
                text_color: $crate::Bootstrap!(@text_color ($($text_color)?)),
                click: $crate::Bootstrap!(@click ($($click)?)),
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
