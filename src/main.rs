fn main() {
    Subsystem_for_Arxumbra::Bootstrap! {
        Subsystem_for_Arxumbra::World_initialization( "Home" ) {
            Subsystem_for_Arxumbra::Sprite_initialization( "Background" ) {
                X: 0,
                Y: 0,
                W: 100,
                H: 100,
                C: 0A0A0D
            },
            Subsystem_for_Arxumbra::Sprite_initialization( "Panel" ) {
                X: 0,
                Y: 0,
                W: 33.3,
                H: 100,
                C: 18181F
            },

            Subsystem_for_Arxumbra::World_spawning( "Home" ) {
                Subsystem_for_Arxumbra::Sprite_spawning( "Background" ) {},
                Subsystem_for_Arxumbra::Sprite_spawning( "Panel" ) {}
            }
        }
    };
}
