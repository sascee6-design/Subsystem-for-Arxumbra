use bevy::prelude::*;

#[derive(Component)]
struct Spinner;

#[bevy_main]
pub fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(Color::srgb(0.025, 0.04, 0.10)))
        .add_systems(Startup, setup)
        .add_systems(Update, rotate)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Sprite::from_color(Color::srgb(1.0, 0.55, 0.12), Vec2::splat(160.0)),
        Spinner,
    ));
    commands.spawn((
        Text::new("BEVY 0.20.1  •  ANDROID"),
        TextFont { font_size: FontSize::Px(24.0), ..default() },
        TextColor(Color::WHITE),
        Node { position_type: PositionType::Absolute, top: px(32), left: px(32), ..default() },
    ));
}

fn rotate(time: Res<Time>, mut sprites: Query<&mut Transform, With<Spinner>>) {
    for mut transform in &mut sprites {
        transform.rotate_z(time.delta_secs() * 0.6);
    }
}
