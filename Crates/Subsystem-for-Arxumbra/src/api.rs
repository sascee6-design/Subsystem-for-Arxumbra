#![allow(non_snake_case)]

use bevy::prelude::*;
use bevy::ui::{
    AlignContent, AlignItems, AlignSelf, BoxSizing, BorderRadius, Display, FlexDirection, FlexWrap,
    GridAutoFlow, GridPlacement, InlineDirection, JustifyContent, JustifyItems, JustifySelf, Node,
    Overflow, OverflowClipMargin, PositionType, UiRect, Val,
};
use std::sync::{Mutex, OnceLock};

#[derive(Component)]
struct Root;

pub struct Sprite {
    pub X: i32,
    pub Y: i32,
    pub W: i32,
    pub H: i32,
    pub C: u32,
}

pub struct World {
    pub name: String,
    pub sprites: Vec<(String, Sprite)>,
    pub spawned: bool,
}

#[derive(Default)]
pub struct Application {
    pub worlds: Vec<World>,
    pub spawns: Vec<(String, String)>,
    pub clear: Option<u32>,
}

impl Application {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn world_initialization(&mut self, name: impl Into<String>) -> &mut Self {
        let name = name.into();
        if !self.worlds.iter().any(|w| w.name == name) {
            self.worlds.push(World { name, sprites: Vec::new(), spawned: false });
        }
        self
    }

    pub fn sprite_initialization(&mut self, world: &str, name: &str, sprite: Sprite) -> &mut Self {
        if let Some(w) = self.worlds.iter_mut().find(|w| w.name == world) {
            w.sprites.push((name.to_string(), sprite));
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
        if !self.spawns.iter().any(|(w, s)| w == world && s == sprite) {
            self.spawns.push((world.to_string(), sprite.to_string()));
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

struct Stage {
    app: Application,
    current: String,
}

static STAGE: Mutex<Option<Stage>> = Mutex::new(None);

pub fn Bootstrap(f: impl FnOnce()) {
    f();
    let app = STAGE.lock().unwrap().take().map(|s| s.app).unwrap_or_default();
    register(app);
    crate::main();
}

pub fn World_initialization(name: &str) {
    let mut guard = STAGE.lock().unwrap();
    let stage = guard.get_or_insert_with(|| Stage { app: Application::new(), current: String::new() });
    stage.app.world_initialization(name);
    stage.current = name.to_string();
}

pub fn Sprite_initialization(name: &str, sprite: Sprite) {
    let mut guard = STAGE.lock().unwrap();
    let stage = guard.get_or_insert_with(|| Stage { app: Application::new(), current: String::new() });
    stage.app.sprite_initialization(&stage.current, name, sprite);
}

pub fn World_spawning(name: &str) {
    let mut guard = STAGE.lock().unwrap();
    let stage = guard.get_or_insert_with(|| Stage { app: Application::new(), current: String::new() });
    stage.app.world_spawning(name);
    stage.current = name.to_string();
}

pub fn Sprite_spawning(name: &str) {
    let mut guard = STAGE.lock().unwrap();
    let stage = guard.get_or_insert_with(|| Stage { app: Application::new(), current: String::new() });
    stage.app.sprite_spawning(&stage.current, name);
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
                for (name, sprite) in &world.sprites {
                    if !(world.spawned || application.spawns.iter().any(|(w, s)| w == &world.name && s == name)) {
                        continue;
                    }
                    screen.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(sprite.X as f32), top: px(sprite.Y as f32),
                            width: px(sprite.W as f32), height: px(sprite.H as f32),
                            ..base()
                        },
                        BackgroundColor(rgb(sprite.C)),
                    ));
                }
            }
        });
}
