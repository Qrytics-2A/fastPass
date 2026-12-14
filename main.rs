#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod guides;
use eframe::egui::{self, Color32, Frame, Margin, RichText, Stroke, Ui, Vec2};
use guides::{GROUPS, GUIDES, Guide, PLATFORMS, Step};
use std::time::Duration;

const INK: Color32 = Color32::from_rgb(22, 22, 22);
const MUTED: Color32 = Color32::from_rgb(82, 82, 82);
const LINE: Color32 = Color32::from_rgb(224, 224, 224);
const GRAY: Color32 = Color32::from_rgb(244, 244, 244);
const WHITE: Color32 = Color32::WHITE;
const BLUE: Color32 = Color32::from_rgb(15, 82, 230);
const PALE: Color32 = Color32::from_rgb(237, 245, 255);
const NAVY: Color32 = Color32::from_rgb(25, 40, 68);

fn main() -> eframe::Result {
    eframe::run_native(
        "fastPass",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1220.0, 850.0])
                .with_min_inner_size([680.0, 520.0]),
            ..Default::default()
        },
        Box::new(|cc| {
            let mut style = (*cc.egui_ctx.style()).clone();
            style.visuals = egui::Visuals::light();
            style.visuals.override_text_color = Some(INK);
            style.visuals.hyperlink_color = BLUE;
            style.visuals.panel_fill = GRAY;
            style.visuals.selection.bg_fill = PALE;
            style.spacing.item_spacing = Vec2::new(8.0, 8.0);
            style.spacing.interact_size.y = 32.0;
            cc.egui_ctx.set_style(style);
            Ok(Box::new(FastPass::default()))
        }),
    )
}

#[derive(Default)]
struct FastPass {
    group: usize,
    os: usize,
    search: String,
    guide: usize,
    steps: [usize; GUIDES.len()],
    complete: [bool; GUIDES.len()],
    playback: Option<f64>,
}

fn matches(g: &Guide, group: usize, os: usize, query: &str) -> bool {
    (group == 0 || g.group == group)
        && (os == 0 || g.os == 0 || g.os == os)
        && query.split_whitespace().all(|word| {
            [g.title, g.summary, GROUPS[g.group], PLATFORMS[g.os]]
                .iter()
                .any(|part| part.to_lowercase().contains(word))
        })
}

fn text(s: impl Into<String>, size: f32, c: Color32) -> RichText {
    RichText::new(s).size(size).color(c)
}

fn card(fill: Color32, padding: i8) -> Frame {
    Frame::new().fill(fill).inner_margin(Margin::same(padding))
}

fn button(ui: &mut Ui, label: &str, primary: bool) -> egui::Response {
    ui.add(
        egui::Button::new(text(label, 14.0, if primary { WHITE } else { BLUE }))
            .fill(if primary { BLUE } else { WHITE })
            .stroke(Stroke::new(1.0_f32, if primary { BLUE } else { LINE }))
            .corner_radius(0)
            .min_size(Vec2::new(0.0, 34.0)),
    )
}

impl eframe::App for FastPass {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::TopBottomPanel::top("masthead")
            .frame(card(INK, 13))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    card(BLUE, 5).show(ui, |ui| {
                        ui.label(text("FP", 13.0, WHITE).strong());
                    });
                    ui.label(text("fastPass", 21.0, WHITE).strong());
                    ui.label(text("/  Desktop field guide", 13.0, Color32::LIGHT_GRAY));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(text("OFFLINE  ·  v0.1", 12.0, Color32::LIGHT_GRAY).monospace());
                    });
                });
            });
        let compact = ctx.screen_rect().width() < 890.0;
        egui::SidePanel::left("library")
            .exact_width(if compact { 202.0 } else { 295.0 })
            .resizable(false)
            .frame(card(WHITE, 15).stroke(Stroke::new(1.0_f32, LINE)))
            .show(ctx, |ui| self.library(ui));
        egui::CentralPanel::default()
            .frame(card(GRAY, if compact { 16 } else { 28 }))
            .show(ctx, |ui| {
                let query = self.search.to_lowercase();
                if !GUIDES
                    .iter()
                    .any(|g| matches(g, self.group, self.os, &query))
                {
                    ui.add_space(16.0);
                    ui.label(text("No matching guides", 27.0, INK).strong());
                    ui.label(text(
                        "Try a shorter search or reset the filters.",
                        15.0,
                        MUTED,
                    ));
                    if button(ui, "Reset filters", true).clicked() {
                        self.search.clear();
                        self.os = 0;
                        self.group = 0;
                    }
                    return;
                }
                egui::ScrollArea::vertical()
                    .id_salt(self.guide)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        self.detail(ui);
                    });
            });
    }
}

impl FastPass {
    fn library(&mut self, ui: &mut Ui) {
        ui.label(text("THE LIBRARY", 11.0, BLUE).strong().monospace());
        ui.label(text("Find a guide", 22.0, INK).strong());
        ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .hint_text("Search guides")
                .desired_width(f32::INFINITY),
        );
        ui.horizontal(|ui| {
            ui.label(text("Platform", 12.0, MUTED));
            egui::ComboBox::from_id_salt("platform")
                .selected_text(PLATFORMS[self.os])
                .show_ui(ui, |ui| {
                    for (i, name) in PLATFORMS.iter().enumerate() {
                        ui.selectable_value(&mut self.os, i, *name);
                    }
                });
        });
        ui.horizontal_wrapped(|ui| {
            for (i, name) in GROUPS.iter().enumerate() {
                ui.selectable_value(&mut self.group, i, *name);
            }
        });
        ui.separator();
        let query = self.search.to_lowercase();
        let mut visible = GUIDES
            .iter()
            .enumerate()
            .filter(|(_, g)| matches(g, self.group, self.os, &query))
            .peekable();
        if !matches(&GUIDES[self.guide], self.group, self.os, &query)
            && let Some((i, _)) = visible.peek()
        {
            self.guide = *i;
            self.playback = None;
        }
        ui.label(
            text(
                format!("{} OF {} GUIDES", visible.clone().count(), GUIDES.len()),
                11.0,
                MUTED,
            )
            .monospace(),
        );
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (i, g) in visible {
                    let active = i == self.guide;
                    let width = ui.available_width();
                    let inner = card(if active { PALE } else { WHITE }, 9)
                        .stroke(Stroke::new(1.0_f32, if active { BLUE } else { LINE }))
                        .show(ui, |ui| {
                            ui.set_min_width((width - 20.0).max(0.0));
                            ui.label(
                                text(
                                    format!("{}  ·  {}", GROUPS[g.group], platform(g)),
                                    11.0,
                                    if active { BLUE } else { MUTED },
                                )
                                .monospace(),
                            );
                            ui.label(text(g.title, 14.0, INK).strong());
                            if self.complete[i] {
                                ui.label(text("Completed", 11.0, BLUE));
                            }
                        });
                    let hit =
                        ui.interact(inner.response.rect, ui.id().with(i), egui::Sense::click());
                    if hit.clicked() {
                        self.guide = i;
                        self.playback = None;
                    }
                    if hit.has_focus() {
                        ui.painter().rect_stroke(
                            inner.response.rect,
                            0.0,
                            Stroke::new(2.0_f32, BLUE),
                            egui::StrokeKind::Inside,
                        );
                    }
                }
            });
    }

    fn detail(&mut self, ui: &mut Ui) {
        let g = &GUIDES[self.guide];
        let current = self.steps[self.guide];
        let s = &g.steps[current];
        ui.label(
            text(
                format!(
                    "{}   /   {}",
                    GROUPS[g.group].to_uppercase(),
                    platform(g).to_uppercase()
                ),
                12.0,
                BLUE,
            )
            .strong()
            .monospace(),
        );
        ui.label(text(g.title, 33.0, INK).strong());
        ui.label(text(g.summary, 16.0, MUTED));
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                text(
                    format!("STEP {:02} / {:02}", current + 1, g.steps.len()),
                    12.0,
                    MUTED,
                )
                .monospace(),
            );
            ui.add(
                egui::ProgressBar::new((current + 1) as f32 / g.steps.len() as f32)
                    .desired_width(122.0)
                    .desired_height(5.0)
                    .fill(BLUE),
            );
            if self.complete[self.guide] {
                ui.label(text("Guide completed", 12.0, BLUE).strong());
            }
        });
        ui.add_space(4.0);
        self.screen(ui, s);
        card(WHITE, 16)
            .stroke(Stroke::new(1.0_f32, LINE))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(text(s.title, 22.0, INK).strong());
                ui.label(text(s.action, 16.0, INK));
                ui.add_space(4.0);
                ui.label(text("WHY IT MATTERS", 11.0, BLUE).strong().monospace());
                ui.label(text(s.why, 14.0, MUTED));
            });
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled_ui(current > 0, |ui| button(ui, "Back", false))
                .inner
                .clicked()
            {
                self.steps[self.guide] -= 1;
                self.playback = None;
            }
            let last = current + 1 == g.steps.len();
            let label = if !last {
                "Next step"
            } else if self.complete[self.guide] {
                "Start over"
            } else {
                "Mark complete"
            };
            if button(ui, label, true).clicked() {
                self.playback = None;
                if !last {
                    self.steps[self.guide] += 1;
                } else if self.complete[self.guide] {
                    self.steps[self.guide] = 0;
                    self.complete[self.guide] = false;
                } else {
                    self.complete[self.guide] = true;
                }
            }
        });
        ui.add_space(5.0);
        ui.separator();
        ui.label(text(
            if g.group == 4 {
                "Game menus vary by patch. Labels are illustrative, not live captures."
            } else {
                "Follow these steps on your own device. fastPass never changes settings for you."
            },
            12.0,
            MUTED,
        ));
        ui.hyperlink_to(g.source, g.url);
    }

    fn screen(&mut self, ui: &mut Ui, s: &Step) {
        let now = ui.input(|i| i.time);
        let cursor = match self.playback {
            Some(start) => {
                let position = ((now - start) / 0.85).floor() as usize;
                if position >= s.path.len() {
                    self.playback = None;
                } else {
                    ui.ctx().request_repaint_after(Duration::from_millis(60));
                }
                position.min(s.path.len() - 1)
            }
            None => s.path.len() - 1,
        };
        card(NAVY, 13).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    text("ON-SCREEN WALKTHROUGH", 11.0, WHITE)
                        .strong()
                        .monospace(),
                );
                let title = if self.playback.is_some() {
                    "Stop preview"
                } else {
                    "Play route"
                };
                if button(ui, title, false).clicked() {
                    self.playback = if self.playback.is_some() {
                        None
                    } else {
                        Some(now)
                    };
                }
            });
            card(WHITE, 11).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(
                    text(
                        format!("SIMULATED VIEW  /  {}", s.path[0].to_uppercase()),
                        11.0,
                        MUTED,
                    )
                    .monospace(),
                );
                ui.separator();
                for (i, point) in s.path.iter().enumerate() {
                    let active = i == cursor;
                    card(if active { PALE } else { GRAY }, 5).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(text(
                            format!("{:02}   {point}", i + 1),
                            14.0,
                            if active { BLUE } else { INK },
                        ));
                    });
                }
            });
        });
    }
}

fn platform(g: &Guide) -> &'static str {
    if g.os == 0 {
        "Windows / Mac"
    } else {
        PLATFORMS[g.os]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn platform_search_and_category_compose() {
        let on_mac: Vec<_> = GUIDES.iter().filter(|g| matches(g, 4, 2, "")).collect();
        assert_eq!(on_mac.len(), 1);
        assert!(on_mac[0].title.starts_with("League"));
        assert!(!GUIDES.iter().any(|g| matches(g, 1, 2, "windows")));
        assert_eq!(
            GUIDES
                .iter()
                .filter(|g| matches(g, 0, 1, "run malware"))
                .count(),
            1
        );
    }
}
