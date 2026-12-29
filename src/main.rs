#![cfg_attr(windows, windows_subsystem = "windows")]
mod calc;
mod explorer;
mod paint;

use eframe::egui::{self, Color32, RichText};

const AMBER: Color32 = Color32::from_rgb(255, 184, 0);

#[derive(Default)]
struct App {
    accepted: bool,
}

fn button(ui: &mut egui::Ui, text: &str, fill: Color32, fg: Color32) -> bool {
    let b = egui::Button::new(RichText::new(text).size(16.0).color(fg))
        .fill(fill)
        .rounding(egui::Rounding::same(10.0))
        .min_size(egui::vec2(150.0, 42.0));
    ui.add(b).clicked()
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let close = || ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            close();
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(24.0);
                if self.accepted {
                    ui.label(RichText::new("Rust Demo").size(32.0).strong().color(AMBER));
                    ui.add_space(20.0);
                    for (name, arg) in [("📁  Проводник", "explorer"), ("🎨  Paint", "paint"), ("🖩  Калькулятор", "calc")] {
                        if button(ui, name, Color32::from_gray(55), Color32::WHITE) {
                            // каждое приложение запускается отдельным процессом
                            let r = std::env::current_exe().and_then(|e| std::process::Command::new(e).arg(arg).spawn());
                            if let Err(e) = r {
                                eprintln!("{e}");
                            }
                        }
                        ui.add_space(6.0);
                    }
                    return;
                }
                ui.label(RichText::new("⚠").size(64.0).color(AMBER));
                ui.label(RichText::new("Важное предупреждение").size(24.0).strong());
                ui.add_space(12.0);
                ui.label(RichText::new(
                    "Это демонстрационная версия программы.\n\
                     Она может содержать ошибки.\n\
                     Перед продолжением сохраните свою работу.",
                ).size(15.0));
                ui.add_space(28.0);
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 312.0).max(0.0) / 2.0);
                    if button(ui, "Отмена", Color32::from_gray(60), Color32::WHITE) {
                        close();
                    }
                    ui.add_space(4.0);
                    if button(ui, "Дальше", AMBER, Color32::BLACK) {
                        self.accepted = true;
                    }
                });
            });
        });
    }
}

fn run<A: eframe::App + 'static>(title: &str, size: [f32; 2], app: A) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(size),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(title, options, Box::new(|cc| {
        let mut v = egui::Visuals::dark();
        v.selection.bg_fill = Color32::from_rgb(130, 90, 0);
        cc.egui_ctx.set_visuals(v);
        cc.egui_ctx.style_mut(|s| s.spacing.button_padding = egui::vec2(10.0, 6.0));
        Ok(Box::new(app))
    }))
}

fn main() -> eframe::Result {
    match std::env::args().nth(1).as_deref() {
        Some("explorer") => run("Проводник (Rust)", [950.0, 620.0], explorer::Explorer::new()),
        Some("paint") => run("Paint (Rust)", [1000.0, 720.0], paint::Paint::new()),
        Some("calc") => run("Калькулятор (Rust)", [320.0, 440.0], calc::Calc::default()),
        _ => run("Rust Demo", [460.0, 340.0], App::default()),
    }
}
