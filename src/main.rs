mod distro;
mod i18n;
mod icons;
use i18n::t;
use eframe::egui::{self, Align, Color32, FontId, Layout, Rect, RichText, Sense, Stroke, StrokeKind, pos2, vec2};
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, channel};

const LOGO: &[u8] = include_bytes!("../assets/logo.png");
const SITE: &str = "https://linuxtor.vercel.app";
const GITHUB: &str = "https://github.com/Viastos";
const BG: Color32 = Color32::from_rgb(0x0c, 0x0d, 0x11);
const CARD: Color32 = Color32::from_rgb(0x15, 0x16, 0x1b);
const LOGBG: Color32 = Color32::from_rgb(0x09, 0x0a, 0x0c);
const LINE: Color32 = Color32::from_rgb(0x2a, 0x2b, 0x31);
const RED: Color32 = Color32::from_rgb(0xd9, 0x1f, 0x2e);
const PINK: Color32 = Color32::from_rgb(0xff, 0x45, 0x55);
const GREEN: Color32 = Color32::from_rgb(0x5e, 0xe2, 0xb0);
const MUTED: Color32 = Color32::from_rgb(0xae, 0xb0, 0xb8);

fn font(name: &str, size: f32) -> FontId { FontId::new(size, egui::FontFamily::Name(name.into())) }
fn text(s: &str, name: &str, size: f32, color: Color32) -> RichText { RichText::new(s).font(font(name, size)).color(color) }

/// Farklı renklerde parçalardan oluşan tek satır.
fn job(parts: &[(&str, &str, Color32)], size: f32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    for (s, name, color) in parts {
        job.append(s, 0.0, egui::TextFormat::simple(font(name, size), *color));
    }
    job
}

#[derive(PartialEq, Clone, Copy)]
enum Page { Welcome, Install, Logs, Settings, Faq }

const LANGUAGES: [&str; 3] = ["Türkçe", "English", "Deutsch"];
const FILTERS: [(&str, &[usize]); 6] = [("Başlatıcılar", &[0]), ("Ek seçenekler", &[1, 2]), ("Uyumluluk", &[3]),
    ("Performans ve araçlar", &[4]), ("Yazı tipleri", &[5]), ("Kütüphaneler", &[6])];

fn settings_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME").map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")))?;
    Some(base.join("linuxtor/settings"))
}

struct App {
    distro_id: String,
    plan: Option<distro::Plan>,
    system: String,
    selected: Vec<(&'static str, bool)>,
    page: Page,
    language: usize,
    skip_welcome: bool,
    filter: Option<usize>,
    confirm: Option<Vec<&'static str>>,
    countdown: Option<(std::time::Instant, String)>,
    log: String,
    progress: Option<u32>,
    output: Option<Receiver<Result<String, String>>>,
    logo: egui::TextureHandle,
}

/// Paket yöneticisinin "(3/45)" veya "[ 3/45]" sayacından yüzde çıkarır.
fn percent(line: &str) -> Option<u32> {
    let start = line.find(['(', '['])? + 1;
    let inner = &line[start..start + line[start..].find([')', ']'])?];
    let (a, b) = inner.split_once('/')?;
    let (a, b): (u32, u32) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
    (b > 0 && a <= b).then(|| a * 100 / b)
}

/// Seçilebilir yuvarlak etiket.
fn chip(ui: &mut egui::Ui, label: &str, on: bool) -> bool {
    let button = egui::Button::new(text(label, "semi", 11.0, if on { Color32::WHITE } else { MUTED }))
        .fill(if on { RED } else { CARD }).stroke(Stroke::new(1.0, if on { RED } else { LINE }))
        .corner_radius(14).min_size(vec2(0.0, 28.0));
    ui.add(button).clicked()
}

impl App {
    fn install(&mut self, ctx: egui::Context, script: String) {
        let (tx, rx) = channel();
        self.output = Some(rx);
        self.log = format!("{}\n", t("Yönetici izni isteniyor..."));
        std::thread::spawn(move || {
            // Flatpak içindeyken komut ana sistemde çalışmalı.
            let mut command = if sandboxed() {
                let mut c = Command::new("flatpak-spawn");
                c.args(["--host", "pkexec"]);
                c
            } else {
                Command::new("pkexec")
            };
            let child = command.args(["bash", "-c", &format!("exec 2>&1\nset -e\n{script}")])
                .stdin(Stdio::null()).stdout(Stdio::piped()).spawn();
            let result = child.and_then(|mut child| {
                let mut out = BufReader::new(child.stdout.take().expect("piped"));
                let mut line = Vec::new();
                while out.read_until(b'\n', &mut line)? > 0 {
                    let _ = tx.send(Ok(String::from_utf8_lossy(&line).into_owned()));
                    ctx.request_repaint();
                    line.clear();
                }
                child.wait()
            });
            let _ = tx.send(Err(match result {
                Ok(s) if s.success() => format!("\n{}", t("Kurulum bitti.")),
                Ok(s) => format!("\n{} ({s})", t("Kurulum tamamlanamadı. Yukarıdaki logu kontrol et.")),
                Err(e) => format!("\n{} ({e})", t("pkexec çalıştırılamadı. polkit kurulu olmalı.")),
            }));
            ctx.request_repaint();
        });
    }

    fn save(&self) {
        let Some(path) = settings_path() else { return };
        let data = format!("lang={}\nskip={}\n", self.language, self.skip_welcome as u8);
        // Ayar yazılamazsa program çalışmaya devam eder.
        if let Some(dir) = path.parent() { let _ = std::fs::create_dir_all(dir); }
        let _ = std::fs::write(path, data);
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        let before = (self.language, self.skip_welcome);
        ui.add_space(24.0);
        ui.label(text(t("Ayarlar"), "head", 28.0, Color32::WHITE));
        ui.add_space(20.0);
        ui.label(text(t("Dil"), "semi", 14.0, Color32::WHITE));
        ui.horizontal(|ui| {
            for (i, name) in LANGUAGES.iter().enumerate() {
                if chip(ui, name, self.language == i) { self.language = i; }
            }
        });
        ui.add_space(20.0);
        ui.label(text(t("Açılış"), "semi", 14.0, Color32::WHITE));
        ui.checkbox(&mut self.skip_welcome, t("Karşılama ekranını atla"));
        if before != (self.language, self.skip_welcome) { self.save(); }
    }

    fn welcome(&mut self, ui: &mut egui::Ui) {
        let screen = ui.max_rect();
        ui.vertical_centered(|ui| {
            ui.add_space((screen.height() - 410.0).max(0.0) / 2.0);
            ui.add(egui::Image::new(&self.logo).max_height(190.0));
            ui.add_space(18.0);
            ui.label(text(t("Linuxtor’a Hoş Geldiniz"), "head", 44.0, Color32::WHITE));
            ui.add_space(8.0);
            ui.label(text(t("Devam etmek için dilinizi seçin."), "body", 14.0, MUTED));
            ui.add_space(22.0);
            let (row, _) = ui.allocate_exact_size(vec2(552.0, 50.0), Sense::hover());
            for (i, name) in LANGUAGES.iter().enumerate() {
                let r = Rect::from_min_size(row.min + vec2(i as f32 * 188.0, 0.0), vec2(176.0, 50.0));
                if ui.interact(r, ui.id().with(i), Sense::click()).clicked() { self.language = i; }
                let on = self.language == i;
                let fill = if on { Color32::from_rgb(0x1e, 0x11, 0x16) } else { CARD };
                ui.painter().rect(r, 12.0, fill, Stroke::new(1.5, if on { RED } else { LINE }), StrokeKind::Inside);
                ui.painter().text(r.left_center() + vec2(18.0, 0.0), egui::Align2::LEFT_CENTER, name, font("semi", 14.0), Color32::WHITE);
                let dot = r.right_center() - vec2(28.0, 0.0);
                ui.painter().circle_filled(dot, 7.0, Color32::WHITE);
                if on { ui.painter().circle(dot, 5.5, RED, Stroke::new(1.5, Color32::WHITE)); }
            }
        });
        let r = Rect::from_min_size(screen.max - vec2(195.0, 92.0), vec2(146.0, 46.0));
        let button = egui::Button::new(text(t("Devam Et  →"), "head", 15.0, Color32::WHITE)).fill(RED).corner_radius(12);
        if ui.put(r, button).clicked() { self.page = Page::Install; self.save(); }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 74.0), Sense::hover());
        let p = ui.painter().clone();
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        p.image(self.logo.id(), Rect::from_min_size(r.min + vec2(0.0, 12.0), vec2(48.0, 48.0)), uv, Color32::WHITE);
        p.text(r.left_center() + vec2(58.0, 0.0), egui::Align2::LEFT_CENTER, "Linuxtor", font("head", 19.0), Color32::WHITE);
        for (i, (label, page)) in [("Paket Kur", Page::Install), ("Loglar", Page::Logs), ("Ayarlar", Page::Settings), ("S.S.S", Page::Faq)].into_iter().enumerate() {
            let tab = Rect::from_center_size(r.center() + vec2((i as f32 - 1.5) * 88.0, 0.0), vec2(82.0, 30.0));
            if ui.interact(tab, ui.id().with(label), Sense::click()).clicked() { self.page = page; }
            let color = if self.page == page { Color32::WHITE } else { MUTED };
            p.text(tab.center(), egui::Align2::CENTER_CENTER, t(label), font("semi", 12.0), color);
        }
        // Sağda: logo, algılanan dağıtım ve durum noktası.
        let ok = self.plan.is_some();
        p.circle_filled(r.right_center() - vec2(4.0, 0.0), 4.0, if ok { GREEN } else { PINK });
        let name = p.text(r.right_center() - vec2(18.0, 0.0), egui::Align2::RIGHT_CENTER, &self.system, font("semi", 12.0), MUTED);
        if let Some(logo) = icons::logo(&self.distro_id).or_else(|| self.plan.as_ref().and_then(|p| icons::logo(p.id))) {
            let at = Rect::from_center_size(pos2(name.left() - 16.0, r.center().y), vec2(18.0, 18.0));
            egui::Image::new(logo).paint_at(ui, at);
        }
        p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, LINE));
    }

    fn install_page(&mut self, ui: &mut egui::Ui) {
        let ready = self.plan.is_some() && self.output.is_none() && self.countdown.is_none();
        let mut chosen = None;
        ui.vertical_centered(|ui| {
            ui.add_space(32.0);
            ui.label(job(&[(t("Tek Komut. Tüm "), "head", Color32::WHITE), (t("Oyun"), "head", PINK), (t(" Paketleri."), "head", Color32::WHITE)], 46.0));
            ui.add_space(8.0);
            ui.label(job(&[("Linuxtor", "semi", PINK), (t(", "), "body", MUTED), ("CachyOS-Hello", "semi", GREEN),
                (t("’dan yola çıkılarak yazıldı; oyun paketlerini kolayca kurmana yarar."), "body", MUTED)], 12.5));
            ui.add_space(24.0);
            let (r, response) = ui.allocate_exact_size(vec2(490.0, 86.0), if ready { Sense::click() } else { Sense::hover() });
            for grow in [18.0, 12.0, 7.0] {
                ui.painter().rect_filled(r.expand(grow), 22.0 + grow, Color32::from_rgba_unmultiplied(0xd9, 0x1f, 0x2e, if ready { 14 } else { 0 }));
            }
            ui.painter().rect_filled(r, 22.0, if !ready { LINE } else if response.hovered() { PINK } else { RED });
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, t("Tüm Paketleri Kur  →"), font("head", 25.0), Color32::WHITE);
            if response.clicked() {
                chosen = Some(self.selected.iter().filter(|p| p.1 || !p.0.ends_with(')')).map(|p| p.0).collect());
            }
        });
        ui.add_space(30.0);
        let picked: Vec<&'static str> = self.selected.iter().filter(|p| p.1).map(|p| p.0).collect();
        ui.horizontal(|ui| {
            ui.label(text(t("Ya da tek tek seç."), "semi", 13.0, Color32::WHITE));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let button = egui::Button::new(text(&format!("{} ({})", t("Seçilenleri Kur"), picked.len()), "semi", 12.0, Color32::WHITE))
                    .fill(BG).stroke(Stroke::new(1.0, Color32::from_gray(80))).corner_radius(10).min_size(vec2(128.0, 34.0));
                if ui.add_enabled(ready && !picked.is_empty(), button).clicked() { chosen = Some(picked.clone()); }
            });
        });
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if chip(ui, t("Tümü"), self.filter.is_none()) { self.filter = None; }
            for (i, (label, ids)) in FILTERS.iter().enumerate() {
                if !self.selected.iter().any(|p| ids.contains(&icons::category(p.0))) { continue; }
                if chip(ui, t(label), self.filter == Some(i)) { self.filter = Some(i); }
            }
        });
        ui.add_space(6.0);
        // Fare tekerleği kartların üzerindeyken yana kaydırır.
        let zone = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 66.0));
        if ui.rect_contains_pointer(zone) {
            ui.input_mut(|i| { i.smooth_scroll_delta.x += i.smooth_scroll_delta.y; i.smooth_scroll_delta.y = 0.0; });
        }
        let mut order: Vec<usize> = (0..self.selected.len()).collect();
        if let Some(f) = self.filter {
            order.retain(|&i| FILTERS[f].1.contains(&icons::category(self.selected[i].0)));
        }
        order.sort_by_key(|&i| icons::category(self.selected[i].0));
        let mut clicked = None;
        egui::ScrollArea::horizontal().id_salt(("cards", self.filter)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                for i in order {
                    let (name, on) = self.selected[i];
                    let (r, response) = ui.allocate_exact_size(vec2(171.0, 58.0), Sense::click());
                    if response.clicked() { clicked = Some(i); }
                    let border = if on { Color32::from_rgb(0x55, 0x22, 0x2b) } else { LINE };
                    ui.painter().rect(r, 12.0, CARD, Stroke::new(1.0, border), StrokeKind::Inside);
                    let at = Rect::from_min_size(r.min + vec2(10.0, 15.0), vec2(28.0, 28.0));
                    match icons::logo(name) {
                        Some(logo) => egui::Image::new(logo).paint_at(ui, at),
                        None => {
                            ui.painter().rect_filled(at, 7.0, LINE);
                            ui.painter().text(at.center(), egui::Align2::CENTER_CENTER, name[..1].to_uppercase(), font("head", 14.0), Color32::WHITE);
                        }
                    }
                    let clip = ui.painter().with_clip_rect(Rect::from_min_max(r.min, r.max - vec2(8.0, 0.0)));
                    clip.text(r.min + vec2(46.0, 26.0), egui::Align2::LEFT_CENTER, name, font("semi", 11.0), Color32::WHITE);
                    clip.text(r.min + vec2(46.0, 43.0), egui::Align2::LEFT_CENTER, t(icons::CATEGORIES[icons::category(name)]), font("body", 9.0), MUTED);
                    let check = Rect::from_min_size(pos2(r.right() - 25.0, r.top() + 10.0), vec2(14.0, 14.0));
                    ui.painter().rect_filled(check, 2.0, if on { RED } else { Color32::WHITE });
                    if on {
                        let points = [vec2(3.0, 7.0), vec2(6.0, 10.0), vec2(11.0, 4.0)].map(|v| check.min + v);
                        ui.painter().line(points.to_vec(), Stroke::new(2.0, Color32::WHITE));
                    }
                    response.on_hover_text(name);
                }
            });
            ui.add_space(8.0);
        });
        if let Some(i) = clicked {
            self.selected[i].1 = !self.selected[i].1;
            // Aynı uygulamanın Normal ve Flatpak sürümü birlikte seçilmesin.
            let (name, on) = self.selected[i];
            if on && name.ends_with(')') {
                let app = name.split(' ').next();
                self.selected.iter_mut().filter(|p| p.0 != name && p.0.split(' ').next() == app).for_each(|p| p.1 = false);
            }
        }
        ui.add_space(8.0);
        self.log_box(ui);
        if chosen.is_some() { self.confirm = chosen; }
    }

    fn log_box(&self, ui: &mut egui::Ui) {
        let height = (ui.available_height() - 36.0).max(120.0);
        egui::Frame::new().fill(LOGBG).stroke(Stroke::new(1.0, LINE)).corner_radius(14).inner_margin(18).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(text(t("Kurulum Logları:"), "semi", 12.0, Color32::WHITE));
                if self.output.is_some() { ui.add(egui::Spinner::new().size(14.0).color(RED)); }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if let Some(p) = self.progress {
                        ui.label(text(&format!("%{p}"), "semi", 12.0, Color32::from_rgb(0x8f, 0xb4, 0xff)));
                    }
                });
            });
            egui::ScrollArea::vertical().id_salt("log").max_height(height - 30.0).auto_shrink(false).stick_to_bottom(true)
                .show(ui, |ui| ui.label(RichText::new(&self.log).monospace().size(11.0).color(MUTED)));
        });
    }

    fn faq(&self, ui: &mut egui::Ui) {
        for (q, a) in [
            ("Şifrem neden isteniyor?", "Paket kurmak yönetici yetkisi ister. Şifreyi sistemin kendi penceresi alır."),
            ("Sistemim güncellenir mi?", "Arch ve Void tabanlı sistemlerde kurulumdan önce tam güncelleme yapılır."),
            ("Kurulum yarıda kalırsa?", "Logdaki hatayı düzeltip yeniden başlat. Kurulu paketler atlanır."),
            ("NixOS'ta ne değişir?", "/etc/nixos/oyunkur.nix yazılır ve configuration.nix yedeklenir."),
        ] {
            ui.add_space(18.0);
            ui.label(text(t(q), "head", 17.0, Color32::WHITE));
            ui.label(text(t(a), "body", 13.0, MUTED));
        }
        ui.add_space(30.0);
        ui.horizontal(|ui| {
            for (key, label, url) in [("web", "linuxtor.vercel.app", SITE), ("github", "GitHub", GITHUB)] {
                if let Some(logo) = icons::logo(key) { ui.add(egui::Image::new(logo).fit_to_exact_size(vec2(15.0, 15.0))); }
                ui.hyperlink_to(text(label, "semi", 12.0, Color32::WHITE), url);
                ui.add_space(14.0);
            }
        });
        ui.add_space(6.0);
        ui.label(text(t("cosmay tarafından geliştirildi"), "body", 11.0, MUTED));
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        i18n::set(self.language);
        let mut done = false;
        if let Some(rx) = &self.output {
            for message in rx.try_iter() {
                match message {
                    Ok(line) => {
                        if let Some(p) = percent(&line) { self.progress = Some(p); }
                        self.log.push_str(&line);
                    }
                    Err(end) => {
                        self.progress = end.contains(t("Kurulum bitti.")).then_some(100);
                        self.log.push_str(&end);
                        done = true;
                    }
                }
            }
        }
        if done { self.output = None; }
        // Kurulum sürerken kapatmak paket yöneticisini yarıda kesebilir.
        if self.output.is_some() && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.log.push_str(&format!("\n{}\n", t("[Kurulum bitmeden pencere kapatılamaz.]")));
        }
        let margin = if self.page == Page::Welcome { 0 } else { 49 };
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(margin, 0))).show(ctx, |ui| {
            if self.page == Page::Welcome { return self.welcome(ui); }
            self.header(ui);
            if std::env::consts::ARCH != "x86_64" {
                ui.label(text(t("Bu işlemci mimarisinde yalnızca temel paketler kurulabilir."), "body", 12.0, PINK));
            }
            egui::ScrollArea::vertical().id_salt("page").auto_shrink(false).show(ui, |ui| match self.page {
                Page::Install => self.install_page(ui),
                Page::Logs => { ui.add_space(20.0); self.log_box(ui); }
                Page::Settings => self.settings(ui),
                _ => self.faq(ui),
            });
        });

        if let Some((start, script)) = self.countdown.clone() {
            // Yanlış tıklamaya karşı: kurulum birkaç saniye sonra başlar, o sırada vazgeçilebilir.
            let fraction = start.elapsed().as_secs_f32() / 4.0;
            if fraction >= 1.0 {
                self.countdown = None;
                self.progress = None;
                self.install(ctx.clone(), script);
            } else {
                egui::Modal::new("countdown".into()).show(ctx, |ui| {
                    ui.set_width(360.0);
                    ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new().color(RED));
                        ui.label(text(t("Kurulum hazırlanıyor..."), "head", 16.0, Color32::WHITE));
                    });
                    ui.add(egui::ProgressBar::new(fraction).fill(RED));
                    if ui.button(t("Vazgeç")).clicked() { self.countdown = None; }
                });
                ctx.request_repaint();
            }
            return;
        }
        let Some(packages) = self.confirm.clone() else { return };
        let Some(plan) = &self.plan else { return };
        let script = i18n::script(plan.script(&packages));
        let debian = matches!(plan.id, "ubuntu" | "debian");
        egui::Modal::new("confirm".into()).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.label(text(t("Kurulum başlasın mı?"), "head", 18.0, Color32::WHITE));
            ui.label(format!("{} {}", packages.len(), t("paket yönetici yetkisiyle, ek soru sorulmadan kurulacak.")));
            if debian {
                ui.label(t("Onaylarsan Steam lisans sözleşmesini de kabul etmiş olursun."));
                ui.hyperlink_to(t("Steam lisans sözleşmesi"), "https://store.steampowered.com/subscriber_agreement/");
            }
            ui.collapsing(t("Komutları göster"), |ui| {
                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| ui.monospace(&script));
            });
            ui.horizontal(|ui| {
                if ui.button(t("Kur")).clicked() { self.confirm = None; self.countdown = Some((std::time::Instant::now(), script.clone())); }
                if ui.button(t("Vazgeç")).clicked() { self.confirm = None; }
            });
        });
    }
}

fn sandboxed() -> bool { std::path::Path::new("/.flatpak-info").exists() }

fn main() -> eframe::Result {
    let saved = settings_path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    let get = |key: &str| saved.lines().find_map(|l| l.strip_prefix(key)?.parse::<usize>().ok()).unwrap_or(0);
    let (language, skip_welcome) = (get("lang=").min(2), get("skip=") == 1);
    let os = std::fs::read_to_string(if sandboxed() { "/run/host/os-release" } else { "/etc/os-release" }).unwrap_or_default();
    let system = os.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")).unwrap_or("").trim_matches('"').to_string();
    let plan = distro::detect(&os).map(|p| p.for_arch(std::env::consts::ARCH));
    let distro_id = os.lines().find_map(|l| l.strip_prefix("ID=")).unwrap_or("").trim_matches('"').to_string();
    let mut selected: Vec<_> = plan.iter().flat_map(|p| p.pkgs.split(' ')).map(|p| (p, true)).collect();
    // Ek seçenekler işaretsiz gelir.
    if let Some(plan) = plan.as_ref().filter(|_| std::env::consts::ARCH == "x86_64") {
        selected.extend(distro::NORMALS.iter().filter(|n| plan.has_normal(n.1)).map(|n| (n.0, false)));
        selected.extend(distro::FLATPAKS.iter().map(|f| (f.0, false)));
    }
    let icon = eframe::icon_data::from_png_bytes(LOGO).expect("logo.png geçerli");
    let size = [icon.width as usize, icon.height as usize];
    let image = egui::ColorImage::from_rgba_unmultiplied(size, &icon.rgba);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1176.0, 784.0]).with_min_inner_size([980.0, 660.0])
            .with_app_id("linuxtor").with_icon(icon),
        ..Default::default()
    };
    eframe::run_native("Linuxtor", options, Box::new(move |cc| {
        let mut fonts = egui::FontDefinitions::default();
        for (name, data) in [("head", &include_bytes!("../assets/head.ttf")[..]), ("body", &include_bytes!("../assets/body.ttf")[..]), ("semi", &include_bytes!("../assets/semi.ttf")[..])] {
            fonts.font_data.insert(name.into(), egui::FontData::from_static(data).into());
            let mut family = vec![name.to_string()];
            family.extend(fonts.families[&egui::FontFamily::Proportional].clone());
            fonts.families.insert(egui::FontFamily::Name(name.into()), family);
        }
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "body".into());
        egui_extras::install_image_loaders(&cc.egui_ctx);
        cc.egui_ctx.set_fonts(fonts);
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let logo = cc.egui_ctx.load_texture("logo", image, egui::TextureOptions::LINEAR);
        Ok(Box::new(App { distro_id, plan, system, selected, page: if skip_welcome { Page::Install } else { Page::Welcome }, language, skip_welcome, filter: None, progress: None, confirm: None, countdown: None, log: String::new(), output: None, logo }))
    }))
}
