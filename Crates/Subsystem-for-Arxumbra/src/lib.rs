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
pub struct Icon {
    pub side: u32,
    pub rgba: &'static [u8],
}

#[derive(Clone, Copy)]
pub struct SpriteBlueprint {
    pub rect: PercentageRect,
    pub color: PackedRgb,
    pub name: &'static str,
    pub icon: Option<Icon>,
}

#[derive(Clone, Copy)]
pub struct WorldDesc {
    pub sprites: &'static [SpriteBlueprint],
    pub spawns: &'static [usize],
}

#[derive(Resource)]
struct Worlds(&'static [WorldDesc]);

#[derive(Component, Clone, Copy)]
struct Place {
    rect: PercentageRect,
    square: bool,
}

#[inline(always)]
fn project(rect: PercentageRect, width: f32, height: f32) -> (f32, f32, f32, f32) {
    (rect.x, rect.y, width * rect.w_factor, height * rect.h_factor)
}

#[inline(always)]
fn layout(place: Place, width: f32, height: f32) -> (Vec2, f32, f32) {
    let (x, y, projected_w, projected_h) = project(place.rect, width, height);
    let size = if place.square {
        Vec2::splat(projected_w.min(projected_h))
    } else {
        Vec2::new(projected_w, projected_h)
    };
    (size, x + (projected_w - width) * 0.5, (height - projected_h) * 0.5 - y)
}

fn spawn_all(
    mut commands: Commands,
    worlds: Res<Worlds>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
) {
    commands.spawn((Camera2d, bevy::core_pipeline::tonemapping::Tonemapping::None));
    let Some(window) = windows.iter().next() else { return; };
    let (width, height) = (window.width(), window.height());

    for world in worlds.0 {
        for (z, &index) in world.spawns.iter().enumerate() {
            let blueprint = &world.sprites[index];
            let place = Place { rect: blueprint.rect, square: blueprint.icon.is_some() };
            let (size, x, y) = layout(place, width, height);
            let mut sprite = Sprite {
                color: Color::srgb(blueprint.color.r, blueprint.color.g, blueprint.color.b),
                custom_size: Some(size),
                alpha_mode: bevy::sprite::SpriteAlphaMode::Blend,
                ..default()
            };
            if let Some(icon) = blueprint.icon {
                debug_assert_eq!(icon.rgba.len(), (icon.side * icon.side * 4) as usize);
                sprite.image = images.add(Image::new(
                    Extent3d { width: icon.side, height: icon.side, depth_or_array_layers: 1 },
                    TextureDimension::D2,
                    icon.rgba.to_vec(),
                    TextureFormat::Rgba8UnormSrgb,
                    RenderAssetUsages::RENDER_WORLD,
                ));
            }
            commands.spawn((sprite, Transform::from_xyz(x, y, z as f32), place));
        }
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

pub fn run(worlds: &'static [WorldDesc]) {
    let mut window_plugin = WindowPlugin::default();
    if let Some(window) = window_plugin.primary_window.as_mut() {
        #[cfg(not(target_os = "android"))]
        {
            window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
        }
        window.decorations = false;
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
macro_rules! entry {
    ($worlds:expr) => {
        #[global_allocator]
        static ALLOCATOR: $crate::MiMalloc = $crate::MiMalloc;
        #[cfg(target_os = "android")]
        use $crate::bevy;
        #[cfg(not(target_os = "android"))]
        fn main() { $crate::run($worlds); }
        #[cfg(target_os = "android")]
        #[$crate::bevy::prelude::bevy_main]
        fn main() { $crate::run($worlds); }
    };
}
