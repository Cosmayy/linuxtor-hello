use std::sync::atomic::{AtomicUsize, Ordering};

/// 0: Türkçe, 1: English, 2: Deutsch
static LANG: AtomicUsize = AtomicUsize::new(0);

pub fn set(language: usize) { LANG.store(language, Ordering::Relaxed); }

/// Türkçe metni anahtar olarak kullanır; çevirisi yoksa olduğu gibi döner.
pub fn t<'a>(source: &'a str) -> &'a str {
    match (LANG.load(Ordering::Relaxed), TABLE.iter().find(|row| row.0 == source)) {
        (1, Some(row)) => row.1,
        (2, Some(row)) => row.2,
        _ => source,
    }
}

/// Betik içindeki kullanıcı mesajlarını çevirir.
pub fn script(mut script: String) -> String {
    for row in TABLE.iter().filter(|row| row.0.contains("oyunkur.nix satırını") || row.0.starts_with("Derleme") || row.0.starts_with("Uygulama menüde")) {
        // Kabuk tırnağını bozmamak için kesme işareti kullanılmaz.
        script = script.replace(row.0, &t(row.0).replace('\'', "’"));
    }
    script
}

pub const TABLE: &[(&str, &str, &str)] = &[
    ("Linuxtor’a Hoş Geldiniz", "Welcome to Linuxtor", "Willkommen bei Linuxtor"),
    ("Devam etmek için dilinizi seçin.", "Choose your language to continue.", "Wähle deine Sprache, um fortzufahren."),
    ("Devam Et  →", "Continue  →", "Weiter  →"),
    ("Paket Kur", "Install", "Installieren"),
    ("Loglar", "Logs", "Protokolle"),
    ("Ayarlar", "Settings", "Einstellungen"),
    ("S.S.S", "FAQ", "FAQ"),
    ("Tek Komut. Tüm ", "One Command. Every ", "Ein Befehl. Alle "),
    ("Oyun", "Gaming", "Gaming"),
    (" Paketleri.", " Package.", "-Pakete."),
    (", ", ", inspired by ", ", inspiriert von "),
    ("’dan yola çıkılarak yazıldı; oyun paketlerini kolayca kurmana yarar.", ", makes installing gaming packages easy.", ", erleichtert die Installation von Spielepaketen."),
    ("Tüm Paketleri Kur  →", "Install All Packages  →", "Alle Pakete installieren  →"),
    ("Ya da tek tek seç.", "Or pick them one by one.", "Oder wähle einzeln aus."),
    ("Seçilenleri Kur", "Install Selected", "Auswahl installieren"),
    ("Tümü", "All", "Alle"),
    ("Başlatıcılar", "Launchers", "Launcher"),
    ("Ek seçenekler", "Extras", "Extras"),
    ("Ek seçenek (Normal)", "Extra (Native)", "Extra (Nativ)"),
    ("Ek seçenek (Flatpak)", "Extra (Flatpak)", "Extra (Flatpak)"),
    ("Uyumluluk", "Compatibility", "Kompatibilität"),
    ("Performans ve araçlar", "Performance and tools", "Leistung und Werkzeuge"),
    ("Yazı tipleri", "Fonts", "Schriftarten"),
    ("Kütüphaneler", "Libraries", "Bibliotheken"),
    ("Kurulum Logları:", "Installation logs:", "Installationsprotokoll:"),
    ("Şifrem neden isteniyor?", "Why is my password required?", "Warum wird mein Passwort verlangt?"),
    ("Paket kurmak yönetici yetkisi ister. Şifreyi sistemin kendi penceresi alır.", "Installing packages needs administrator rights. Your system's own dialog asks for the password.", "Zum Installieren sind Administratorrechte nötig. Das Passwort fragt dein System selbst ab."),
    ("Sistemim güncellenir mi?", "Will my system be updated?", "Wird mein System aktualisiert?"),
    ("Arch ve Void tabanlı sistemlerde kurulumdan önce tam güncelleme yapılır.", "On Arch and Void based systems, a full upgrade runs before installing.", "Auf Arch- und Void-basierten Systemen wird vorher vollständig aktualisiert."),
    ("Kurulum yarıda kalırsa?", "What if the installation stops halfway?", "Was, wenn die Installation abbricht?"),
    ("Logdaki hatayı düzeltip yeniden başlat. Kurulu paketler atlanır.", "Fix the error shown in the log and start again. Installed packages are skipped.", "Behebe den Fehler im Protokoll und starte neu. Installierte Pakete werden übersprungen."),
    ("NixOS'ta ne değişir?", "What changes on NixOS?", "Was ändert sich unter NixOS?"),
    ("/etc/nixos/oyunkur.nix yazılır ve configuration.nix yedeklenir.", "/etc/nixos/oyunkur.nix is written and configuration.nix is backed up.", "/etc/nixos/oyunkur.nix wird angelegt und configuration.nix gesichert."),
    ("cosmay tarafından geliştirildi", "Developed by cosmay", "Entwickelt von cosmay"),
    ("Dil", "Language", "Sprache"),
    ("Açılış", "Startup", "Start"),
    ("Karşılama ekranını atla", "Skip the welcome screen", "Willkommensbildschirm überspringen"),
    ("Kurulum başlasın mı?", "Start the installation?", "Installation starten?"),
    ("paket yönetici yetkisiyle, ek soru sorulmadan kurulacak.", "packages will be installed as administrator without further questions.", "Pakete werden mit Administratorrechten ohne Rückfragen installiert."),
    ("Onaylarsan Steam lisans sözleşmesini de kabul etmiş olursun.", "By confirming you also accept the Steam license agreement.", "Mit der Bestätigung akzeptierst du auch die Steam-Lizenzvereinbarung."),
    ("Steam lisans sözleşmesi", "Steam license agreement", "Steam-Lizenzvereinbarung"),
    ("Komutları göster", "Show commands", "Befehle anzeigen"),
    ("Kur", "Install", "Installieren"),
    ("Vazgeç", "Cancel", "Abbrechen"),
    ("Yönetici izni isteniyor...", "Requesting administrator permission...", "Administratorrechte werden angefragt..."),
    ("Kurulum bitti.", "Installation finished.", "Installation abgeschlossen."),
    ("Kurulum tamamlanamadı. Yukarıdaki logu kontrol et.", "Installation failed. Check the log above.", "Installation fehlgeschlagen. Prüfe das Protokoll oben."),
    ("pkexec çalıştırılamadı. polkit kurulu olmalı.", "Could not run pkexec. polkit must be installed.", "pkexec konnte nicht gestartet werden. polkit muss installiert sein."),
    ("[Kurulum bitmeden pencere kapatılamaz.]", "[The window cannot be closed until installation finishes.]", "[Das Fenster kann erst nach der Installation geschlossen werden.]"),
    ("Uygulama menüde görünmezse oturumu kapatıp aç.", "If the app is missing from the menu, log out and back in.", "Fehlt die App im Menü, melde dich ab und wieder an."),
    ("configuration.nix içindeki imports listesine ./oyunkur.nix satırını elle ekle.", "Add ./oyunkur.nix to the imports list in configuration.nix yourself.", "Füge ./oyunkur.nix selbst zur imports-Liste in configuration.nix hinzu."),
    ("Derleme başarısız, configuration.nix geri alındı.", "Build failed, configuration.nix was restored.", "Build fehlgeschlagen, configuration.nix wurde wiederhergestellt."),
    ("Kurulum hazırlanıyor...", "Preparing installation...", "Installation wird vorbereitet..."),
    ("Bu işlemci mimarisinde yalnızca temel paketler kurulabilir.", "Only basic packages can be installed on this CPU architecture.", "Auf dieser CPU-Architektur sind nur Basispakete installierbar."),
 ];

#[cfg(test)]
mod tests {
    #[test]
    fn every_text_is_translated() {
        let source = include_str!("main.rs");
        for part in source.split("t(\"").skip(1).zip(source.split("t(\"")).filter(|(_, before)| !before.ends_with(char::is_alphanumeric)).map(|p| p.0) {
            let key = &part[..part.find("\")").expect("kapanış")];
            assert!(super::TABLE.iter().any(|row| row.0 == key), "çevirisi yok: {key}");
        }
    }
}
