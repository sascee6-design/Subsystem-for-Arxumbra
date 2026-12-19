mod icons;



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

        Subsystem_for_Arxumbra::Sprite_initialization( "FlaskIcon" ) {

            X: 24,

            Y: 24,

            W: 4,

            H: 7,

            C: E2E8F0,

            I: icons::FLASK

        },

        Subsystem_for_Arxumbra::Sprite_initialization( "TestButton" ) {

            X: 24,

            Y: 116,

            W: 28,

            H: 6,

            C: 262632,

            Click: true,

            T: "тест",

            TC: F8FAFC

        },



        Subsystem_for_Arxumbra::World_spawning( "Home" ) {

            Subsystem_for_Arxumbra::Sprite_spawning( "Background" ) {},

            Subsystem_for_Arxumbra::Sprite_spawning( "Panel" ) {},

            Subsystem_for_Arxumbra::Sprite_spawning( "FlaskIcon" ) {},

            Subsystem_for_Arxumbra::Sprite_spawning( "TestButton" ) {}

        }

    }

}
