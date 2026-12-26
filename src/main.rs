mod distro;
mod icons;
use eframe::egui::{self, Color32, RichText, vec2};
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, channel};

const LOGO: &[u8] = include_bytes!("../assets/logo.png");
const BG: Color32 = Color32::from_rgb(0x2a, 0x2d, 0x33);
const SIDE: Color32 = Color32::from_rgb(0x21, 0x23, 0x28);
const BOX: Color32 = Color32::from_rgb(0x19, 0x1b, 0x1f);
const RED: Color32 = Color32::from_rgb(0xf5, 0x0a, 0x0a);
const GREEN: Color32 = Color32::from_rgb(0x08, 0xf0, 0x78);

fn text(s: &str, size: f32) -> RichText { RichText::new(s).size(size).color(Color32::WHITE) }
fn bold(s: &str, size: f32) -> RichText { text(s, size).family(egui::FontFamily::Name("bold".into())) }
fn card(radius: u8) -> egui::Frame { egui::Frame::new().fill(SIDE).corner_radius(radius).inner_margin(16) }

const SITE: &str = "https://linuxtor.vercel.app";
const GITHUB: &str = "https://github.com/Viastos";

struct App {
    distro_id: String,
    plan: Option<distro::Plan>,
    system: String,
    selected: Vec<(&'static str, bool)>,
    faq: bool,
    confirm: Option<Vec<&'static str>>,
    log: String,
    output: Option<Receiver<Result<String, String>>>,
    logo: egui::TextureHandle,
}

impl App {
    fn install(&mut self, ctx: egui::Context, script: String) {
        let (tx, rx) = channel();
        self.output = Some(rx);
        self.log = "Yönetici izni isteniyor...\n".into();
        std::thread::spawn(move || {
            let child = Command::new("pkexec").args(["bash", "-c", &format!("exec 2>&1\nset -e\n{script}")])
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
                Ok(s) if s.success() => "\nKurulum bitti.".into(),
                Ok(s) => format!("\nKurulum tamamlanamadı ({s}). Yukarıdaki logu kontrol et."),
                Err(e) => format!("\npkexec çalıştırılamadı: {e}. polkit kurulu olmalı."),
            }));
            ctx.request_repaint();
        });
    }

    fn page(&mut self, ui: &mut egui::Ui) {
        if self.faq {
            ui.label(bold("S.S.S", 36.0));
            for (q, a) in [
                ("Şifrem neden isteniyor?", "Paket kurmak yönetici yetkisi ister. Şifreyi sistemin kendi penceresi alır."),
                ("Sistemim güncellenir mi?", "Arch ve Void tabanlı sistemlerde kurulumdan önce tam güncelleme yapılır."),
                ("Kurulum yarıda kalırsa?", "Logdaki hatayı düzeltip yeniden başlat. Kurulu paketler atlanır."),
                ("NixOS'ta ne değişir?", "/etc/nixos/oyunkur.nix yazılır ve configuration.nix yedeklenir."),
            ] {
                ui.add_space(14.0);
                ui.label(bold(q, 17.0));
                ui.label(text(a, 14.0));
            }
            return;
        }
        let busy = self.output.is_some();
        let supported = self.plan.is_some();
        let mut chosen = None;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width() - 320.0);
                ui.label(bold("Tek Komut.", 38.0));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.label(bold("Tüm", 38.0));
                    ui.label(bold("Oyun", 38.0).color(RED));
                    ui.label(bold("Paketleri.", 38.0));
                });
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(bold("Linuxtor", 13.0).color(RED).italics());
                    ui.label(text(", ", 13.0));
                    ui.label(bold("CachyOS-Hello", 13.0).color(GREEN).italics());
                    ui.label(text("’dan yola çıkılarak yazıldı, oyun paketlerini daha kolay yüklemenize yarar.", 13.0).italics());
                });
                ui.add_space(36.0);
                ui.label(text("Paketleri direkt kurmak istersen aşağıdaki butona tıklayabilirsin.", 12.0));
                let button = egui::Button::new(bold("Tüm paketleri kur", 20.0)).fill(SIDE).corner_radius(24);
                if ui.add_enabled_ui(supported && !busy, |ui| ui.add_sized(vec2(384.0, 78.0), button)).inner.clicked() {
                    chosen = Some(self.selected.iter().filter(|p| p.1 || !p.0.ends_with("(Flatpak)")).map(|p| p.0).collect());
                }
            });
            ui.add_space(20.0);
            ui.vertical_centered(|ui| {
                ui.label(text("Algılanan dağıtım.", 12.0));
                card(80).show(ui, |ui| {
                    ui.set_min_size(vec2(268.0, 236.0));
                    ui.vertical_centered(|ui| {
                        if let Some(logo) = icons::logo(&self.distro_id).or_else(|| self.plan.as_ref().and_then(|p| icons::logo(p.id))) {
                            ui.add_space(30.0);
                            ui.add(egui::Image::new(logo).fit_to_exact_size(vec2(100.0, 100.0)));
                            ui.add_space(14.0);
                        } else {
                            ui.add_space(80.0);
                        }
                        ui.label(bold(self.plan.as_ref().map_or("Desteklenmiyor", |p| p.name), 24.0));
                        ui.label(text(&self.system, 13.0));
                    });
                });
            });
        });
        ui.add_space(14.0);
        ui.label(text("Seçerek kurmak istersen, kurduğumuz paketler.", 17.0));
        card(26).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            // Fare tekerleği bu alanın üzerindeyken listeyi yana kaydırır.
            let area = egui::Id::new("pkgs-area");
            let last: Option<egui::Rect> = ui.data(|d| d.get_temp(area));
            if last.is_some_and(|r| ui.rect_contains_pointer(r)) {
                ui.input_mut(|i| { i.smooth_scroll_delta.x += i.smooth_scroll_delta.y; i.smooth_scroll_delta.y = 0.0; });
            }
            let out = egui::ScrollArea::horizontal().id_salt("pkgs").max_height(170.0).show(ui, |ui| {
                // Görünür alanın dışındaki başlıklar harf harf alt satıra inmesin.
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                ui.horizontal_top(|ui| {
                    for (index, title) in icons::CATEGORIES.iter().enumerate() {
                        let mut group: Vec<_> = self.selected.iter_mut().filter(|p| icons::category(p.0) == index).collect();
                        if group.is_empty() { continue; }
                        ui.vertical(|ui| {
                            ui.label(bold(title, 13.0).color(GREEN));
                            ui.horizontal_top(|ui| {
                                for column in group.chunks_mut(4) {
                                    ui.vertical(|ui| {
                                        ui.set_width(180.0);
                                        for (name, on) in column.iter_mut().map(|p| (p.0, &mut p.1)) {
                                            ui.horizontal(|ui| {
                                                ui.set_height(28.0);
                                                ui.checkbox(on, "");
                                                if let Some(logo) = icons::logo(name) {
                                                    ui.add(egui::Image::new(logo).fit_to_exact_size(vec2(24.0, 24.0)));
                                                } else {
                                                    let (r, _) = ui.allocate_exact_size(vec2(24.0, 24.0), egui::Sense::hover());
                                                    ui.painter().rect_filled(r, 6.0, BG);
                                                    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, name[..1].to_uppercase(), egui::FontId::proportional(13.0), Color32::WHITE);
                                                }
                                                ui.add(egui::Label::new(name).truncate()).on_hover_text(name);
                                            });
                                        }
                                    });
                                }
                            });
                        });
                        ui.add_space(22.0);
                    }
                });
                ui.add_space(10.0);
            });
            ui.data_mut(|d| d.insert_temp(area, out.inner_rect));
            let picked: Vec<_> = self.selected.iter().filter(|p| p.1).map(|p| p.0).collect();
            ui.horizontal(|ui| {
                if ui.button("Tümünü seç").clicked() { self.selected.iter_mut().filter(|p| !p.0.ends_with("(Flatpak)")).for_each(|p| p.1 = true); }
                if ui.button("Temizle").clicked() { self.selected.iter_mut().for_each(|p| p.1 = false); }
                let label = format!("Seçilenleri kur ({})", picked.len());
                if ui.add_enabled(!picked.is_empty() && !busy, egui::Button::new(label).fill(RED)).clicked() {
                    chosen = Some(picked);
                }
            });
        });
        ui.add_space(18.0);
        ui.label(text("Biz kurarken logları takip et.", 17.0));
        card(36).fill(BOX).show(ui, |ui| {
            ui.set_min_width(ui.available_width() - 180.0);
            ui.set_max_width(ui.available_width() - 180.0);
            egui::ScrollArea::vertical().id_salt("log").max_height(100.0).min_scrolled_height(100.0)
                .auto_shrink(false).stick_to_bottom(true)
                .show(ui, |ui| ui.label(RichText::new(&self.log).monospace().size(12.0)));
        });
        if chosen.is_some() { self.confirm = chosen; }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let mut done = false;
        if let Some(rx) = &self.output {
            for message in rx.try_iter() {
                match message {
                    Ok(line) => self.log.push_str(&line),
                    Err(end) => { self.log.push_str(&end); done = true; }
                }
            }
        }
        if done { self.output = None; }
        // Kurulum sürerken kapatmak paket yöneticisini yarıda kesebilir.
        if self.output.is_some() && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.log.push_str("\n[Kurulum bitmeden pencere kapatılamaz.]\n");
        }
        egui::SidePanel::left("side").exact_width(163.0).resizable(false)
            .frame(egui::Frame::new().fill(SIDE).inner_margin(10)).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Image::new(&self.logo).max_height(32.0));
                    ui.label(text("Linuxtor", 17.0));
                });
                ui.add_space(24.0);
                for (label, faq) in [("Paket Kur", false), ("S.S.S", true)] {
                    let fill = if self.faq == faq { Color32::from_rgb(0x34, 0x37, 0x3e) } else { BOX };
                    let button = egui::Button::new(text(label, 16.0)).fill(fill).corner_radius(10);
                    if ui.add_sized(vec2(143.0, 34.0), button).clicked() { self.faq = faq; }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.label(text("Linuxtor", 23.0).color(Color32::LIGHT_GRAY));
                    ui.add(egui::Image::new(&self.logo).max_height(115.0));
                });
            });
        egui::TopBottomPanel::bottom("footer").exact_height(40.0)
            .frame(egui::Frame::new().fill(SIDE).inner_margin(egui::Margin::symmetric(38, 10))).show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(text("cosmay tarafından geliştirildi", 12.0).color(Color32::GRAY));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        for (key, label, url) in [("github", "GitHub", GITHUB), ("web", "linuxtor.vercel.app", SITE)] {
                            ui.hyperlink_to(text(label, 12.0), url);
                            if let Some(logo) = icons::logo(key) {
                                ui.add(egui::Image::new(logo).fit_to_exact_size(vec2(15.0, 15.0)));
                            }
                            ui.add_space(14.0);
                        }
                    });
                });
            });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin { left: 38, right: 38, top: 40, bottom: 20 }))
            .show(ctx, |ui| { egui::ScrollArea::vertical().show(ui, |ui| self.page(ui)); });

        let Some(packages) = self.confirm.clone() else { return };
        let Some(plan) = &self.plan else { return };
        let script = plan.script(&packages);
        let debian = matches!(plan.id, "ubuntu" | "debian");
        egui::Modal::new("confirm".into()).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.label(bold("Kurulum başlasın mı?", 18.0));
            ui.label(format!("{} paket yönetici yetkisiyle, ek soru sorulmadan kurulacak.", packages.len()));
            if debian {
                ui.label("Onaylarsan Steam lisans sözleşmesini de kabul etmiş olursun.");
                ui.hyperlink_to("Steam lisans sözleşmesi", "https://store.steampowered.com/subscriber_agreement/");
            }
            ui.collapsing("Komutları göster", |ui| {
                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| ui.monospace(&script));
            });
            ui.horizontal(|ui| {
                if ui.button("Kur").clicked() { self.confirm = None; self.install(ctx.clone(), script.clone()); }
                if ui.button("Vazgeç").clicked() { self.confirm = None; }
            });
        });
    }
}

fn main() -> eframe::Result {
    let os = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let system = os.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")).unwrap_or("").trim_matches('"').to_string();
    let plan = distro::detect(&os);
    let distro_id = os.lines().find_map(|l| l.strip_prefix("ID=")).unwrap_or("").trim_matches('"').to_string();
    let mut selected: Vec<_> = plan.iter().flat_map(|p| p.pkgs.split(' ')).map(|p| (p, true)).collect();
    // Ek seçenekler işaretsiz gelir.
    if plan.is_some() { selected.extend(distro::FLATPAKS.iter().map(|f| (f.0, false))); }
    let icon = eframe::icon_data::from_png_bytes(LOGO).expect("logo.png geçerli");
    let size = [icon.width as usize, icon.height as usize];
    let image = egui::ColorImage::from_rgba_unmultiplied(size, &icon.rgba);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1024.0, 683.0]).with_min_inner_size([900.0, 560.0])
            .with_app_id("linuxtor").with_icon(icon),
        ..Default::default()
    };
    eframe::run_native("Linuxtor", options, Box::new(move |cc| {
        let mut fonts = egui::FontDefinitions::default();
        for (name, data) in [("medium", &include_bytes!("../assets/Montserrat-Medium.ttf")[..]), ("bold", &include_bytes!("../assets/Montserrat-Bold.ttf")[..])] {
            fonts.font_data.insert(name.into(), egui::FontData::from_static(data).into());
        }
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "medium".into());
        let mut family = vec!["bold".to_string()];
        family.extend(fonts.families[&egui::FontFamily::Proportional].clone());
        fonts.families.insert(egui::FontFamily::Name("bold".into()), family);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        cc.egui_ctx.set_fonts(fonts);
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let logo = cc.egui_ctx.load_texture("logo", image, egui::TextureOptions::LINEAR);
        Ok(Box::new(App { distro_id, plan, system, selected, faq: false, confirm: None, log: String::new(), output: None, logo }))
    }))
}
