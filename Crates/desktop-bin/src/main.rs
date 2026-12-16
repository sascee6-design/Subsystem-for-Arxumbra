const PROGRAM: &str = r#"Subsystem-for-Arxumbra::Bootstrap() {
    Subsystem-for-Arxumbra::World-initialization( 'Home' ) {
        Subsystem-for-Arxumbra::Sprite-initialization( 'Background' ) {
            X: 0,
            Y: 0,
           W: 0,
            Y: 0,
           C: RRGGBB
        },
    Subsystem-for-Arxumbra::World-spawning( 'Home') {
    Subsystem-for-Arxumbra::Sprite-spawning( 'Background' ) {
}}
    }
},
};"#;

fn main() {
    Subsystem_for_Arxumbra::api::bootstrap(PROGRAM);
}
