use eframe::egui::{self, pos2, Color32, Pos2, Rect};
use image::{Rgba, RgbaImage};

#[derive(Clone, Copy, PartialEq)]
enum Tool { Brush, Eraser, Line, Rect, Ellipse, Fill }

pub struct Paint {
    img: RgbaImage, undo: Vec<RgbaImage>, redo: Vec<RgbaImage>,
    tool: Tool, color: Color32, size: i32,
    start: Option<Pos2>, last: Pos2, tex: Option<egui::TextureHandle>, dirty: bool, message: String,
}

fn line(img: &mut RgbaImage, a: Pos2, b: Pos2, size: i32, c: Rgba<u8>) {
    let steps = a.distance(b).ceil().max(1.0) as i32;
    let r = size as f32 / 2.0;
    let k = r.ceil() as i32;
    for s in 0..=steps {
        let p = a.lerp(b, s as f32 / steps as f32);
        for y in -k..=k {
            for x in -k..=k {
                let (px, py) = (p.x as i32 + x, p.y as i32 + y);
                if ((x * x + y * y) as f32) <= r * r && px >= 0 && py >= 0 && (px as u32) < img.width() && (py as u32) < img.height() {
                    img.put_pixel(px as u32, py as u32, c);
                }
            }
        }
    }
}

fn shape(img: &mut RgbaImage, t: Tool, a: Pos2, b: Pos2, size: i32, c: Rgba<u8>) {
    match t {
        Tool::Rect => {
            for (p, q) in [(a, pos2(b.x, a.y)), (pos2(b.x, a.y), b), (b, pos2(a.x, b.y)), (pos2(a.x, b.y), a)] { line(img, p, q, size, c); }
        }
        Tool::Ellipse => {
            let mid = a.lerp(b, 0.5);
            let r = (b - a) / 2.0;
            let at = |i: i32| { let t = i as f32 / 120.0 * std::f32::consts::TAU; pos2(mid.x + r.x * t.cos(), mid.y + r.y * t.sin()) };
            for i in 0..120 { line(img, at(i), at(i + 1), size, c); }
        }
        _ => line(img, a, b, size, c),
    }
}

fn fill(img: &mut RgbaImage, p: Pos2, c: Rgba<u8>) {
    let (w, h) = img.dimensions();
    if p.x < 0.0 || p.y < 0.0 || p.x as u32 >= w || p.y as u32 >= h { return; }
    let old = *img.get_pixel(p.x as u32, p.y as u32);
    if old == c { return; }
    let mut stack = vec![(p.x as u32, p.y as u32)];
    while let Some((x, y)) = stack.pop() {
        if *img.get_pixel(x, y) != old { continue; }
        img.put_pixel(x, y, c);
        if x > 0 { stack.push((x - 1, y)); }
        if y > 0 { stack.push((x, y - 1)); }
        if x + 1 < w { stack.push((x + 1, y)); }
        if y + 1 < h { stack.push((x, y + 1)); }
    }
}

impl Paint {
    pub fn new() -> Self {
        Self { img: RgbaImage::from_pixel(900, 600, Rgba([255; 4])), undo: vec![], redo: vec![], tool: Tool::Brush, color: Color32::BLACK, size: 6, start: None, last: Pos2::ZERO, tex: None, dirty: true, message: String::new() }
    }
    fn snapshot(&mut self) {
        self.undo.push(self.img.clone());
        if self.undo.len() > 20 { self.undo.remove(0); }
        self.redo.clear();
    }
    fn history(&mut self, back: bool) {
        let (from, to) = if back { (&mut self.undo, &mut self.redo) } else { (&mut self.redo, &mut self.undo) };
        if let Some(prev) = from.pop() {
            to.push(std::mem::replace(&mut self.img, prev));
            self.dirty = true;
        }
    }
}

impl eframe::App for Paint {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Z)) { self.history(true); }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Y)) { self.history(false); }
        egui::TopBottomPanel::top("tools").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Открыть").clicked() {
                    if let Some(p) = rfd::FileDialog::new().add_filter("Картинки", &["png", "jpg", "jpeg", "bmp"]).pick_file() {
                        match image::open(p) {
                            Ok(mut i) => {
                                if i.width() > 4096 || i.height() > 4096 { i = i.thumbnail(4096, 4096); self.message = "Картинка уменьшена до 4096 px".into(); }
                                self.snapshot(); self.img = i.to_rgba8(); self.dirty = true;
                            }
                            Err(e) => self.message = e.to_string(),
                        }
                    }
                }
                if ui.button("Сохранить PNG").clicked() {
                    if let Some(p) = rfd::FileDialog::new().add_filter("PNG", &["png"]).set_file_name("рисунок.png").save_file() {
                        self.message = match self.img.save(p) { Ok(_) => "Сохранено".into(), Err(e) => e.to_string() };
                    }
                }
                if ui.button("Новый").clicked() { self.snapshot(); self.img = RgbaImage::from_pixel(900, 600, Rgba([255; 4])); self.dirty = true; }
                if ui.button("↶").clicked() { self.history(true); }
                if ui.button("↷").clicked() { self.history(false); }
                ui.separator();
                for (t, n) in [(Tool::Brush, "Кисть"), (Tool::Eraser, "Ластик"), (Tool::Line, "Линия"), (Tool::Rect, "Прямоугольник"), (Tool::Ellipse, "Эллипс"), (Tool::Fill, "Заливка")] {
                    ui.selectable_value(&mut self.tool, t, n);
                }
                ui.color_edit_button_srgba(&mut self.color);
                ui.add(egui::Slider::new(&mut self.size, 1..=60).text("Размер"));
                ui.label(&self.message);
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::both().drag_to_scroll(false).show(ui, |ui| {
                let dim = egui::vec2(self.img.width() as f32, self.img.height() as f32);
                let (resp, painter) = ui.allocate_painter(dim, egui::Sense::click_and_drag());
                let c = if self.tool == Tool::Eraser { Rgba([255; 4]) } else { Rgba([self.color.r(), self.color.g(), self.color.b(), 255]) };
                let pos = resp.interact_pointer_pos().map(|p| (p - resp.rect.min).to_pos2());
                let free = matches!(self.tool, Tool::Brush | Tool::Eraser);
                if resp.drag_started() || resp.clicked() {
                    let origin = ctx.input(|i| i.pointer.press_origin()).map(|p| (p - resp.rect.min).to_pos2());
                    if let Some(p) = origin.or(pos) {
                        self.snapshot();
                        if self.tool == Tool::Fill { fill(&mut self.img, p, c); } else {
                            self.start = Some(p); self.last = p;
                            if free { line(&mut self.img, p, p, self.size, c); }
                        }
                        self.dirty = true;
                    }
                }
                let mut preview = None;
                if let (Some(a), Some(p)) = (self.start, pos) {
                    if free { line(&mut self.img, self.last, p, self.size, c); self.dirty = true; }
                    else if resp.drag_stopped() { shape(&mut self.img, self.tool, a, p, self.size, c); self.dirty = true; }
                    else { let mut copy = self.img.clone(); shape(&mut copy, self.tool, a, p, self.size, c); preview = Some(copy); }
                    self.last = p;
                }
                if resp.drag_stopped() || resp.clicked() { self.start = None; }
                if self.dirty || preview.is_some() {
                    let src = preview.as_ref().unwrap_or(&self.img);
                    let data = egui::ColorImage::from_rgba_unmultiplied([src.width() as usize, src.height() as usize], src.as_raw());
                    match &mut self.tex {
                        Some(t) => t.set(data, egui::TextureOptions::NEAREST),
                        None => self.tex = Some(ctx.load_texture("canvas", data, egui::TextureOptions::NEAREST)),
                    }
                    self.dirty = preview.is_some();
                }
                if let Some(t) = &self.tex {
                    painter.image(t.id(), resp.rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                }
            });
        });
    }
}
