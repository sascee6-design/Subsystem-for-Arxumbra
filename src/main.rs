const RRGGBB: u32 = 0;

fn main() {
    Subsystem_for_Arxumbra::Bootstrap(|| {
        Subsystem_for_Arxumbra::World_initialization( "Home" );
        Subsystem_for_Arxumbra::Sprite_initialization( "Background", Subsystem_for_Arxumbra::Sprite {
            X: 0,
            Y: 0,
           W: 0,
            H: 0,
           C: RRGGBB,
        });
        Subsystem_for_Arxumbra::World_spawning( "Home" );
        Subsystem_for_Arxumbra::Sprite_spawning( "Background" );
    });
}
