#[cfg(not(target_os = "android"))]
fn main() {
    bevy_android_fullscreen::main();
}

#[cfg(target_os = "android")]
fn main() {}
