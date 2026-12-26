pub const FLATPAKS: [(&str, &str); 2] = [("Heroic (Flatpak)", "com.heroicgameslauncher.hgl"), ("Faugus (Flatpak)", "io.github.Faugus.faugus-launcher")];

pub struct Plan { pub id: &'static str, pub name: &'static str, pre: &'static str, cmd: &'static str, pub pkgs: &'static str }

const NIXOS: &str = r#"C=/etc/nixos/configuration.nix
M=/etc/nixos/oyunkur.nix
B=$C.oyunkur-yedek-$(date +%s)
cp "$C" "$B"
tee "$M" >/dev/null <<'NIX'
{ pkgs, ... }:
{
  nixpkgs.config.allowUnfree = true;
  hardware.graphics = { enable = true; enable32Bit = true; };
  programs.steam.enable = true;
  programs.gamescope.enable = true;
  programs.gamemode.enable = true;
  boot.kernel.sysctl."kernel.split_lock_mitigate" = 0;
  environment.systemPackages = with pkgs; [
@PKGS@
  ];
}
NIX
if ! grep -q '\./oyunkur\.nix' "$C"; then
  sed -i 's|\./hardware-configuration\.nix|& ./oyunkur.nix|' "$C"
fi
if ! grep -q '\./oyunkur\.nix' "$C"; then
  echo "configuration.nix içindeki imports listesine ./oyunkur.nix satırını elle ekle."
  exit 1
fi
nixos-rebuild switch || { cp "$B" "$C"; echo "Derleme başarısız, configuration.nix geri alındı."; exit 1; }"#;

impl Plan {
    /// Seçilen paketlerden root olarak çalışacak betiği üretir.
    pub fn script(&self, selected: &[&str]) -> String {
        let ids: Vec<_> = FLATPAKS.iter().filter(|f| selected.contains(&f.0)).map(|f| f.1).collect();
        let native: Vec<_> = selected.iter().copied().filter(|p| !FLATPAKS.iter().any(|f| f.0 == *p)).collect();
        if ids.is_empty() {
            return self.native_script(&native);
        }
        // Flatpak yoksa önce kurulur; NixOS'ta bu, modül üzerinden yapılır.
        let setup = match self.id {
            "nixos" => {
                let module = self.native_script(&native).replace("  programs.steam.enable", "  services.flatpak.enable = true;\n  xdg.portal.enable = true;\n  xdg.portal.extraPortals = [ pkgs.xdg-desktop-portal-gtk ];\n  programs.steam.enable");
                format!("{module}\nexport PATH=\"$PATH:/run/current-system/sw/bin\"")
            }
            id => {
                let install = match id {
                    "cachyos" | "arch" => "pacman -Syu --needed --noconfirm flatpak",
                    "ubuntu" | "debian" => "{ apt-get update && apt-get -y install flatpak; }",
                    "fedora" => "dnf -y install flatpak",
                    "void" => "xbps-install -Sy flatpak",
                    _ => "zypper --non-interactive install flatpak",
                };
                let before = if native.is_empty() { String::new() } else { format!("{}\n", self.native_script(&native)) };
                format!("{before}command -v flatpak >/dev/null || {install}")
            }
        };
        format!("{setup}\nflatpak remote-add --system --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo\nflatpak install --system -y --noninteractive flathub {}\necho 'Uygulama menüde görünmezse oturumu kapatıp aç.'", ids.join(" "))
    }

    fn native_script(&self, selected: &[&str]) -> String {
        if self.id == "nixos" {
            return NIXOS.replace("@PKGS@", &format!("    {}", selected.join(" ")));
        }
        format!("{}\n{} {}", self.pre, self.cmd, selected.join(" "))
    }
}

pub fn plan(id: &str) -> Option<Plan> {
    let (id, name, pre, cmd, pkgs) = match id {
        "cachyos" => ("cachyos", "CachyOS", "", "pacman -Syu --needed --noconfirm", "cachyos-gaming-meta cachyos-gaming-applications"),
        "arch" => ("arch", "Arch tabanlı", "", "pacman -Syu --needed --noconfirm", "alsa-plugins giflib glfw gst-plugins-base-libs lib32-alsa-plugins lib32-gtk3 lib32-libjpeg-turbo lib32-libva lib32-ocl-icd libjpeg-turbo libva libxslt mpg123 ocl-icd openal umu-launcher protontricks ttf-liberation wine winetricks vulkan-tools gamescope goverlay lib32-mangohud lutris mangohud steam wqy-zenhei xorg-fonts-misc"),
        "ubuntu" => ("ubuntu", "Ubuntu tabanlı", "export DEBIAN_FRONTEND=noninteractive\necho 'steam steam/question select I AGREE' | debconf-set-selections\ndpkg --add-architecture i386\nadd-apt-repository -y multiverse\napt-get update", "apt-get -y --no-remove install", "steam-installer lutris wine wine32:i386 winetricks protontricks mangohud goverlay vulkan-tools mesa-vulkan-drivers mesa-vulkan-drivers:i386 libvulkan1 libvulkan1:i386 fonts-liberation fonts-wqy-zenhei"),
        "debian" => ("debian", "Debian", "export DEBIAN_FRONTEND=noninteractive\necho 'steam steam/question select I AGREE' | debconf-set-selections\ndpkg --add-architecture i386\napt-get update", "apt-get -y --no-remove install", "steam-installer lutris wine wine32:i386 winetricks protontricks mangohud goverlay vulkan-tools mesa-vulkan-drivers mesa-vulkan-drivers:i386 libvulkan1 libvulkan1:i386 fonts-liberation fonts-wqy-zenhei"),
        "fedora" => ("fedora", "Fedora tabanlı", "dnf -y install https://mirrors.rpmfusion.org/free/fedora/rpmfusion-free-release-$(rpm -E %fedora).noarch.rpm https://mirrors.rpmfusion.org/nonfree/fedora/rpmfusion-nonfree-release-$(rpm -E %fedora).noarch.rpm", "dnf -y install", "steam lutris wine winetricks protontricks gamescope mangohud mangohud.i686 goverlay vulkan-tools liberation-fonts wqy-zenhei-fonts"),
        "void" => ("void", "Void", "xbps-install -Sy void-repo-nonfree void-repo-multilib void-repo-multilib-nonfree\nxbps-install -Syu -y", "xbps-install -Sy", "steam lutris wine wine-32bit winetricks protontricks gamescope MangoHud MangoHud-32bit libgcc-32bit libstdc++-32bit libdrm-32bit libglvnd-32bit mesa-dri-32bit vulkan-loader-32bit liberation-fonts-ttf"),
        "opensuse-tumbleweed" => ("opensuse-tumbleweed", "openSUSE Tumbleweed", "zypper --non-interactive refresh", "zypper --non-interactive --ignore-unknown install", "alsa-plugins alsa-plugins-32bit libgif7 libgif7-32bit libglfw3 gstreamer-plugins-base gstreamer-plugins-base-32bit libgtk-3-0 libgtk-3-0-32bit libjpeg8 libjpeg8-32bit libva2 libva2-32bit libxslt1 libxslt1-32bit libmpg123-0 libmpg123-0-32bit libOpenCL1 libOpenCL1-32bit libopenal1 libopenal1-32bit libvulkan1 libvulkan1-32bit umu-launcher protontricks liberation-fonts wine wine-32bit winetricks vulkan-tools gamescope gamemode goverlay mangohud mangohud-32bit lutris steam wqy-zenhei-fonts xorg-x11-fonts"),
        "nixos" => ("nixos", "NixOS", "", "", "lutris heroic faugus-launcher mangohud goverlay umu-launcher protontricks winetricks wineWow64Packages.stable vulkan-tools"),
        _ => return None,
    };
    Some(Plan { id, name, pre, cmd, pkgs })
}

/// /etc/os-release içeriğinden kurulum planını seçer.
pub fn detect(os_release: &str) -> Option<Plan> {
    let get = |key: &str| os_release.lines()
        .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
        .unwrap_or("").trim_matches(['"', '\'']).to_string();
    let (id, like) = (get("ID"), get("ID_LIKE"));
    // Değişmez veya özel sistemlerde paket kurmak güvenli değil.
    if ["bazzite", "steamos"].contains(&id.as_str()) || ["silverblue", "kinoite"].contains(&get("VARIANT_ID").as_str()) {
        return None;
    }
    // RHEL türevleri "fedora" benzeri görünür ama bu depolar onlarda çalışmaz.
    if id == "rhel" || like.split_whitespace().any(|l| l == "rhel") {
        return None;
    }
    // Sıra önemli: Ubuntu türevleri "ubuntu debian" bildirir.
    plan(&id).or_else(|| like.split_whitespace().find_map(plan))
}

#[cfg(test)]
mod tests {
    use super::{detect, plan};
    fn name(s: &str) -> Option<&'static str> { detect(s).map(|p| p.id) }
    #[test]
    fn distros() {
        assert_eq!(name("ID=endeavouros\nID_LIKE=arch"), Some("arch"));
        assert_eq!(name("ID=linuxmint\nID_LIKE=\"ubuntu debian\""), Some("ubuntu"));
        assert_eq!(name("ID=nobara\nID_LIKE=fedora"), Some("fedora"));
        assert_eq!(name("ID=\"rocky\"\nID_LIKE=\"rhel centos fedora\""), None);
        assert_eq!(name("ID=bazzite\nID_LIKE=fedora"), None);
    }
    #[test]
    fn scripts_parse() {
        for id in ["cachyos", "arch", "ubuntu", "debian", "fedora", "void", "opensuse-tumbleweed", "nixos"] {
            let p = plan(id).unwrap();
            let script = p.script(&p.pkgs.split(' ').collect::<Vec<_>>());
            assert!(!script.contains("sudo ") && !script.contains("@PKGS@"), "{id}");
            let ok = std::process::Command::new("bash").args(["-n", "-c", &script]).status().unwrap();
            assert!(ok.success(), "{id}");
            let extra = p.script(&[super::FLATPAKS[0].0]);
            assert!(extra.contains("com.heroicgameslauncher.hgl") && !extra.contains("Heroic ("), "{id}");
            assert!(std::process::Command::new("bash").args(["-n", "-c", &extra]).status().unwrap().success(), "{id}");
        }
    }
}
