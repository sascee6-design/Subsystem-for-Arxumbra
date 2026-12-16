use bevy::prelude::*;
use bevy::ui::{
    AlignContent, AlignItems, AlignSelf, BoxSizing, BorderRadius, Display, FlexDirection, FlexWrap,
    GridAutoFlow, GridPlacement, InlineDirection, JustifyContent, JustifyItems, JustifySelf, Node,
    Overflow, OverflowClipMargin, PositionType, UiRect, Val,
};

pub type Props = Vec<(String, String)>;

#[derive(Component)]
pub struct Root;

#[derive(Default)]
pub struct Scene {
    pub protos: Vec<(String, String, Props)>,
    pub spawns: Vec<(String, String)>,
}

pub const PROGRAM: &str = r#"Subsystem-for-Arxumbra::Bootstrap() {
    Subsystem-for-Arxumbra::World-initialization( 'Home' ) {
        Subsystem-for-Arxumbra::Sprite-initialization( 'Background' ) {
            X: 0,
            Y: 0,
            W: 0,
            Y: 0,
            C: RRGGBB
        },
    },
    Subsystem-for-Arxumbra::World-spawning( 'Home' ) {
        Subsystem-for-Arxumbra::Sprite-spawning( 'Background' ) {
        }}
};"#;

fn lex(src: &str) -> Vec<String> {
    let mut out = Vec::with_capacity(src.len() / 4 + 8);
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c.is_ascii_whitespace() {
            i += 1;
        } else if c == b'\'' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] != b'\'' {
                j += 1;
            }
            out.push(src[i + 1..j].to_string());
            i = (j + 1).min(bytes.len());
        } else if b"(){},;".contains(&c) {
            out.push((c as char).to_string());
            i += 1;
        } else if c == b':' && bytes.get(i + 1) == Some(&b':') {
            out.push("::".to_string());
            i += 2;
        } else if c == b':' {
            out.push(":".to_string());
            i += 1;
        } else {
            let j = (i..bytes.len())
                .find(|&k| bytes[k].is_ascii_whitespace() || b"(){}:,;'".contains(&bytes[k]))
                .unwrap_or(bytes.len());
            out.push(src[i..j].to_string());
            i = j;
        }
    }
    out
}

struct Parser {
    t: Vec<String>,
    i: usize,
}

impl Parser {
    fn peek(&self) -> &str {
        self.t.get(self.i).map_or("", String::as_str)
    }

    fn bump(&mut self) -> String {
        let s = self.t.get(self.i).cloned().unwrap_or_default();
        self.i += 1;
        s
    }

    fn eat(&mut self, tok: &str) -> bool {
        if self.peek() == tok {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn props(&mut self) -> Props {
        let mut props = Props::new();
        while self.i < self.t.len() && self.peek() != "}" {
            let key = self.bump();
            if key == "," {
                continue;
            }
            self.eat(":");
            if self.peek() == "}" || self.peek() == "," {
                continue;
            }
            let val = self.bump();
            if val != "," && val != "}" {
                props.push((key, val));
            }
        }
        self.eat("}");
        props
    }

    fn stmts(&mut self, scene: &mut Scene, world: &str) {
        while self.i < self.t.len() && self.peek() != "}" {
            match self.peek() {
                "World-initialization" | "World-spawning" => {
                    self.bump();
                    self.eat("(");
                    let name = self.bump();
                    self.eat(")");
                    if self.eat("{") {
                        self.stmts(scene, &name);
                    }
                    self.eat(",");
                }
                "Sprite-initialization" => {
                    self.bump();
                    self.eat("(");
                    let sprite = self.bump();
                    self.eat(")");
                    let props = if self.eat("{") { self.props() } else { Props::new() };
                    self.eat(",");
                    if !world.is_empty() {
                        scene.protos.push((world.to_string(), sprite, props));
                    }
                }
                "Sprite-spawning" => {
                    self.bump();
                    self.eat("(");
                    let sprite = self.bump();
                    self.eat(")");
                    if self.eat("{") {
                        while self.i < self.t.len() && self.peek() != "}" {
                            self.bump();
                        }
                        self.eat("}");
                    }
                    self.eat(",");
                    if !world.is_empty() {
                        scene.spawns.push((world.to_string(), sprite));
                    }
                }
                _ => {
                    self.bump();
                }
            }
        }
        self.eat("}");
    }
}

pub fn parse(src: &str) -> Scene {
    let mut parser = Parser { t: lex(src), i: 0 };
    let mut scene = Scene::default();
    while parser.i < parser.t.len() {
        if parser.peek() == "Bootstrap" {
            parser.bump();
            parser.eat("(");
            parser.eat(")");
            if parser.eat("{") {
                parser.stmts(&mut scene, "");
            }
            parser.eat(";");
        } else {
            parser.bump();
        }
    }
    scene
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

pub fn run(mut commands: Commands) {
    let scene = parse(PROGRAM);
    commands
        .spawn((Root, Node { width: percent(100), height: percent(100), ..base() }))
        .with_children(|screen| {
            for (world, sprite, props) in &scene.protos {
                if !scene.spawns.iter().any(|(w, s)| w == world && s == sprite) {
                    continue;
                }
                let axis = |key: &str| {
                    props
                        .iter()
                        .rev()
                        .find(|(k, _)| k == key)
                        .and_then(|(_, v)| v.parse::<f32>().ok())
                        .unwrap_or(0.0)
                };
                let hex = props
                    .iter()
                    .rev()
                    .find(|(k, _)| k == "C")
                    .map(|(_, v)| v.as_str())
                    .and_then(|v| u32::from_str_radix(v, 16).ok())
                    .unwrap_or(0);
                screen.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(axis("X")), top: px(axis("Y")),
                        width: px(axis("W")), height: px(axis("H")),
                        ..base()
                    },
                    BackgroundColor(Color::srgb(
                        ((hex >> 16) & 255) as f32 / 255.0,
                        ((hex >> 8) & 255) as f32 / 255.0,
                        (hex & 255) as f32 / 255.0,
                    )),
                ));
            }
        });
}
