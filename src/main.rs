mod icons;
pub use icons::flask;
subsystem_for_arxumbra::bootstrap! {
    subsystem_for_arxumbra::world_initialization( "home" ) {
        subsystem_for_arxumbra::sprite_initialization( "background" ) {
            x: 0,
            y: 0,
            w: 100,
            h: 100,
            c: 0a0a0d
        },
        subsystem_for_arxumbra::sprite_initialization( "panel" ) {
            x: 0,
            y: 0,
            w: 33.3,
            h: 100,
            c: 18181f
        },
        subsystem_for_arxumbra::sprite_initialization( "flask_icon" ) {
            x: 24,
            y: 24,
            w: 4,
            h: 7,
            c: e2e8f0,
            i: icons::flask
        },
        subsystem_for_arxumbra::sprite_initialization( "test_button" ) {
            x: 24,
            y: 116,
            w: 28,
            h: 6,
            c: 262632,
            click: true,
            t: "тест",
            tc: f8fafc
        },
        subsystem_for_arxumbra::world_spawning( "home" ) {
            subsystem_for_arxumbra::sprite_spawning( "background" ) {},
            subsystem_for_arxumbra::sprite_spawning( "panel" ) {},
            subsystem_for_arxumbra::sprite_spawning( "flask_icon" ) {},
            subsystem_for_arxumbra::sprite_spawning( "test_button" ) {}
        }
    }
}
