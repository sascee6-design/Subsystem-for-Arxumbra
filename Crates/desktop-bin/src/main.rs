use Subsystem_for_Arxumbra::api::{Application, Sprite};

#[cfg(not(target_os = "android"))]
fn main() {
    let mut app = Application::new();
    app.world_initialization("Home")
        .sprite_initialization("Home", Sprite::new("Background").x(0.0).y(0.0).w(0.0).h(0.0).color(0x000000))
        .world_spawning("Home")
        .sprite_spawning("Home", "Background");
    Subsystem_for_Arxumbra::api::register(app);
    Subsystem_for_Arxumbra::main();
}

#[cfg(target_os = "android")]
fn main() {}
