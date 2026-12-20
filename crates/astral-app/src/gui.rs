use crate::{chain::instantiate, console::*};
use astral_plugin_host::{
    PluginInfo,
    preset::*,
    scan::{Settings, default_paths, inspect, normalize},
};
use eframe::egui::{self, *};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

const BG: Color32 = Color32::from_gray(18);
const PANEL: Color32 = Color32::from_gray(22);
const ACTIVE: Color32 = Color32::from_gray(30);
const LINE: Color32 = Color32::from_gray(42);
const SUB: Color32 = Color32::from_gray(154);
const RED: Color32 = Color32::from_rgb(209, 100, 100);

pub fn run() -> Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_inner_size([1160., 740.]),
        ..Default::default()
    };
    eframe::run_native(
        "AstralAudio",
        options,
        Box::new(|cc| {
            cc.egui_ctx.style_mut(|s| {
                s.spacing.item_spacing = vec2(8., 8.);
                s.spacing.button_padding = vec2(8., 4.);
                s.spacing.window_margin = Margin::same(12);
                let v = &mut s.visuals;
                *v = Visuals::dark();
                v.window_shadow = epaint::Shadow::NONE;
                v.popup_shadow = epaint::Shadow::NONE;
                v.window_corner_radius = 3.into();
                v.menu_corner_radius = 3.into();
                v.panel_fill = BG;
                v.window_fill = PANEL;
                v.extreme_bg_color = BG;
                v.faint_bg_color = PANEL;
                v.window_stroke = Stroke::new(1_f32, LINE);
                v.selection.bg_fill = LINE;
                v.selection.stroke = Stroke::new(1_f32, Color32::WHITE);
                v.override_text_color = Some(Color32::WHITE);
                v.slider_trailing_fill = true;
                v.handle_shape = style::HandleShape::Rect { aspect_ratio: 0.4 };
                let w = &mut v.widgets;
                for x in [
                    &mut w.noninteractive,
                    &mut w.inactive,
                    &mut w.hovered,
                    &mut w.active,
                    &mut w.open,
                ] {
                    x.bg_fill = ACTIVE;
                    x.weak_bg_fill = ACTIVE;
                    x.bg_stroke = Stroke::new(1_f32, LINE);
                    x.corner_radius = 2.into();
                    x.fg_stroke = Stroke::new(1_f32, SUB);
                    x.expansion = 0.;
                }
                w.noninteractive.bg_fill = PANEL;
                w.hovered.bg_stroke.color = SUB;
                w.active.fg_stroke.color = Color32::WHITE;
            });
            let settings = Settings::read()?;
            Ok(Box::new(Console {
                index: settings.scan(),
                settings,
                session: initial(),
                audio: Audio::default(),
                browser: true,
                query: String::new(),
                directory: String::new(),
                dialog: None,
                path: String::new(),
                message: "Drop a trusted session here or a chain on a channel".into(),
            }))
        }),
    )?;
    Ok(())
}

struct Console {
    session: SessionPreset,
    audio: Audio,
    settings: Settings,
    index: Vec<PluginInfo>,
    browser: bool,
    query: String,
    directory: String,
    dialog: Option<Dialog>,
    path: String,
    message: String,
}

#[derive(Clone, Copy)]
enum Dialog {
    Settings,
    Save(Option<usize>),
    Locate(usize, usize),
}
#[derive(Clone, Copy)]
enum Drag {
    Channel(usize),
    Plugin(usize),
    Slot(usize, usize),
    Send(usize),
}
enum Action {
    Drop(Drag, usize, usize),
    Edit(usize, usize),
    Remove(usize, usize),
    Tap(usize, usize),
    Disconnect(usize, usize),
    File(PathBuf, Option<usize>),
    Dialog(Dialog),
    Monitor,
    AddBus,
}

impl Console {
    fn apply(&mut self, action: Action) -> Result {
        let s = &mut self.session;
        match action {
            Action::Dialog(d) => {
                self.dialog = Some(d);
                self.path.clear();
            }
            Action::Monitor => {
                if let Some(l) = self.audio.live.take() {
                    l.stop()?;
                } else {
                    self.audio.start(s)?;
                }
            }
            Action::AddBus => {
                let id = s
                    .channels
                    .iter()
                    .map(|c| c.id)
                    .max()
                    .unwrap_or_default()
                    .checked_add(1)
                    .ok_or("No free channel ID")?;
                let number = s.channels.iter().filter(|c| c.role == Role::Group).count() + 1;
                s.channels
                    .push(channel(id, Role::Group, &format!("Bus {number}")));
                if let Some(stream) = self.audio.live.take() {
                    stream.stop()?;
                    self.audio.start(s)?;
                }
            }
            Action::File(path, target) => {
                if !path
                    .extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|ext| {
                        ["json", "astral"]
                            .iter()
                            .any(|x| ext.eq_ignore_ascii_case(x))
                    })
                {
                    return Err("Expected .json or .astral".into());
                }
                self.audio.load(s, target, &path, &self.index)?;
                self.message = if target.is_none() {
                    format!("Loaded {} • Monitoring off", path.display())
                } else {
                    format!("Loaded {}", path.display())
                };
            }
            Action::Drop(Drag::Channel(from), to, _) => {
                let c = s.channels.remove(from);
                s.channels.insert(to, c);
            }
            Action::Drop(Drag::Send(i), to, _) => {
                let dest = s.channels[to].id;
                s.channels[i].sends.push(send(dest));
                if let Err(e) = self.audio.route(s) {
                    s.channels[i].sends.pop();
                    return Err(e);
                }
            }
            Action::Tap(i, j) | Action::Disconnect(i, j) => {
                let old = s.channels[i].sends.clone();
                if matches!(action, Action::Tap(..)) {
                    let tap = &mut s.channels[i].sends[j].tap;
                    *tap = match tap {
                        Tap::Pre => Tap::Post,
                        Tap::Post => Tap::Pre,
                    };
                } else {
                    s.channels[i].sends.remove(j);
                }
                if let Err(e) = self.audio.route(s) {
                    s.channels[i].sends = old;
                    return Err(e);
                }
            }
            Action::Edit(i, j) => {
                let slot = &mut s.channels[i].chain.slots[j];
                instantiate(slot, true, true)?;
                self.audio.publish(s, &[i])?;
            }
            Action::Remove(i, j) => {
                s.channels[i].chain.slots.remove(j);
                self.audio.refresh(s, &self.index, &[i])?;
            }
            Action::Drop(payload, i, at) => {
                match payload {
                    Drag::Slot(from, j) => move_slot(s, from, j, i, at),
                    Drag::Plugin(p) => s.channels[i]
                        .chain
                        .slots
                        .insert(at, PresetSlot::new(&self.index[p])),
                    _ => return Ok(()),
                }
                if let Drag::Slot(from, _) = payload
                    && from != i
                {
                    self.audio.refresh(s, &self.index, &[from, i])?;
                } else {
                    self.audio.refresh(s, &self.index, &[i])?;
                }
            }
        }
        Ok(())
    }

    fn confirm(&mut self, d: Dialog) -> Result {
        let path = Path::new(self.path.trim());
        match d {
            Dialog::Settings => {
                self.settings.persist()?;
                self.index = self.settings.scan();
                let all: Vec<_> = (0..self.session.channels.len()).collect();
                self.audio.refresh(&mut self.session, &self.index, &all)?;
                self.message = format!("{} plugins indexed", self.index.len());
            }
            Dialog::Save(target) => {
                if let Some(i) = target {
                    self.session.channels[i].chain.save(path)?;
                } else {
                    self.session.save(path)?;
                }
                self.message = format!("Saved {}", path.display());
            }
            Dialog::Locate(i, j) => {
                let slot = &mut self.session.channels[i].chain.slots[j];
                let plugins = inspect(path.canonicalize()?);
                if plugins.is_empty() || plugins[0].format != slot.format {
                    return Err("Select a plugin of the same format".into());
                }
                let info = plugins
                    .iter()
                    .find(|p| p.id == slot.id)
                    .or_else(|| {
                        plugins
                            .iter()
                            .find(|p| normalize(&p.name) == normalize(&slot.name))
                    })
                    .or_else(|| (plugins.len() == 1).then(|| &plugins[0]))
                    .ok_or("Multiple classes in module, no matching plugin")?;
                slot.bind(info);
                self.audio.missing.remove(&(self.session.channels[i].id, j));
                self.audio.publish(&mut self.session, &[i])?;
            }
        }
        self.dialog = None;
        Ok(())
    }

    fn dialog(&mut self, ctx: &Context, d: Dialog) {
        Modal::new(Id::new("options")).show(ctx, |ui| {
            ui.set_width(460.);
            let submit = match d {
                Dialog::Settings => {
                    ui.heading("Plugin directories");
                    ui.label(
                        RichText::new("Only scan trusted folders. Plugins run native code.")
                            .color(SUB),
                    );
                    ScrollArea::vertical().max_height(300.).show(ui, |ui| {
                        for path in default_paths() {
                            ui.label(RichText::new(path.display().to_string()).color(SUB));
                        }
                        self.settings.plugin_search_paths.retain(|path| {
                            ui.horizontal(|ui| {
                                let keep = !ui.small_button("Remove").clicked();
                                ui.label(path.display().to_string());
                                keep
                            })
                            .inner
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.add(
                            TextEdit::singleline(&mut self.directory)
                                .hint_text("Folder path")
                                .desired_width(350.),
                        );
                        if ui.button("Add").clicked() {
                            let path = PathBuf::from(self.directory.trim());
                            if path.is_dir()
                                && !default_paths().contains(&path)
                                && !self.settings.plugin_search_paths.contains(&path)
                            {
                                self.settings.plugin_search_paths.push(path);
                                self.directory.clear();
                            } else {
                                self.message = "Choose a new, existing directory".into();
                            }
                        }
                    });
                    "Save and rescan"
                }
                Dialog::Save(_) | Dialog::Locate(..) => {
                    ui.heading(match d {
                        Dialog::Save(None) => "Save session",
                        Dialog::Save(Some(_)) => "Save FX chain",
                        _ => "Locate trusted plugin",
                    });
                    ui.add(
                        TextEdit::singleline(&mut self.path)
                            .desired_width(450.)
                            .hint_text("Full file path"),
                    );
                    if matches!(d, Dialog::Locate(..)) {
                        "Locate"
                    } else if Path::new(&self.path).exists() {
                        "Overwrite"
                    } else {
                        "Save"
                    }
                }
            };
            ui.horizontal(|ui| {
                if ui.button(submit).clicked()
                    && let Err(e) = self.confirm(d)
                {
                    self.message = e.to_string();
                }
                if ui.button("Cancel").clicked() {
                    if matches!(d, Dialog::Settings)
                        && let Ok(settings) = Settings::read()
                    {
                        self.settings = settings;
                    }
                    self.dialog = None;
                }
            });
            ui.label(&self.message);
        });
    }
}

fn mute(ui: &mut Ui, value: &mut bool) {
    if ui
        .button(RichText::new("Mute").color(if *value { RED } else { SUB }))
        .clicked()
    {
        *value = !*value;
    }
}
fn gain(ui: &mut Ui, value: &mut f32, width: f32) {
    ui.spacing_mut().slider_width = width;
    ui.add(
        Slider::new(value, 0.0..=2.0)
            .clamping(SliderClamping::Edits)
            .show_value(false),
    );
    ui.monospace(format!("{:>6.1} dB", 20. * value.log10()));
}
fn meter(ui: &mut Ui, peaks: (f32, f32)) {
    for peak in [peaks.0, peaks.1] {
        let (rect, _) = ui.allocate_exact_size(vec2(224., 4.), Sense::hover());
        ui.painter().rect_filled(rect, 0., LINE);
        let level = ((20. * peak.log10() + 60.) / 60.).clamp(0., 1.);
        for n in 0..56 {
            let f = n as f32 / 56.;
            if f >= level {
                break;
            }
            let green = Color32::from_rgb(84, 170, 116);
            let amber = Color32::from_rgb(222, 181, 90);
            let color = if f < 0.8 {
                green.lerp_to_gamma(amber, f.powi(6) * 3.)
            } else {
                amber.lerp_to_gamma(RED, (f - 0.8) * 5.)
            };
            ui.painter().rect_filled(
                Rect::from_min_size(rect.min + vec2(n as f32 * 4., 0.), vec2(3., 4.)),
                0.,
                color,
            );
        }
    }
}

fn drag(ui: &mut Ui, label: RichText, payload: Drag) {
    ui.add(Label::new(label).truncate().sense(Sense::drag()))
        .on_hover_cursor(CursorIcon::Grab)
        .dnd_set_drag_payload(payload);
}

impl Console {
    fn card(&mut self, ui: &mut Ui, i: usize, action: &mut Option<Action>) {
        let s = &mut self.session;
        let control = self.audio.control(s, &s.channels[i]);
        let (before, rest) = s.channels.split_at_mut(i);
        let Some((c, after)) = rest.split_first_mut() else {
            return;
        };
        ui.set_width(236.);
        drag(
            ui,
            RichText::new(format!("≡  {}", c.name)).size(18.).strong(),
            Drag::Channel(i),
        );
        ui.label(
            RichText::new(format!("{:?}   {}", c.role, c.device_label))
                .small()
                .color(SUB),
        );
        meter(ui, control.map_or((0., 0.), |ctrl| ctrl.peaks()));
        ui.horizontal(|ui| {
            gain(ui, &mut c.gain, 90.);
            mute(ui, &mut c.mute);
        });
        if let Some(ctrl) = control {
            ctrl.fader.set_gain(c.gain);
            ctrl.fader.set_mute(c.mute);
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new("INSERTS").small().color(SUB));
            if ui.small_button("Save chain").clicked() {
                *action = Some(Action::Dialog(Dialog::Save(Some(i))))
            }
        });
        for (j, slot) in c.chain.slots.iter_mut().enumerate() {
            let key = (c.id, j);
            let row = ui
                .push_id(j, |ui| {
                    ui.horizontal(|ui| {
                        drag(ui, RichText::new("≡").color(SUB), Drag::Slot(i, j));
                        if ui
                            .small_button(if slot.bypass { "Off" } else { "On" })
                            .clicked()
                        {
                            slot.bypass = !slot.bypass;
                        }
                        if let Some(reason) = self.audio.missing.get(&key) {
                            ui.add_sized(
                                [88., 20.],
                                Label::new(format!("Missing: {}", slot.name)).truncate(),
                            )
                            .on_hover_text(format!("{} • {reason}", slot.name));
                            if ui.small_button("Locate").clicked() {
                                *action = Some(Action::Dialog(Dialog::Locate(i, j)))
                            }
                        } else if ui
                            .add_sized([140., 20.], Button::new(&slot.name).truncate().frame(false))
                            .on_hover_text(&slot.name)
                            .clicked()
                        {
                            *action = Some(Action::Edit(i, j));
                        }
                        if ui.small_button("×").clicked() {
                            *action = Some(Action::Remove(i, j));
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.spacing_mut().slider_width = 164.;
                        ui.spacing_mut().interact_size.y = 12.;
                        ui.add(Slider::new(&mut slot.wet_dry, 0.0..=1.0).show_value(false))
                            .on_hover_text("Wet / dry");
                        ui.monospace(format!("{:3.0}%", slot.wet_dry * 100.));
                    });
                    self.audio.sync_slot(key, slot);
                })
                .response;
            if let Some(payload) = row.dnd_release_payload::<Drag>() {
                *action = Some(Action::Drop(*payload, i, j));
            }
        }
        ui.add_sized(
            [228., 38.],
            Label::new(RichText::new("Drop FX here").color(SUB)),
        );
        ui.separator();
        drag(ui, RichText::new("↗   Send").strong(), Drag::Send(i));
        for (j, send) in c.sends.iter_mut().enumerate() {
            ui.push_id(("send", j), |ui| {
                ui.horizontal(|ui| {
                    if ui.small_button(format!("{:?}", send.tap)).clicked() {
                        *action = Some(Action::Tap(i, j));
                    }
                    mute(ui, &mut send.mute);
                    if ui.small_button("×").clicked() {
                        *action = Some(Action::Disconnect(i, j));
                    }
                    if let Some(dest) = before
                        .iter()
                        .chain(after.iter())
                        .find(|dest| dest.id == send.destination)
                    {
                        ui.add(Label::new(&dest.name).truncate());
                    }
                });
                ui.horizontal(|ui| gain(ui, &mut send.gain, 130.));
                if let Some(ctrl) = self.audio.sends.get(&(c.id, send.destination)) {
                    ctrl.set_gain(send.gain);
                    ctrl.set_mute(send.mute);
                }
            });
        }
    }
}
impl eframe::App for Console {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let mut action = None;
        let mut target = None;
        let mut workspace = false;
        TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.add_space(6.);
            ui.horizontal_wrapped(|ui| {
                ui.heading("AstralAudio");
                ui.toggle_value(&mut self.browser, "Plugins");
                for (label, a) in [
                    ("+ Bus", Action::AddBus),
                    ("Save session", Action::Dialog(Dialog::Save(None))),
                    ("Settings", Action::Dialog(Dialog::Settings)),
                    (
                        if self.audio.live.is_some() {
                            "Stop"
                        } else {
                            "Monitor"
                        },
                        Action::Monitor,
                    ),
                ] {
                    if ui.button(label).clicked() {
                        action = Some(a);
                    }
                }
                if let Some(l) = &mut self.audio.live {
                    l.control.service();
                    ui.monospace(format!("{} Hz   {:?}", l.sample_rate, l.buffer));
                    if let Err(err) = l.diagnostics() {
                        self.message = err.to_string();
                    }
                    ctx.request_repaint_after(Duration::from_millis(33));
                }
            });
            ui.add_space(6.);
        });
        TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.label(RichText::new(&self.message).color(SUB));
        });
        if self.browser {
            SidePanel::left("browser")
                .default_width(220.)
                .show(ctx, |ui| {
                    ui.add_space(8.);
                    ui.add(TextEdit::singleline(&mut self.query).hint_text("Search plugins"));
                    let query = normalize(&self.query);
                    ScrollArea::vertical().show(ui, |ui| {
                        for (i, p) in self.index.iter().enumerate() {
                            let label = format!("[{}] {}", p.format, p.name);
                            if normalize(&format!("{label} {}", p.vendor)).contains(&query) {
                                drag(ui, RichText::new(label), Drag::Plugin(i));
                            }
                        }
                        if self.index.is_empty() {
                            ui.label("Add folders in Settings");
                        }
                    });
                });
        }
        CentralPanel::default().show(ctx, |ui| {
            workspace = ui.rect_contains_pointer(ui.max_rect());
            ScrollArea::both().show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    for i in 0..self.session.channels.len() {
                        let c = &self.session.channels[i];
                        let count = c.chain.slots.len();
                        let card = ui
                            .push_id(c.id, |ui| {
                                egui::Frame::new()
                                    .fill(PANEL)
                                    .stroke(Stroke::new(1_f32, LINE))
                                    .corner_radius(3)
                                    .inner_margin(10)
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| self.card(ui, i, &mut action));
                                    })
                                    .response
                            })
                            .inner;
                        if card.contains_pointer() {
                            target = Some(i);
                        }
                        if card.dnd_hover_payload::<Drag>().is_some() {
                            ui.painter().rect_stroke(
                                card.rect,
                                3.,
                                Stroke::new(1_f32, SUB),
                                StrokeKind::Inside,
                            );
                        }
                        if let Some(payload) = card.dnd_release_payload::<Drag>() {
                            action = Some(Action::Drop(*payload, i, count));
                        }
                    }
                });
            });
        });
        if let Some(d) = self.dialog {
            self.dialog(ctx, d);
            return;
        }
        if workspace && let Some(path) = ctx.input(|i| i.raw.dropped_files.first()?.path.clone()) {
            action = Some(Action::File(path, target));
        }
        if let Some(a) = action {
            self.message.clear();
            if let Err(e) = self.apply(a) {
                self.message = e.to_string();
            }
        }
    }
}
