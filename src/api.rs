use bevy::prelude::*;
use bevy::ui::{
    AlignContent, AlignItems, AlignSelf, BoxSizing, BorderRadius, Display, FlexDirection, FlexWrap,
    GridAutoFlow, GridPlacement, InlineDirection, JustifyContent, JustifyItems, JustifySelf, Node,
    Overflow, OverflowClipMargin, PositionType, UiRect, Val,
};
use std::sync::OnceLock;

#[derive(Component)]
struct Root;

pub struct Sprite {
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: u32,
    pub spawned: bool,
}

impl Sprite {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), x: 0.0, y: 0.0, w: 0.0, h: 0.0, color: 0, spawned: false }
    }

    pub fn x(mut self, v: f32) -> Self {
        self.x = v;
        self
    }

    pub fn y(mut self, v: f32) -> Self {
        self.y = v;
        self
    }

    pub fn w(mut self, v: f32) -> Self {
        self.w = v;
        self
    }

    pub fn h(mut self, v: f32) -> Self {
        self.h = v;
        self
    }

    pub fn color(mut self, v: u32) -> Self {
        self.color = v;
        self
    }
}

pub struct World {
    pub name: String,
    pub sprites: Vec<Sprite>,
    pub spawned: bool,
}

#[derive(Default)]
pub struct Application {
    pub worlds: Vec<World>,
    pub clear: Option<u32>,
}

impl Application {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(mut self, v: u32) -> Self {
        self.clear = Some(v);
        self
    }

    pub fn world_initialization(&mut self, name: impl Into<String>) -> &mut Self {
        self.worlds.push(World { name: name.into(), sprites: Vec::new(), spawned: false });
        self
    }

    pub fn sprite_initialization(&mut self, world: &str, sprite: Sprite) -> &mut Self {
        if let Some(w) = self.worlds.iter_mut().find(|w| w.name == world) {
            w.sprites.push(sprite);
        }
        self
    }

    pub fn world_spawning(&mut self, world: &str) -> &mut Self {
        if let Some(w) = self.worlds.iter_mut().find(|w| w.name == world) {
            w.spawned = true;
        }
        self
    }

    pub fn sprite_spawning(&mut self, world: &str, sprite: &str) -> &mut Self {
        if let Some(w) = self.worlds.iter_mut().find(|w| w.name == world) {
            if let Some(s) = w.sprites.iter_mut().find(|s| s.name == sprite) {
                s.spawned = true;
            }
        }
        self
    }
}

static APPLICATION: OnceLock<Application> = OnceLock::new();

pub fn register(app: Application) {
    let _ = APPLICATION.set(app);
}

pub fn application() -> &'static Application {
    APPLICATION.get_or_init(Application::default)
}

fn rgb(v: u32) -> Color {
    Color::srgb(((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0)
}

fn base() -> Node {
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

pub(crate) fn run(mut commands: Commands) {
    let application = application();
    if let Some(c) = application.clear {
        commands.insert_resource(ClearColor(rgb(c)));
    }
    commands
        .spawn((Root, Node { width: percent(100), height: percent(100), ..base() }))
        .with_children(|screen| {
            for world in &application.worlds {
                for sprite in &world.sprites {
                    if !(world.spawned || sprite.spawned) {
                        continue;
                    }
                    screen.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(sprite.x), top: px(sprite.y),
                            width: px(sprite.w), height: px(sprite.h),
                            ..base()
                        },
                        BackgroundColor(rgb(sprite.color)),
                    ));
                }
            }
        });
}
