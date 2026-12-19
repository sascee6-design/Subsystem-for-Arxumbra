pub mod icons;

Subsystem_for_Arxumbra::bootstrap! {
    Subsystem_for_Arxumbra::world_initialization("home") {
        Subsystem_for_Arxumbra::sprite_initialization("background") {
            x: 0,
            y: 0,
            w: 100,
            h: 100,
            c: 0a0a0d,
        },
        Subsystem_for_Arxumbra::sprite_initialization("panel") {
            x: 0,
            y: 0,
            w: 33.3,
            h: 100,
            c: 18181f,
        },
        Subsystem_for_Arxumbra::sprite_initialization("flask_icon") {
            x: 24,
            y: 24,
            w: 4,
            h: 7,
            c: e2e8f0,
            i: icons::flask,
        },
        Subsystem_for_Arxumbra::world_spawning("home") {
            Subsystem_for_Arxumbra::sprite_spawning("background") {},
            Subsystem_for_Arxumbra::sprite_spawning("panel") {},
            Subsystem_for_Arxumbra::sprite_spawning("flask_icon") {},
        },
    }
}
