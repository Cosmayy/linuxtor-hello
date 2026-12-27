use eframe::egui;

/// Gömülü logo (Simple Icons, CC0). Logosu olmayanlar için None.
pub fn logo(key: &str) -> Option<egui::ImageSource<'static>> {
    let key = match key {
        "steam-installer" => "steam", "Heroic (Flatpak)" | "Heroic (Normal)" => "heroicgameslauncher", "Faugus (Flatpak)" | "Faugus (Normal)" => "faugus-launcher", k if k.contains("proton") && !k.contains("cachyos-gaming") => "proton", "vulkan-tools" => "vulkan", "heroic" | "heroic-games-launcher" => "heroicgameslauncher",
        "arch" => "archlinux", "faugus" => "faugus-launcher", "void" => "voidlinux", "opensuse-tumbleweed" => "opensuse", "nobara" => "nobaralinux",
        "mint" => "linuxmint", "pop" => "popos", k if k.starts_with("wine") && k != "winetricks" => "wine", k => k,
    };
    Some(match key {
        "proton" => egui::include_image!("../assets/icons/proton.png"),
        "faugus-launcher" => egui::include_image!("../assets/icons/faugus.png"),
        "goverlay" => egui::include_image!("../assets/icons/goverlay.png"),
        "winetricks" => egui::include_image!("../assets/icons/winetricks.svg"),
        "web" => egui::include_image!("../assets/icons/web.svg"),
        "steam" => egui::include_image!("../assets/icons/steam.svg"),
        "wine" => egui::include_image!("../assets/icons/wine.svg"),
        "lutris" => egui::include_image!("../assets/icons/lutris.svg"),
        "vulkan" => egui::include_image!("../assets/icons/vulkan.svg"),
        "heroicgameslauncher" => egui::include_image!("../assets/icons/heroicgameslauncher.svg"),
        "archlinux" => egui::include_image!("../assets/icons/archlinux.svg"),
        "cachyos" => egui::include_image!("../assets/icons/cachyos.svg"),
        "ubuntu" => egui::include_image!("../assets/icons/ubuntu.svg"),
        "debian" => egui::include_image!("../assets/icons/debian.svg"),
        "fedora" => egui::include_image!("../assets/icons/fedora.svg"),
        "voidlinux" => egui::include_image!("../assets/icons/voidlinux.svg"),
        "opensuse" => egui::include_image!("../assets/icons/opensuse.svg"),
        "nixos" => egui::include_image!("../assets/icons/nixos.svg"),
        "nobaralinux" => egui::include_image!("../assets/icons/nobaralinux.svg"),
        "linuxmint" => egui::include_image!("../assets/icons/linuxmint.svg"),
        "popos" => egui::include_image!("../assets/icons/popos.svg"),
        "manjaro" => egui::include_image!("../assets/icons/manjaro.svg"),
        "endeavouros" => egui::include_image!("../assets/icons/endeavouros.svg"),
        "github" => egui::include_image!("../assets/icons/github.svg"),
        _ => return None,
    })
}

pub const CATEGORIES: [&str; 7] = ["Başlatıcılar", "Ek seçenek (Normal)", "Ek seçenek (Flatpak)", "Uyumluluk", "Performans ve araçlar", "Yazı tipleri", "Kütüphaneler"];

pub fn category(p: &str) -> usize {
    if p.ends_with("(Normal)") { return 1; }
    if p.ends_with("(Flatpak)") { return 2; }
    let has = |list: &[&str]| list.iter().any(|k| p.contains(k));
    if has(&["steam", "lutris", "heroic", "faugus", "umu", "cachyos-gaming-applications"]) { 0 }
    else if has(&["wine", "proton", "cachyos-gaming-meta"]) { 3 }
    else if has(&["mangohud", "goverlay", "gamescope", "gamemode", "vulkan-tools"]) { 4 }
    else if has(&["font", "ttf-", "wqy"]) { 5 }
    else { 6 }
}
