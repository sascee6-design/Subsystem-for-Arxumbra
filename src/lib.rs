mod menu_logic;

use bevy::prelude::*;

#[derive(Component)]
struct Menu;

#[bevy_main]
pub fn main() {
    #[cfg(target_os = "android")]
    fullscreen();

    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(bevy::winit::WinitSettings::mobile())
        .insert_resource(ClearColor(Color::srgb(0.025, 0.04, 0.10)))
        .add_systems(Startup, setup)
        .add_systems(Update, toggle_menu)
        .run();
}

#[cfg(target_os = "android")]
fn fullscreen() {
    use bevy::android::{android_activity::WindowManagerFlags, ANDROID_APP};
    use jni::{objects::JObject, JavaVM};

    let Some(app) = ANDROID_APP.get() else { return };
    app.set_window_flags(WindowManagerFlags::FULLSCREEN, WindowManagerFlags::FORCE_NOT_FULLSCREEN);
    // Android's Java framework is invoked via JNI; no Java source or custom Activity.
    // The fullscreen theme and native flag remain active if this call is rejected.
    let result = (|| -> jni::errors::Result<()> {
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast())? };
        let mut env = vm.attach_current_thread()?;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        let window = env.call_method(&activity, "getWindow", "()Landroid/view/Window;", &[])?.l()?;
        let view = env.call_method(&window, "getDecorView", "()Landroid/view/View;", &[])?.l()?;
        let call = env.call_method(&view, "setSystemUiVisibility", "(I)V", &[jni::objects::JValue::Int(0x1706)]);
        if call.is_err() { let _ = env.exception_clear(); }
        call?;
        Ok(())
    })();
    if let Err(error) = result { eprintln!("Immersive mode: {error}"); }
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0), top: px(0), width: percent(100.0 / 3.0), height: percent(100),
            border: UiRect { right: px(2), ..default() },
            display: Display::None,
            ..default()
        },
        BackgroundColor(Color::srgb(0.12, 0.16, 0.23)),
        BorderColor::all(Color::srgb(0.55, 0.75, 0.95)),
        Menu,
    ));
    // Draw the button as geometry, independent of the default font's glyph coverage.
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: px(16), left: px(16), width: px(64), height: px(64),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(6),
            ..default()
        },
        ZIndex(10),
    )).with_children(|parent| {
        for _ in 0..3 {
            parent.spawn((
                Node { width: px(30), height: px(3), ..default() },
                BackgroundColor(Color::WHITE),
            ));
        }
    });
}

fn toggle_menu(touches: Res<Touches>, mouse: Res<ButtonInput<MouseButton>>, windows: Query<&Window>, mut menu: Query<&mut Node, With<Menu>>) {
    let within_button = |p: Vec2| menu_logic::hit_button(p.x, p.y);
    let touched = touches.iter_just_pressed().any(|touch| within_button(touch.position()));
    let clicked = mouse.just_pressed(MouseButton::Left)
        && windows.single().ok().and_then(Window::cursor_position).is_some_and(within_button);
    if touched || clicked {
        for mut node in &mut menu {
            node.display = if node.display == Display::None { Display::Flex } else { Display::None };
        }
    }
}
