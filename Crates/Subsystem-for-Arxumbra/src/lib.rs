pub use bevy;
pub use bevy::prelude::bevy_main;
pub use mimalloc::MiMalloc;
pub mod glyphs;

use bevy::asset::{AssetId, RenderAssetUsages};
use bevy::image::Image;
use bevy::input::ButtonState;
use bevy::input::mouse::{MouseButton, MouseButtonInput};
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::{CursorMoved, MonitorSelection, PrimaryWindow, WindowMode, WindowResized};
use core::marker::PhantomData;

#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct SpriteBlueprint {
    pub rect: PercentageRect,
    pub color: PackedRgb,
    pub text_color: PackedRgb,
    pub name: &'static str,
    pub text: &'static str,
    pub icon: &'static [u8],
    pub text_image: &'static glyphs::GlyphRaster,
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
const fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[inline(always)]
const fn rgb_channel(high: u8, low: u8) -> Option<f32> {
    match (hex_nibble(high), hex_nibble(low)) {
        (Some(high), Some(low)) => Some(((high << 4 | low) as f32) / 255.0),
        _ => None,
    }
}

#[inline(always)]
pub const fn parse_rgb(src: &str) -> PackedRgb {
    let bytes = src.as_bytes();
    if bytes.len() != 6 {
        return PackedRgb {
            r: 0.0,
            g: 0.0,
            b: 0.0,
        };
    }

    match (
        rgb_channel(bytes[0], bytes[1]),
        rgb_channel(bytes[2], bytes[3]),
        rgb_channel(bytes[4], bytes[5]),
    ) {
        (Some(r), Some(g), Some(b)) => PackedRgb { r, g, b },
        _ => PackedRgb {
            r: 0.0,
            g: 0.0,
            b: 0.0,
        },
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
    if blueprint.text.is_empty() {
        return;
    }

    let (x, y, width, height) = projected;
    let size = text_size(blueprint);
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
            custom_size: Some(size),
            rect: None,
            image_mode: SpriteImageMode::Auto,
            alpha_mode: bevy::sprite::SpriteAlphaMode::Blend,
        },
        Transform::from_xyz(
            x + width * 0.5 - window_width * 0.5,
            window_height * 0.5 - (y + height * 0.5),
            idx as f32 + 0.5,
        ),
        Rect(blueprint.rect),
        TextSprite { size },
    ));
}

#[inline(always)]
fn spawn_all(
    mut commands: Commands,
    scene: Res<Scene>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<bevy::asset::Assets<Image>>,
) {
    commands.spawn((
        Camera2d,
        bevy::core_pipeline::tonemapping::Tonemapping::None,
    ));

    for window in &windows {
        for world in scene.0 {
            for (idx, &sprite_index) in world.spawns.iter().enumerate() {
                let blueprint = &world.sprites[sprite_index];
                let (x, y, width, height) =
                    project(blueprint.rect, window.width(), window.height());
                let image = if blueprint.icon.is_empty() {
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
                };
                let transform = Transform::from_xyz(
                    x + width * 0.5 - window.width() * 0.5,
                    window.height() * 0.5 - (y + height * 0.5),
                    idx as f32,
                );

                finish_spawn(
                    commands.spawn((
                        Sprite {
                            image,
                            texture_atlas: None,
                            color: Color::srgb(
                                blueprint.color.r,
                                blueprint.color.g,
                                blueprint.color.b,
                            ),
                            flip_x: false,
                            flip_y: false,
                            custom_size: Some(Vec2::new(width, height)),
                            rect: None,
                            image_mode: SpriteImageMode::Auto,
                            alpha_mode: bevy::sprite::SpriteAlphaMode::Blend,
                        },
                        transform,
                        Rect(blueprint.rect),
                    )),
                    &mut images,
                    blueprint,
                    idx,
                    window.width(),
                    window.height(),
                    (x, y, width, height),
                );
            }
        }
    }
}

#[inline(always)]
fn resize(
    mut events: MessageReader<WindowResized>,
    mut sprites: Query<(&Rect, &mut Sprite, &mut Transform, Option<&TextSprite>)>,
) {
    let Some(event) = events.read().last() else {
        return;
    };

    for (rect, mut sprite, mut transform, text) in &mut sprites {
        let (x, y, width, height) = project(rect.0, event.width, event.height);
        sprite.custom_size = Some(text.map_or(Vec2::new(width, height), |text| text.size));
        transform.translation.x = x + width * 0.5 - event.width * 0.5;
        transform.translation.y = event.height * 0.5 - (y + height * 0.5);
    }
}

#[inline(always)]
fn interact_clickable(
    mut cursor: MessageReader<CursorMoved>,
    mut mouse: MessageReader<MouseButtonInput>,
    mut touch: MessageReader<TouchInput>,
    mut resized: MessageReader<WindowResized>,
    mut pointer: ResMut<PointerState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut sprites: Query<(&Rect, &mut Clickable, &mut Sprite)>,
) {
    let mut changed = false;

    for event in cursor.read() {
        pointer.position = event.position;
        changed = true;
    }
    for event in mouse.read() {
        if event.button == MouseButton::Left {
            pointer.pressed = event.state == ButtonState::Pressed;
            changed = true;
        }
    }
    for event in touch.read() {
        pointer.position = event.position;
        pointer.pressed = matches!(event.phase, TouchPhase::Started | TouchPhase::Moved);
        changed = true;
    }
    for _ in resized.read() {
        changed = true;
    }

    if !changed {
        return;
    }

    for window in &windows {
        for (rect, mut clickable, mut sprite) in &mut sprites {
            let (x, y, width, height) = project(rect.0, window.width(), window.height());
            let hovered = pointer.position.x >= x
                && pointer.position.x < x + width
                && pointer.position.y >= y
                && pointer.position.y < y + height;

            clickable.pressed = hovered && pointer.pressed;
            sprite.color = tint(
                clickable.base,
                if !hovered {
                    1.0
                } else if pointer.pressed {
                    0.72
                } else {
                    1.18
                },
            );
        }
    }
}

#[inline(always)]
fn winit_settings() -> bevy::winit::WinitSettings {
    #[cfg(target_os = "android")]
    {
        bevy::winit::WinitSettings::game()
    }
    #[cfg(not(target_os = "android"))]
    {
        bevy::winit::WinitSettings::desktop_app()
    }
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
            (|mut plugin: WindowPlugin| {
                if let Some(window) = plugin.primary_window.as_mut() {
                    window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
                    window.decorations = false;
                }
                plugin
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
            bevy::winit::WinitPlugin {
                run_on_any_thread: false,
            },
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

#[cfg(test)]
mod tests {
    use super::{PackedRgb, PercentageRect, parse_rgb, project};

    #[test]
    fn parses_rgb_hex_case_insensitively() {
        let color = parse_rgb("aBcD09");
        assert!((color.r - 171.0 / 255.0).abs() < f32::EPSILON);
        assert!((color.g - 205.0 / 255.0).abs() < f32::EPSILON);
        assert!((color.b - 9.0 / 255.0).abs() < f32::EPSILON);
    }

    #[test]
    fn invalid_rgb_values_fall_back_to_black() {
        let black = PackedRgb {
            r: 0.0,
            g: 0.0,
            b: 0.0,
        };
        for input in ["", "12345", "1234567", "12x456", "é0000"] {
            let color = parse_rgb(input);
            assert!((color.r - black.r).abs() < f32::EPSILON);
            assert!((color.g - black.g).abs() < f32::EPSILON);
            assert!((color.b - black.b).abs() < f32::EPSILON);
        }
    }

    #[test]
    fn projects_percentage_dimensions_without_scaling_offsets() {
        let rect = PercentageRect {
            x: 24.0,
            y: 116.0,
            w_factor: 0.28,
            h_factor: 0.06,
        };
        let (x, y, width, height) = project(rect, 1920.0, 1080.0);
        assert!((x - 24.0).abs() < f32::EPSILON);
        assert!((y - 116.0).abs() < f32::EPSILON);
        assert!((width - 537.6).abs() < 0.001);
        assert!((height - 64.8).abs() < 0.001);
    }
}

#[macro_export]
macro_rules! bootstrap {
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
        $crate::bootstrap!(@text_image (""))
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
    (@roots ($($worlds:tt)*) subsystem_for_arxumbra::world_initialization($name:literal) { $($body:tt)* } $($rest:tt)*) => {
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
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($init_name:literal) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) (subsystem_for_arxumbra::sprite_initialization($sname:literal) { x: $x:expr, y: $y:expr, w: $w:expr, h: $h:expr, c: $color:tt $(, i: $icon:expr)? $(, click: $click:expr)? $(, t: $text:literal)? $(, tc: $text_color:tt)? $(,)? } $($body:tt)*)) => {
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
                text: $crate::bootstrap!(@text ($($text)?)),
                text_image: $crate::bootstrap!(@text_image ($($text)?)),
                text_color: $crate::bootstrap!(@text_color ($($text_color)?)),
                click: $crate::bootstrap!(@click ($($click)?)),
            },)
            ($($spawns)*)
            ($($body)*) }
    };
    (@world ($($worlds:tt)*) ($($rest:tt)*) ($init_name:literal) ($($checks:tt)*) ($($inits:tt)*) ($($spawns:tt)*) (subsystem_for_arxumbra::world_spawning($wname:literal) { $(subsystem_for_arxumbra::sprite_spawning($pname:literal) {} $(,)?)* } $($body:tt)*)) => {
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
