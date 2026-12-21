mod icons;

use Subsystem_for_Arxumbra::{PackedRgb, PercentageRect, SpriteBlueprint, WorldDesc};

#[inline(always)]
const fn rgb(hex: u32) -> PackedRgb {
    PackedRgb {
        r: ((hex >> 16) & 255) as f32 / 255.0,
        g: ((hex >> 8) & 255) as f32 / 255.0,
        b: (hex & 255) as f32 / 255.0,
    }
}

static HOME: &[SpriteBlueprint] = &[
    SpriteBlueprint {
        name: "background",
        rect: PercentageRect { x: 0.0, y: 0.0, w_factor: 1.0, h_factor: 1.0 },
        color: rgb(0x0a0a0d),
        icon: None,
    },
    SpriteBlueprint {
        name: "panel",
        rect: PercentageRect { x: 0.0, y: 0.0, w_factor: 0.333, h_factor: 1.0 },
        color: rgb(0x18181f),
        icon: None,
    },
    SpriteBlueprint {
        name: "yin_yang",
        rect: PercentageRect { x: 24.0, y: 24.0, w_factor: 0.16, h_factor: 0.16 },
        color: rgb(0xffffff),
        icon: Some(icons::YIN_YANG),
    },
];

static SPAWNS: &[usize] = &[0, 1, 2];
static WORLDS: &[WorldDesc] = &[WorldDesc { sprites: HOME, spawns: SPAWNS }];

Subsystem_for_Arxumbra::entry!(WORLDS);
