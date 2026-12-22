#![allow(long_running_const_eval)]

use bevy::app::{TaskPoolOptions, TaskPoolPlugin, TaskPoolThreadAssignmentPolicy};
use bevy::asset::RenderAssetUsages;
use bevy::image::Image;
use bevy::prelude::*;
use bevy::ui::DeprecatedInteraction as NavInteraction;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::{PrimaryWindow, WindowResized};
#[cfg(not(target_os = "android"))]
use bevy::window::{MonitorSelection, WindowMode};
use mimalloc::MiMalloc;

#[global_allocator]
static ALLOCATOR: MiMalloc = MiMalloc;

#[cfg(target_os = "android")]
const APP_TITLE: &str = "Android-Subsystem-for-Arxumbra";
#[cfg(target_os = "linux")]
const APP_TITLE: &str = "Linux-Subsystem-for-Arxumbra";
#[cfg(target_os = "macos")]
const APP_TITLE: &str = "macOS-Subsystem-for-Arxumbra";
#[cfg(target_os = "windows")]
const APP_TITLE: &str = "Windows-Subsystem-for-Arxumbra";
#[cfg(not(any(target_os = "android", target_os = "linux", target_os = "macos", target_os = "windows")))]
const APP_TITLE: &str = "Subsystem-for-Arxumbra";

#[derive(Resource)]
struct Page(u8);

#[derive(Component, Clone, Copy)]
struct Nav(u8);

#[derive(Component, Clone, Copy)]
struct Mark(u8);

#[derive(Component, Clone, Copy)]
struct View(u8);

// Compile-time Yin-Yang. These constants live directly in main.rs.
const SIZE: usize = 128;
const SAMPLES: usize = 2;
const OUT: usize = SIZE * SIZE * 4;
const DARK: [f32; 3] = [16.0, 18.0, 16.0];
const LIGHT: [f32; 3] = [242.0, 244.0, 236.0];
const BACKGROUND: [f32; 3] = [223.0, 255.0, 87.0];
const STROKE: [f32; 3] = [16.0, 18.0, 16.0];
const COS: f32 = 1.0;
const SIN: f32 = 0.0;
const ROTATE: bool = false;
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


const NAV_SIDE: usize = 24;
const NAV_OUT: usize = NAV_SIDE * NAV_SIDE * 4;
static HOME_ICON: [u8; NAV_OUT] = rasterize_nav(true);
static GRID_ICON: [u8; NAV_OUT] = rasterize_nav(false);

#[inline(always)]
const fn segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32, width: f32) -> bool {
    let vx = bx - ax;
    let vy = by - ay;
    let raw = ((px - ax) * vx + (py - ay) * vy) / (vx * vx + vy * vy);
    let t = if raw < 0.0 { 0.0 } else if raw > 1.0 { 1.0 } else { raw };
    let dx = px - (ax + vx * t);
    let dy = py - (ay + vy * t);
    dx * dx + dy * dy <= width * width
}

#[inline(always)]
const fn outline(px: f32, py: f32, left: f32, top: f32, right: f32, bottom: f32) -> bool {
    segment(px, py, left, top, right, top, 0.85)
        || segment(px, py, right, top, right, bottom, 0.85)
        || segment(px, py, right, bottom, left, bottom, 0.85)
        || segment(px, py, left, bottom, left, top, 0.85)
}

#[inline(always)]
const fn nav_pixel(x: f32, y: f32, home: bool) -> bool {
    if home {
        segment(x, y, 3.0, 11.0, 12.0, 2.0, 0.9)
            || segment(x, y, 12.0, 2.0, 21.0, 11.0, 0.9)
            || segment(x, y, 5.0, 10.0, 5.0, 21.0, 0.9)
            || segment(x, y, 19.0, 10.0, 19.0, 21.0, 0.9)
            || segment(x, y, 5.0, 21.0, 19.0, 21.0, 0.9)
            || outline(x, y, 10.0, 15.0, 14.0, 21.0)
    } else {
        outline(x, y, 2.0, 2.0, 10.0, 10.0)
            || outline(x, y, 14.0, 2.0, 22.0, 10.0)
            || outline(x, y, 2.0, 14.0, 10.0, 22.0)
            || outline(x, y, 14.0, 14.0, 22.0, 22.0)
    }
}

const fn rasterize_nav(home: bool) -> [u8; NAV_OUT] {
    let mut pixels = [0u8; NAV_OUT];
    let mut y = 0usize;
    while y < NAV_SIDE {
        let mut x = 0usize;
        while x < NAV_SIDE {
            let mut hits = 0u32;
            let mut sy = 0usize;
            while sy < 2 {
                let mut sx = 0usize;
                while sx < 2 {
                    if nav_pixel(x as f32 + (sx as f32 + 0.5) * 0.5, y as f32 + (sy as f32 + 0.5) * 0.5, home) {
                        hits += 1;
                    }
                    sx += 1;
                }
                sy += 1;
            }
            let offset = (y * NAV_SIDE + x) * 4;
            pixels[offset] = 208;
            pixels[offset + 1] = 208;
            pixels[offset + 2] = 200;
            pixels[offset + 3] = (hits * 255 / 4) as u8;
            x += 1;
        }
        y += 1;
    }
    pixels
}

#[inline(always)]
fn color(hex: u32) -> Color {
    Color::srgb(
        ((hex >> 16) & 255) as f32 / 255.0,
        ((hex >> 8) & 255) as f32 / 255.0,
        (hex & 255) as f32 / 255.0,
    )
}

fn rgba_image(side: u32, rgba: &[u8]) -> Image {
    Image::new(
        Extent3d { width: side, height: side, depth_or_array_layers: 1 },
        TextureDimension::D2,
        rgba.to_vec(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let yin_yang = images.add(rgba_image(SIZE as u32, &YIN_YANG));
    let home = images.add(rgba_image(NAV_SIDE as u32, &HOME_ICON));
    let grid = images.add(rgba_image(NAV_SIDE as u32, &GRID_ICON));
    commands.spawn((Camera2d, bevy::core_pipeline::tonemapping::Tonemapping::None, IsDefaultUiCamera));

    commands.spawn(Node {
        width: percent(100),
        height: percent(100),
        ..default()
    }).with_children(|root| {
        root.spawn((
            Node {
                width: percent(33.333),
                height: percent(100),
                padding: UiRect::axes(px(33), px(36)),
                flex_direction: FlexDirection::Column,
                border: UiRect::right(px(1)),
                ..default()
            },
            BackgroundColor(color(0x181818)),
            BorderColor::all(color(0x303030)),
        )).with_children(|panel| {
            panel.spawn(Node {
                height: px(90),
                align_items: AlignItems::Center,
                column_gap: px(16),
                flex_shrink: 0.0,
                ..default()
            }).with_children(|header| {
                header.spawn((
                    Node {
                        width: px(90),
                        height: px(90),
                        padding: UiRect::all(px(14)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(23)),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(color(0x151515)),
                    BorderColor::all(color(0x343434)),
                    children![(Node { width: percent(100), height: percent(100), ..default() }, ImageNode { image: yin_yang, color: Color::WHITE, ..default() })],
                ));
                header.spawn((
                    Text::new(APP_TITLE),
                    TextFont { font_size: FontSize::Px(22.0), ..default() },
                    TextColor(color(0xf0f0ec)),
                    TextLayout::no_wrap(),
                ));
            });
            panel.spawn((
                Node {
                    width: percent(92),
                    height: px(1),
                    margin: UiRect::new(px(0), px(0), px(36), px(34)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(color(0x303030)),
            ));
            panel.spawn(Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(20),
                ..default()
            }).with_children(|nav| {
                for (index, label, icon) in [(0u8, "Home", home), (1u8, "Extension registry", grid)] {
                    nav.spawn((
                        Node {
                            width: percent(100),
                            height: px(108),
                            padding: UiRect::left(px(28)),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(20)),
                            align_items: AlignItems::Center,
                            column_gap: px(20),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        bevy::ui::FocusPolicy::Block,
                        NavInteraction::None,
                        Nav(index),
                        BackgroundColor(color(if index == 0 { 0x303030 } else { 0x181818 })),
                        BorderColor::all(color(if index == 0 { 0x555555 } else { 0x303030 })),
                    )).with_children(|button| {
                        button.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(6),
                                top: px(22),
                                width: px(4),
                                height: px(62),
                                border_radius: BorderRadius::all(px(2)),
                                ..default()
                            },
                            Mark(index),
                            BackgroundColor(color(0xd0d0c8)),
                            if index == 0 { Visibility::Visible } else { Visibility::Hidden },
                        ));
                        button.spawn((
                            Node { width: px(24), height: px(24), flex_shrink: 0.0, ..default() },
                            ImageNode::new(icon),
                        ));
                        button.spawn((
                            Text::new(label),
                            TextFont { font_size: FontSize::Px(26.0), ..default() },
                            TextColor(color(0xf0f0ec)),
                            TextLayout::no_wrap(),
                        ));
                    });
                }
            });
        });

        root.spawn((
            Node { width: percent(66.667), height: percent(100), ..default() },
            BackgroundColor(color(0x0a0a0a)),
        )).with_children(|content| {
            content.spawn((Node { display: Display::None, ..default() }, View(0)));
            content.spawn((
                Node {
                    display: Display::None,
                    width: percent(100),
                    height: percent(100),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(12),
                    ..default()
                },
                View(1),
                children![
                    (Text::new("Extension registry"), TextFont { font_size: FontSize::Px(30.0), ..default() }, TextColor(color(0xd0d0c8))),
                    (Text::new("No extensions installed"), TextFont { font_size: FontSize::Px(16.0), ..default() }, TextColor(color(0x686868))),
                ],
            ));
        });
    });
}

fn scale_ui(
    mut resized: MessageReader<WindowResized>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut ui_scale: ResMut<UiScale>,
) {
    let changed = resized.read().last().is_some();
    if !changed && !ui_scale.is_added() { return; }
    let Some(window) = windows.iter().next() else { return; };
    let scale = (window.width() / 1920.0).min(window.height() / 1080.0).clamp(0.15, 2.0);
    if (ui_scale.0 - scale).abs() > 0.0001 {
        ui_scale.0 = scale;
    }
}

fn navigate(
    mut page: ResMut<Page>,
    input: Query<(&NavInteraction, &Nav), Changed<NavInteraction>>,
) {
    for (interaction, nav) in &input {
        if *interaction == NavInteraction::Pressed && page.0 != nav.0 {
            page.0 = nav.0;
        }
    }
}

fn paint(
    page: Res<Page>,
    mut buttons: Query<(&Nav, Ref<NavInteraction>, &mut BackgroundColor, &mut BorderColor)>,
    mut marks: Query<(&Mark, &mut Visibility)>,
    mut views: Query<(&View, &mut Node), Without<Nav>>,
) {
    let changed = page.is_changed() || buttons.iter().any(|(_, interaction, _, _)| interaction.is_changed());
    if !changed { return; }
    for (nav, interaction, mut background, mut border) in &mut buttons {
        let active = page.0 == nav.0;
        let hover = *interaction != NavInteraction::None;
        background.0 = color(if active { 0x303030 } else if hover { 0x242424 } else { 0x181818 });
        border.set_all(color(if active { 0x555555 } else if hover { 0x444444 } else { 0x303030 }));
    }
    for (mark, mut visibility) in &mut marks {
        *visibility = if page.0 == mark.0 { Visibility::Visible } else { Visibility::Hidden };
    }
    for (view, mut node) in &mut views {
        node.display = if page.0 == view.0 { Display::Flex } else { Display::None };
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
        primary.title = APP_TITLE.into();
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
        bevy::text::TextPlugin,
        bevy::ui::UiPlugin,
        bevy::ui_render::UiRenderPlugin,
    ));

    #[cfg(not(target_os = "android"))]
    app.add_plugins(bevy::render::pipelined_rendering::PipelinedRenderingPlugin);

    app.insert_resource(if cfg!(target_os = "android") {
        bevy::winit::WinitSettings::game()
    } else {
        bevy::winit::WinitSettings::desktop_app()
    })
    .insert_resource(ClearColor(Color::BLACK))
    .insert_resource(Page(0))
    .add_systems(Startup, setup)
    .add_systems(Update, scale_ui)
    .add_systems(Update, (navigate, paint).chain())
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
