use bevy::asset::{AssetId, RenderAssetUsages};
use bevy::image::{Image, TRANSPARENT_IMAGE_HANDLE};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::text::{
    Font, FontFeatures, FontStyle, FontSize, FontSmoothing, FontVariations, FontWeight, FontSource,
    FontWidth, TextFont,
};
use bevy::ui::widget::{ImageNode, NodeImageMode};
use bevy::ui::{
    AlignContent, AlignItems, AlignSelf, BoxSizing, BorderRadius, Display, FlexDirection, FlexWrap,
    GridAutoFlow, GridPlacement, InlineDirection, JustifyContent, JustifyItems, JustifySelf, Node,
    Overflow, OverflowClipMargin, PositionType, UiRect, Val, VisualBox,
};
use std::marker::PhantomData;

pub const PANEL: Color = Color::srgb(0.031, 0.031, 0.031);
pub const LANDING: Color = Color::srgb(0.055, 0.055, 0.055);
pub const TEXT_MAIN: Color = Color::srgb(0.941, 0.941, 0.941);
pub const TEXT_SOFT: Color = Color::srgb(0.784, 0.784, 0.784);
pub const TEXT_DIM: Color = Color::srgb(0.533, 0.533, 0.533);
pub const TEXT_SIZE: Color = Color::srgb(0.604, 0.604, 0.604);
pub const CRUMB_BG: Color = Color::srgb(0.086, 0.086, 0.086);
pub const CRUMB_HOME: Color = Color::srgb(0.878, 0.878, 0.878);
pub const WHITE: Color = Color::srgb(1.0, 1.0, 1.0);
pub const BLACK: Color = Color::srgb(0.0, 0.0, 0.0);
pub const ROW_HOVER: Color = Color::srgb(0.059, 0.059, 0.059);
pub const ROW_HOVER_H: Color = Color::srgb(0.071, 0.071, 0.071);
pub const ROW_SELECTED: Color = Color::srgb(0.102, 0.102, 0.102);
pub const ICON_COLOR: Color = Color::srgb(0.941, 0.941, 0.941);
pub const BTN_BORDER: Color = Color::srgb(0.267, 0.267, 0.267);
pub const BORDER: Color = Color::srgb(0.102, 0.102, 0.102);
pub const DIVIDER: Color = Color::srgb(0.09, 0.09, 0.09);
pub const DROP_BG: Color = Color::srgb(0.055, 0.055, 0.055);
pub const DROP_BORDER: Color = Color::srgb(0.149, 0.149, 0.149);

pub fn node_base() -> Node {
    Node {
        display: Display::DEFAULT,
        box_sizing: BoxSizing::DEFAULT,
        position_type: PositionType::DEFAULT,
        overflow: Overflow::DEFAULT,
        scrollbar_width: 0.0,
        overflow_clip_margin: OverflowClipMargin::DEFAULT,
        left: Val::Auto,
        right: Val::Auto,
        top: Val::Auto,
        bottom: Val::Auto,
        width: Val::Auto,
        height: Val::Auto,
        min_width: Val::Auto,
        min_height: Val::Auto,
        max_width: Val::Auto,
        max_height: Val::Auto,
        aspect_ratio: None,
        align_items: AlignItems::DEFAULT,
        justify_items: JustifyItems::DEFAULT,
        align_self: AlignSelf::DEFAULT,
        justify_self: JustifySelf::DEFAULT,
        align_content: AlignContent::DEFAULT,
        justify_content: JustifyContent::DEFAULT,
        direction: InlineDirection::Ltr,
        margin: UiRect::DEFAULT,
        padding: UiRect::DEFAULT,
        border: UiRect::DEFAULT,
        border_radius: BorderRadius::DEFAULT,
        flex_direction: FlexDirection::DEFAULT,
        flex_wrap: FlexWrap::DEFAULT,
        flex_grow: 0.0,
        flex_shrink: 1.0,
        flex_basis: Val::Auto,
        row_gap: Val::ZERO,
        column_gap: Val::ZERO,
        grid_auto_flow: GridAutoFlow::DEFAULT,
        grid_template_rows: Vec::new(),
        grid_template_columns: Vec::new(),
        grid_auto_rows: Vec::new(),
        grid_auto_columns: Vec::new(),
        grid_column: GridPlacement::DEFAULT,
        grid_row: GridPlacement::DEFAULT,
    }
}

pub fn text_font_base() -> TextFont {
    TextFont {
        font: FontSource::Handle(Handle::Uuid(
            AssetId::<Font>::DEFAULT_UUID,
            PhantomData,
        )),
        font_size: FontSize::Rem(1.0),
        weight: FontWeight::NORMAL,
        width: FontWidth::NORMAL,
        style: FontStyle::Normal,
        font_smoothing: FontSmoothing::AntiAliased,
        font_features: FontFeatures::builder().build(),
        font_variations: FontVariations::builder().build(),
    }
}

pub fn image_node_base() -> ImageNode {
    ImageNode {
        color: Color::WHITE,
        image: TRANSPARENT_IMAGE_HANDLE,
        texture_atlas: None,
        flip_x: false,
        flip_y: false,
        rect: None,
        image_mode: NodeImageMode::Auto,
        visual_box: VisualBox::ContentBox,
    }
}

const ICON_SIZE: u32 = 256;
const STROKE: f32 = 7.0;
const SUB: f32 = 0.25;

fn sd_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay)).clamp(0.0, 1.0);
    let dx = pax - bax * h;
    let dy = pay - bay * h;
    (dx * dx + dy * dy).sqrt()
}

fn sd_round_box(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - (hx - r);
    let qy = (py - cy).abs() - (hy - r);
    let ax = qx.max(0.0);
    let ay = qy.max(0.0);
    (ax * ax + ay * ay).sqrt() + qx.max(qy).min(0.0) - r
}

fn sd_circle(px: f32, py: f32, cx: f32, cy: f32, r: f32) -> f32 {
    let dx = px - cx;
    let dy = py - cy;
    (dx * dx + dy * dy).sqrt() - r
}

fn stroke(sd: f32) -> bool {
    sd.abs() <= STROKE
}

fn in_triangle(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32) -> bool {
    let d1 = (px - bx) * (ay - by) - (ax - bx) * (py - by);
    let d2 = (px - cx) * (by - cy) - (bx - cx) * (py - cy);
    let d3 = (px - ax) * (cy - ay) - (cx - ax) * (py - ay);
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

fn in_oval(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32, angle: f32) -> bool {
    let ca = angle.cos();
    let sa = angle.sin();
    let dx = px - cx;
    let dy = py - cy;
    let u = dx * ca + dy * sa;
    let v = -dx * sa + dy * ca;
    (u / hx) * (u / hx) + (v / hy) * (v / hy) <= 1.0
}

fn icon_inside(kind: u8, px: f32, py: f32) -> bool {
    match kind {
        0 => stroke(sd_round_box(
            px, py, 128.0, 140.0, 100.0, 72.0, 22.0,
        )) || stroke(sd_round_box(px, py, 70.0, 64.0, 42.0, 20.0, 14.0)),
        1 => stroke(sd_round_box(
            px, py, 128.0, 150.0, 92.0, 66.0, 18.0,
        )) || stroke(sd_round_box(
            px, py, 128.0, 64.0, 102.0, 20.0, 12.0,
        )) || sd_round_box(px, py, 128.0, 127.0, 32.0, 7.0, 4.0) <= 0.0,
        2 => stroke(sd_segment(px, py, 32.0, 124.0, 128.0, 42.0))
            || stroke(sd_segment(px, py, 128.0, 42.0, 224.0, 124.0))
            || stroke(sd_segment(px, py, 54.0, 108.0, 54.0, 214.0))
            || stroke(sd_segment(px, py, 202.0, 108.0, 202.0, 214.0))
            || stroke(sd_segment(px, py, 54.0, 214.0, 202.0, 214.0))
            || stroke(sd_round_box(px, py, 128.0, 180.0, 24.0, 34.0, 8.0)),
        3 => stroke(sd_round_box(
            px, py, 128.0, 128.0, 80.0, 96.0, 16.0,
        )) || stroke(sd_segment(px, py, 156.0, 32.0, 208.0, 84.0))
            || stroke(sd_segment(px, py, 156.0, 32.0, 156.0, 84.0))
            || stroke(sd_segment(px, py, 156.0, 84.0, 208.0, 84.0))
            || stroke(sd_segment(px, py, 80.0, 118.0, 176.0, 118.0))
            || stroke(sd_segment(px, py, 80.0, 150.0, 176.0, 150.0))
            || stroke(sd_segment(px, py, 80.0, 182.0, 144.0, 182.0)),
        4 => stroke(sd_round_box(
            px, py, 128.0, 128.0, 100.0, 80.0, 22.0,
        )) || in_triangle(px, py, 104.0, 92.0, 104.0, 164.0, 168.0, 128.0),
        5 => stroke(sd_round_box(
            px, py, 128.0, 128.0, 96.0, 88.0, 22.0,
        )) || stroke(sd_circle(px, py, 86.0, 92.0, 16.0))
            || stroke(sd_segment(px, py, 48.0, 186.0, 104.0, 132.0))
            || stroke(sd_segment(px, py, 104.0, 132.0, 148.0, 174.0))
            || stroke(sd_segment(px, py, 148.0, 174.0, 176.0, 146.0))
            || stroke(sd_segment(px, py, 176.0, 146.0, 208.0, 186.0)),
        6 => stroke(sd_segment(px, py, 96.0, 52.0, 200.0, 38.0))
            || stroke(sd_segment(px, py, 96.0, 80.0, 200.0, 66.0))
            || stroke(sd_segment(px, py, 96.0, 52.0, 96.0, 184.0))
            || stroke(sd_segment(px, py, 200.0, 38.0, 200.0, 170.0))
            || in_oval(px, py, 76.0, 188.0, 20.0, 14.0, -0.35)
            || in_oval(px, py, 180.0, 174.0, 20.0, 14.0, -0.35),
        7 => sd_segment(px, py, 128.0, 52.0, 128.0, 204.0) <= 11.0
            || sd_segment(px, py, 52.0, 128.0, 204.0, 128.0) <= 11.0,
        8 => stroke(sd_segment(px, py, 36.0, 68.0, 220.0, 68.0))
            || stroke(sd_segment(px, py, 36.0, 128.0, 168.0, 128.0))
            || stroke(sd_segment(px, py, 36.0, 188.0, 116.0, 188.0)),
        9 => stroke(sd_segment(px, py, 128.0, 32.0, 212.0, 80.0))
            || stroke(sd_segment(px, py, 212.0, 80.0, 212.0, 176.0))
            || stroke(sd_segment(px, py, 212.0, 176.0, 128.0, 224.0))
            || stroke(sd_segment(px, py, 128.0, 224.0, 44.0, 176.0))
            || stroke(sd_segment(px, py, 44.0, 176.0, 44.0, 80.0))
            || stroke(sd_segment(px, py, 44.0, 80.0, 128.0, 32.0))
            || stroke(sd_segment(px, py, 44.0, 80.0, 128.0, 128.0))
            || stroke(sd_segment(px, py, 212.0, 80.0, 128.0, 128.0))
            || stroke(sd_segment(px, py, 128.0, 128.0, 128.0, 224.0)),
        _ => false,
    }
}

fn raster_icon(kind: u8) -> Vec<u8> {
    let mut data = Vec::with_capacity((ICON_SIZE * ICON_SIZE * 4) as usize);
    for y in 0..ICON_SIZE {
        for x in 0..ICON_SIZE {
            let mut hits = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let px = x as f32 + (sx as f32 + 0.5) * SUB;
                    let py = y as f32 + (sy as f32 + 0.5) * SUB;
                    if icon_inside(kind, px, py) {
                        hits += 1;
                    }
                }
            }
            let alpha = hits * 255 / 16;
            data.extend_from_slice(&[255, 255, 255, alpha as u8]);
        }
    }
    data
}

fn raster_point() -> Vec<u8> {
    let mut data = Vec::with_capacity((48 * 72 * 4) as usize);
    for y in 0..72 {
        for x in 0..48 {
            let mut hits = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let px = x as f32 + (sx as f32 + 0.5) * SUB;
                    let py = y as f32 + (sy as f32 + 0.5) * SUB;
                    let limit = 48.0 * (1.0 - (2.0 * py - 72.0).abs() / 72.0);
                    if py >= 0.0 && py <= 72.0 && px >= 0.0 && px <= limit {
                        hits += 1;
                    }
                }
            }
            let alpha = hits * 255 / 16;
            data.extend_from_slice(&[255, 255, 255, alpha as u8]);
        }
    }
    data
}

fn image_from(data: Vec<u8>, width: u32, height: u32) -> Image {
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
}

#[derive(Resource)]
pub struct Icons {
    pub brand: Handle<Image>,
    pub folder: Handle<Image>,
    pub archive: Handle<Image>,
    pub home: Handle<Image>,
    pub text: Handle<Image>,
    pub video: Handle<Image>,
    pub image: Handle<Image>,
    pub music: Handle<Image>,
    pub plus: Handle<Image>,
    pub sort: Handle<Image>,
    pub cube: Handle<Image>,
    pub point: Handle<Image>,
    pub laboratory: Handle<Image>,
}

fn art_image(data: &[u8]) -> Image {
    Image::new(
        Extent3d {
            width: 128,
            height: 128,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data.to_vec(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
}

pub fn bake_icons(mut images: ResMut<Assets<Image>>, mut commands: Commands) {
    commands.insert_resource(Icons {
        brand: images.add(art_image(include_bytes!("explorer_icon.rgba"))),
        folder: images.add(art_image(include_bytes!("icon_folder.rgba"))),
        archive: images.add(art_image(include_bytes!("icon_archive.rgba"))),
        home: images.add(image_from(raster_icon(2), ICON_SIZE, ICON_SIZE)),
        text: images.add(art_image(include_bytes!("icon_file.rgba"))),
        video: images.add(art_image(include_bytes!("icon_video.rgba"))),
        image: images.add(art_image(include_bytes!("icon_image.rgba"))),
        music: images.add(art_image(include_bytes!("icon_music.rgba"))),
        plus: images.add(image_from(raster_icon(7), ICON_SIZE, ICON_SIZE)),
        sort: images.add(image_from(raster_icon(8), ICON_SIZE, ICON_SIZE)),
        cube: images.add(image_from(raster_icon(9), ICON_SIZE, ICON_SIZE)),
        point: images.add(image_from(raster_point(), 48, 72)),
        laboratory: images.add(art_image(include_bytes!("icon_laboratory.rgba"))),
    });
}
