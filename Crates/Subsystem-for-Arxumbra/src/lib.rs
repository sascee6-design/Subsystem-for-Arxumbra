pub mod api;

pub use api::{Bootstrap, Sprite, Sprite_initialization, Sprite_spawning, World_initialization, World_spawning};

use bevy::prelude::*;

#[cfg(not(any(target_os = "android", target_os = "ios", target_os = "linux", target_os = "macos", target_os = "windows")))]
compile_error!("Unsupported target operating system");

#[bevy_main]
pub fn main() {
    Window_initialization();
}

#[cfg(target_os = "ios")]
#[allow(non_snake_case)]
pub fn Window_initialization() {}

#[cfg(not(target_os = "ios"))]
#[allow(non_snake_case)]
pub fn Window_initialization() {
    #[cfg(target_os = "android")]
    {
        use bevy::android::{android_activity::WindowManagerFlags, ANDROID_APP};
        if let Some(app) = ANDROID_APP.get() {
            app.set_window_flags(WindowManagerFlags::FULLSCREEN, WindowManagerFlags::FORCE_NOT_FULLSCREEN);
        }
    }

    let mut window_plugin = bevy::window::WindowPlugin::default();
    if let Some(window) = &mut window_plugin.primary_window {
        window.mode = bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Current);
        window.decorations = false;
    }

    App::new()
        .add_plugins((
            bevy::app::PanicHandlerPlugin,
            bevy::log::LogPlugin {
                filter: bevy::log::DEFAULT_FILTER.to_string(),
                level: bevy::log::Level::INFO,
                custom_layer: |_| None,
                fmt_layer: |_| None,
            },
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
            bevy::diagnostic::FrameCountPlugin,
            bevy::time::TimePlugin,
            bevy::transform::TransformPlugin,
            bevy::diagnostic::DiagnosticsPlugin,
            bevy::input::InputPlugin,
            bevy::input_focus::InputFocusPlugin,
            bevy::input_focus::InputDispatchPlugin,
            window_plugin,
            bevy::a11y::AccessibilityPlugin,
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
            bevy::text::TextPlugin,
            bevy::ui::UiPlugin,
            bevy::ui_render::UiRenderPlugin,
        ))
        .insert_resource(bevy::winit::WinitSettings::desktop_app())
        .insert_resource(ClearColor(Color::srgb(0.0, 0.0, 0.0)))
        .add_systems(Startup, (setup, api::run).chain())
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}
