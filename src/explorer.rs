use eframe::egui;
use std::{fs, io, path::{Path, PathBuf}};

struct Item { path: PathBuf, name: String, dir: bool, size: u64 }

pub struct Explorer {
    dir: PathBuf, address: String, items: Vec<Item>, back: Vec<PathBuf>,
    selected: Option<PathBuf>, clip: Option<(PathBuf, bool)>,
    name: String, search: String, message: String,
}

enum Act { Go(PathBuf), Back, Open(PathBuf), Copy, Cut, Paste, Delete, Rename, NewFolder, Refresh }

fn copy_all(from: &Path, to: &Path) -> io::Result<()> {
    if from.is_dir() {
        fs::create_dir(to)?;
        for e in fs::read_dir(from)? {
            let e = e?;
            if !e.file_type()?.is_symlink() { copy_all(&e.path(), &to.join(e.file_name()))?; }
        }
    } else {
        fs::copy(from, to)?;
    }
    Ok(())
}

fn free_name(dir: &Path, src: &Path) -> PathBuf {
    let name = src.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut to = dir.join(&name);
    let mut n = 2;
    while to.exists() {
        to = dir.join(match name.rsplit_once('.') {
            Some((s, x)) if src.is_file() && !s.is_empty() => format!("{s} ({n}).{x}"),
            _ => format!("{name} ({n})"),
        });
        n += 1;
    }
    to
}

impl Explorer {
    pub fn new() -> Self {
        let dir = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(|| "/".into());
        let mut s = Self { dir: dir.clone(), address: String::new(), items: vec![], back: vec![], selected: None, clip: None, name: String::new(), search: String::new(), message: String::new() };
        s.load(dir);
        s
    }
    fn load(&mut self, dir: PathBuf) -> bool {
        match fs::read_dir(&dir) {
            Ok(list) => {
                self.items = list.flatten().map(|e| {
                    let path = e.path();
                    let m = fs::metadata(&path).ok();
                    Item { name: e.file_name().to_string_lossy().into_owned(), dir: path.is_dir(), size: m.map_or(0, |m| m.len()), path }
                }).collect();
                self.items.sort_by_key(|i| (!i.dir, i.name.to_lowercase()));
                self.address = dir.display().to_string();
                self.dir = dir;
                self.selected = None;
                true
            }
            Err(e) => { self.message = format!("Не открыть: {e}"); false }
        }
    }
    fn act(&mut self, a: Act) {
        self.message.clear();
        let result: Result<(), String> = match a {
            Act::Go(p) => { let old = self.dir.clone(); if self.load(p) { self.back.push(old); self.search.clear(); } return; }
            Act::Back => { if let Some(p) = self.back.pop() { self.load(p); } return; }
            Act::Open(p) => open::that(p).map_err(|e| e.to_string()),
            Act::Copy => { self.clip = self.selected.clone().map(|p| (p, false)); return; }
            Act::Cut => { self.clip = self.selected.clone().map(|p| (p, true)); return; }
            Act::Refresh => Ok(()),
            Act::Paste => match self.clip.clone() {
                None => return,
                Some((src, _)) if self.dir.starts_with(&src) => Err("Нельзя вставить папку в саму себя".into()),
                Some((src, true)) if src.parent() == Some(self.dir.as_path()) => Ok(()),
                Some((src, cut)) => {
                    let to = free_name(&self.dir, &src);
                    let r = if cut && fs::rename(&src, &to).is_ok() {
                        Ok(())
                    } else {
                        copy_all(&src, &to).map_err(|e| e.to_string()).and_then(|_| if cut { trash::delete(&src).map_err(|e| e.to_string()) } else { Ok(()) })
                    };
                    if cut && r.is_ok() { self.clip = None; }
                    r
                }
            },
            Act::Delete => match &self.selected { Some(p) => trash::delete(p).map_err(|e| e.to_string()), None => return },
            Act::Rename | Act::NewFolder if self.name.trim().is_empty() || self.name.contains(['/', '\\']) => Err("Введите имя в поле «Имя»".into()),
            Act::NewFolder => fs::create_dir(self.dir.join(self.name.trim())).map_err(|e| e.to_string()),
            Act::Rename => match &self.selected {
                Some(p) => {
                    let to = self.dir.join(self.name.trim());
                    if to.exists() { Err("Такое имя уже есть".into()) } else { fs::rename(p, to).map_err(|e| e.to_string()) }
                }
                None => return,
            },
        };
        self.load(self.dir.clone());
        if let Err(e) = result { self.message = e; }
    }
}

impl eframe::App for Explorer {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let mut act = None;
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("⬅").clicked() { act = Some(Act::Back); }
                if ui.button("⬆").clicked() { act = self.dir.parent().map(|p| Act::Go(p.into())); }
                if ui.button("⟳").clicked() { act = Some(Act::Refresh); }
                let r = ui.add(egui::TextEdit::singleline(&mut self.address).desired_width(ui.available_width() - 210.0));
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { act = Some(Act::Go(self.address.clone().into())); }
                ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("🔍 Поиск в папке"));
            });
            ui.horizontal(|ui| {
                for (t, a) in [("Копировать", Act::Copy), ("Вырезать", Act::Cut), ("Вставить", Act::Paste), ("В корзину", Act::Delete)] {
                    if ui.button(t).clicked() { act = Some(a); }
                }
                ui.separator();
                ui.add(egui::TextEdit::singleline(&mut self.name).hint_text("Имя").desired_width(150.0));
                if ui.button("Новая папка").clicked() { act = Some(Act::NewFolder); }
                if ui.button("Переименовать").clicked() { act = Some(Act::Rename); }
            });
        });
        egui::SidePanel::left("side").show(ctx, |ui| {
            if let Some(home) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
                for (t, f) in [("Домой", ""), ("Рабочий стол", "Desktop"), ("Документы", "Documents"), ("Загрузки", "Downloads"), ("Изображения", "Pictures")] {
                    if ui.button(t).clicked() { act = Some(Act::Go(home.join(f))); }
                }
            }
            ui.separator();
            for c in 'A'..='Z' {
                let d = format!("{c}:\\");
                if Path::new(&d).exists() && ui.button(format!("💾 {c}:")).clicked() { act = Some(Act::Go(d.into())); }
            }
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.label(format!("Объектов: {}   {}", self.items.len(), self.message));
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let q = self.search.to_lowercase();
            let shown: Vec<&Item> = self.items.iter().filter(|i| i.name.to_lowercase().contains(&q)).collect();
            egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, 28.0, shown.len(), |ui, range| {
                for i in &shown[range] {
                    let size = if i.dir { String::new() } else { format!("   —   {} КБ", i.size.div_ceil(1024)) };
                    let text = format!("{}  {}{size}", if i.dir { "📁" } else { "📄" }, i.name);
                    let r = ui.add_sized([ui.available_width(), 24.0], egui::SelectableLabel::new(self.selected.as_ref() == Some(&i.path), text));
                    if r.clicked() { self.selected = Some(i.path.clone()); self.name = i.name.clone(); }
                    if r.double_clicked() { act = Some(if i.dir { Act::Go(i.path.clone()) } else { Act::Open(i.path.clone()) }); }
                }
            });
        });
        if let Some(a) = act { self.act(a); }
    }
}
