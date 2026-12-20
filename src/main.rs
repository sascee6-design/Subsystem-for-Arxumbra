pub mod font;
pub mod icons;

#[inline(always)]
const fn platform_title() -> &'static str {
    #[cfg(target_os = "android")]
    {
        "Android-Subsystem-for-Arxumbra"
    }
    #[cfg(target_os = "linux")]
    {
        "Linux-Subsystem-for-Arxumbra"
    }
    #[cfg(target_os = "macos")]
    {
        "macOS-Subsystem-for-Arxumbra"
    }
    #[cfg(target_os = "windows")]
    {
        "Windows-Subsystem-for-Arxumbra"
    }
    #[cfg(not(any(target_os = "android", target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        "Subsystem-for-Arxumbra"
    }
}

Subsystem_for_Arxumbra::bootstrap! {
    header: Subsystem_for_Arxumbra::HeaderDesc {
        title: platform_title(),
        font: font::FONT,
    },
    Subsystem_for_Arxumbra::world_initialization("home") {
        Subsystem_for_Arxumbra::sprite_initialization("background") {
            x: 0,
            y: 0,
            w: 100,
            h: 100,
            c: 080808,
        },
        Subsystem_for_Arxumbra::sprite_initialization("panel") {
            x: 0,
            y: 0,
            w: 33.3,
            h: 100,
            c: 121212,
        },
        Subsystem_for_Arxumbra::world_spawning("home") {
            Subsystem_for_Arxumbra::sprite_spawning("background") {},
            Subsystem_for_Arxumbra::sprite_spawning("panel") {},
        },
    }
} 
