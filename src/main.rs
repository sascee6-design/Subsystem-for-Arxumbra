pub mod icons;

Subsystem_for_Arxumbra::bootstrap! {
    Subsystem_for_Arxumbra::world_initialization("home") {
        Subsystem_for_Arxumbra::sprite_initialization("background") {
            x: 0,
            y: 0,
            w: 100,
            h: 100,
            c: 080808,
        },
        Subsystem_for_Arxumbra::sprite_initialization("panel") {
            x: 0,
            y: 0,
            w: 33.3,
            h: 100,
            c: 121212,
        },
        Subsystem_for_Arxumbra::world_spawning("home") {
            Subsystem_for_Arxumbra::sprite_spawning("background") {},
            Subsystem_for_Arxumbra::sprite_spawning("panel") {},
        },
    }
}
