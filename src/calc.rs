use eframe::egui::{self, Key, RichText};

#[derive(Default)]
pub struct Calc {
    text: String,
    acc: Option<f64>,
    op: char,
    fresh: bool,
}

impl Calc {
    fn value(&self) -> f64 {
        self.text.parse().unwrap_or(0.0)
    }
    fn set(&mut self, v: f64) {
        self.text = if v.is_finite() { format!("{}", (v * 1e12).round() / 1e12) } else { "Ошибка".into() };
        self.fresh = true;
    }
    fn result(&self) -> f64 {
        let (a, b) = (self.acc.unwrap_or(0.0), self.value());
        match self.op {
            '+' => a + b,
            '−' => a - b,
            '×' => a * b,
            '÷' => a / b,
            _ => b,
        }
    }
    fn press(&mut self, k: &str) {
        if self.text == "Ошибка" {
            *self = Self::default();
        }
        match k {
            "C" => *self = Self::default(),
            "⌫" => { if !self.fresh { self.text.pop(); } }
            "±" => { let v = -self.value(); self.set(v); self.fresh = false; }
            "%" => { let v = self.value() / 100.0 * if matches!(self.op, '+' | '−') { self.acc.unwrap_or(1.0) } else { 1.0 }; self.set(v); self.fresh = false; }
            "√" => { let v = self.value().sqrt(); self.set(v); }
            "x²" => { let v = self.value().powi(2); self.set(v); }
            "+" | "−" | "×" | "÷" => {
                if self.acc.is_none() || !self.fresh {
                    let v = if self.acc.is_some() { self.result() } else { self.value() };
                    self.set(v);
                    self.acc = Some(v);
                }
                self.op = k.chars().next().unwrap_or('+');
                self.fresh = true;
            }
            "=" => { if self.acc.is_some() { let v = self.result(); self.set(v); self.acc = None; } }
            _ => {
                if self.fresh { self.text.clear(); self.fresh = false; }
                if k == "." {
                    if self.text.is_empty() { self.text.push('0'); }
                    if self.text.contains('.') { return; }
                }
                if self.text == "0" && k != "." { self.text.clear(); }
                if self.text.len() < 16 { self.text.push_str(k); }
            }
        }
    }
}

impl eframe::App for Calc {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        for e in ctx.input(|i| i.events.clone()) {
            match e {
                egui::Event::Text(t) => for c in t.chars() {
                    match c {
                        '0'..='9' => self.press(&c.to_string()),
                        '.' | ',' => self.press("."),
                        '+' => self.press("+"),
                        '-' => self.press("−"),
                        '*' => self.press("×"),
                        '/' => self.press("÷"),
                        '=' => self.press("="),
                        '%' => self.press("%"),
                        _ => {}
                    }
                },
                egui::Event::Key { key, pressed: true, .. } => match key {
                    Key::Enter => self.press("="),
                    Key::Backspace => self.press("⌫"),
                    Key::Escape => self.press("C"),
                    _ => {}
                },
                _ => {}
            }
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            let shown = if self.text.is_empty() { "0" } else { &self.text };
            ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                ui.label(self.acc.map_or(" ".into(), |a| format!("{a} {}", self.op)));
                ui.label(RichText::new(shown).size(38.0).strong());
            });
            let size = egui::vec2((ui.available_width() - 24.0) / 4.0, (ui.available_height() - 30.0) / 6.0);
            for row in [["%", "C", "⌫", "÷"], ["√", "x²", "±", "×"], ["7", "8", "9", "−"], ["4", "5", "6", "+"], ["1", "2", "3", "="]] {
                ui.horizontal(|ui| for k in row {
                    if ui.add_sized(size, egui::Button::new(RichText::new(k).size(20.0))).clicked() { self.press(k); }
                });
            }
            ui.horizontal(|ui| for k in ["0", "."] {
                if ui.add_sized(size, egui::Button::new(RichText::new(k).size(20.0))).clicked() { self.press(k); }
            });
        });
    }
}
