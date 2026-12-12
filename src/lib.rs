use bevy::prelude::*;

#[bevy_main]
pub fn main() {
    #[cfg(target_os = "android")]
    fullscreen();

    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(bevy::winit::WinitSettings::mobile())
        .insert_resource(ClearColor(Color::srgb(0.055, 0.055, 0.055)))
        .add_systems(Startup, setup)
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
    commands.spawn(Node {
        width: percent(100), height: percent(100),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        padding: UiRect::all(px(16)),
        ..default()
    }).with_children(|screen| {
        screen.spawn((
            Node {
                width: percent(100), max_width: px(680),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(24)), row_gap: px(24),
                border: UiRect::all(px(2)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.095, 0.095, 0.095)),
            BorderColor::all(Color::srgb(0.20, 0.20, 0.20)),
            BorderRadius::all(px(14)),
        )).with_children(|card| {
            card.spawn(Node {
                align_items: AlignItems::Center, column_gap: px(20), ..default()
            }).with_children(|header| {
                // File-tree icon: simple Bevy UI geometry, no image or glyph dependency.
                header.spawn(Node { width: px(38), height: px(38), position_type: PositionType::Relative, ..default() })
                    .with_children(|icon| {
                        for (x, y, w, h) in [(4, 6, 4, 26), (4, 6, 30, 4), (4, 18, 24, 4), (4, 30, 27, 4)] {
                            icon.spawn((
                                Node { position_type: PositionType::Absolute, left: px(x), top: px(y), width: px(w), height: px(h), ..default() },
                                BackgroundColor(Color::srgb(0.88, 0.88, 0.88)),
                                BorderRadius::all(px(2)),
                            ));
                        }
                    });
                header.spawn((
                    Text::new("Explorer"),
                    TextFont { font_size: FontSize::Px(32.0), ..default() },
                    TextColor(Color::srgb(0.91, 0.91, 0.91)),
                ));
            });
            card.spawn((
                Node { width: percent(100), height: px(1), ..default() },
                BackgroundColor(Color::srgb(0.19, 0.19, 0.19)),
            ));
            card.spawn(Node {
                width: percent(100), min_height: px(62),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(16), row_gap: px(16),
                ..default()
            }).with_children(|row| {
                row.spawn((
                    Text::new("Files and folders"),
                    TextFont { font_size: FontSize::Px(18.0), ..default() },
                    TextColor(Color::srgb(0.56, 0.56, 0.56)),
                ));
                // This button is deliberately inert: no click handler or action.
                row.spawn((
                    Button,
                    Node {
                        min_width: px(156), height: px(56),
                        align_items: AlignItems::Center, justify_content: JustifyContent::Center,
                        column_gap: px(12), border: UiRect::all(px(1)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.20, 0.20, 0.20)),
                    BorderColor::all(Color::srgb(0.34, 0.34, 0.34)),
                    BorderRadius::all(px(10)),
                )).with_children(|button| {
                    // Stylized rocket drawn as a small pill and its fins.
                    button.spawn(Node { position_type: PositionType::Relative, width: px(22), height: px(29), ..default() })
                        .with_children(|icon| {
                            icon.spawn((
                                Node { position_type: PositionType::Absolute, left: px(4), top: px(1), width: px(14), height: px(24), ..default() },
                                BackgroundColor(Color::srgb(0.88, 0.88, 0.88)),
                                BorderRadius::all(px(7)),
                            ));
                            icon.spawn((
                                Node { position_type: PositionType::Absolute, left: px(0), top: px(18), width: px(22), height: px(5), ..default() },
                                BackgroundColor(Color::srgb(0.88, 0.88, 0.88)),
                                BorderRadius::all(px(2)),
                            ));
                            icon.spawn((
                                Node { position_type: PositionType::Absolute, left: px(8), top: px(8), width: px(6), height: px(6), ..default() },
                                BackgroundColor(Color::srgb(0.20, 0.20, 0.20)),
                                BorderRadius::MAX,
                            ));
                        });
                    button.spawn((
                        Text::new("Launch"),
                        TextFont { font_size: FontSize::Px(22.0), ..default() },
                        TextColor(Color::srgb(0.92, 0.92, 0.92)),
                    ));
                });
            });
        });
    });
}
