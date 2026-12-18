use Subsystem_for_Arxumbra;

fn main() {
    Subsystem_for_Arxumbra::Bootstrap! {
        Subsystem_for_Arxumbra::World_initialization( "Home" ) {
            Subsystem_for_Arxumbra::Sprite_initialization( "Background" ) {
                X: 0,
                Y: 0,
                W: 0,
                H: 0,
                C: RRGGBB
            },

            Subsystem_for_Arxumbra::World_spawning( "Home" ) {
                Subsystem_for_Arxumbra::Sprite_spawning( "Background" ) {}
            }
        }
    };
}
