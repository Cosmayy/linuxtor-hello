pub const FLATPAKS: [(&str, &str); 2] = [("Heroic (Flatpak)", "com.heroicgameslauncher.hgl"), ("Faugus (Flatpak)", "io.github.Faugus.faugus-launcher")];

const HEROIC_DEB: &str = r#"apt-get -y install curl
d=$(mktemp -d); chmod 755 "$d"
url=$(curl -fsSL https://api.github.com/repos/Heroic-Games-Launcher/HeroicGamesLauncher/releases/latest | grep -o 'https://[^"]*amd64\.deb' | head -n1)
curl -fsSL -o "$d/heroic.deb" "$url"
apt-get -y --no-remove install "$d/heroic.deb"
rm -r "$d""#;

/// Flatpak dışındaki kurulum yolları. Yol yoksa None.
fn normal(id: &str, app: &str) -> Option<String> {
    Some(match (id, app) {
        ("cachyos", "Heroic") => "pacman -Syu --needed --noconfirm heroic-games-launcher".into(),
        ("cachyos", "Faugus") => "pacman -Syu --needed --noconfirm faugus-launcher".into(),
        ("fedora", "Heroic") => "dnf -y copr enable atim/heroic-games-launcher\ndnf -y install heroic-games-launcher-bin".into(),
        ("fedora", "Faugus") => "dnf -y copr enable faugus/faugus-launcher\ndnf -y install faugus-launcher".into(),
        ("ubuntu" | "debian", "Heroic") => format!("apt-get update\n{HEROIC_DEB}"),
        ("ubuntu", "Faugus") => "dpkg --add-architecture i386\nadd-apt-repository -y ppa:faugus/faugus-launcher\napt-get update\napt-get -y --no-remove install faugus-launcher".into(),
        ("debian", "Faugus") => r#"dpkg --add-architecture i386
apt-get update
apt-get -y install curl
d=$(mktemp -d); chmod 755 "$d"
curl -fsSL -o "$d/faugus.deb" https://github.com/Faugus/faugus-launcher/releases/download/2.7.0/faugus-launcher_2.7.0-1_all.deb
apt-get -y --no-remove install "$d/faugus.deb"
rm -r "$d""#.into(),
        _ => return None,
    })
}

pub const NORMALS: [(&str, &str); 2] = [("Heroic (Normal)", "Heroic"), ("Faugus (Normal)", "Faugus")];

pub struct Plan { pub id: &'static str, pub name: &'static str, pre: &'static str, cmd: &'static str, pub pkgs: &'static str, pub arm: bool }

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
    /// x86_64 dışında Steam, Wine ve 32 bit paketler yoktur; yalnızca taşınabilir olanlar kalır.
    pub fn for_arch(mut self, arch: &str) -> Plan {
        if arch == "x86_64" { return self; }
        self.arm = true;
        const PORTABLE: [&str; 9] = ["lutris", "mangohud", "vulkan-tools", "mesa-vulkan-drivers", "libvulkan1", "libvulkan1-32bit", "fonts-liberation", "liberation-fonts", "ttf-liberation"];
        self.pkgs = Box::leak(self.pkgs.split(' ').filter(|p| PORTABLE.contains(p) && !p.ends_with("32bit")).collect::<Vec<_>>().join(" ").into_boxed_str());
        self.pre = match self.id {
            "ubuntu" | "debian" => "apt-get update",
            "void" => "xbps-install -Syu -y",
            "fedora" => "true",
            _ => self.pre,
        };
        if self.id == "cachyos" {
            self.pkgs = "lutris";
            self.pre = "true";
        }
        if self.id == "nixos" { self.pkgs = "lutris"; }
        self
    }

    pub fn has_normal(&self, app: &str) -> bool { !self.arm && normal(self.id, app).is_some() }

    pub fn script(&self, selected: &[&str]) -> String {
        let extra: Vec<_> = NORMALS.iter().filter(|n| selected.contains(&n.0)).filter_map(|n| normal(self.id, n.1)).collect();
        let rest: Vec<_> = selected.iter().copied().filter(|p| !NORMALS.iter().any(|n| n.0 == *p)).collect();
        if extra.is_empty() {
            return self.base_script(&rest);
        }
        let base = if rest.is_empty() { String::new() } else { format!("{}\n", self.base_script(&rest)) };
        format!("{base}{}", extra.join("\n"))
    }

    fn base_script(&self, selected: &[&str]) -> String {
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
            let module = NIXOS.replace("@PKGS@", &format!("    {}", selected.join(" ")));
            if !self.arm { return module; }
            return module.lines().filter(|l| !["enable32Bit", "programs.steam", "programs.gamescope", "split_lock"].iter().any(|x| l.contains(x)))
                .collect::<Vec<_>>().join("\n");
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
    Some(Plan { id, name, pre, cmd, pkgs, arm: false })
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
    fn arm_has_no_x86_packages() {
        for id in ["arch", "ubuntu", "debian", "fedora", "void", "opensuse-tumbleweed"] {
            let p = plan(id).unwrap().for_arch("aarch64");
            let script = p.script(&p.pkgs.split(' ').collect::<Vec<_>>());
            assert!(!p.pkgs.is_empty() && !script.contains("i386") && !script.contains("steam"), "{id}: {script}");
        }
    }
    #[test]
    fn scripts_parse() {
        for id in ["cachyos", "arch", "ubuntu", "debian", "fedora", "void", "opensuse-tumbleweed", "nixos"] {
            let p = plan(id).unwrap();
            let script = p.script(&p.pkgs.split(' ').collect::<Vec<_>>());
            assert!(!script.contains("sudo ") && !script.contains("@PKGS@"), "{id}");
            let ok = std::process::Command::new("bash").args(["-n", "-c", &script]).status().unwrap();
            assert!(ok.success(), "{id}");
            for n in super::NORMALS {
                if p.has_normal(n.1) {
                    let s = p.script(&[n.0]);
                    assert!(!s.contains("(Normal)"), "{id}");
                    assert!(std::process::Command::new("bash").args(["-n", "-c", &s]).status().unwrap().success(), "{id}");
                }
            }
            let extra = p.script(&[super::FLATPAKS[0].0]);
            assert!(extra.contains("com.heroicgameslauncher.hgl") && !extra.contains("Heroic ("), "{id}");
            assert!(std::process::Command::new("bash").args(["-n", "-c", &extra]).status().unwrap().success(), "{id}");
        }
    }
}
