//! The live side view of the tank that heads the Overview.

use std::time::Duration;

use eframe::egui::{self, vec2, Color32, RichText, Ui, WidgetInfo, WidgetType};

use crate::{
    compare::Comparison,
    model::Tank,
    scene::{self, Layout, Motion, Scene},
};

mod painter;

const HOOD: f32 = 0.08;
const STAND: f32 = 0.1;
const FRAME_INTERVAL: Duration = Duration::from_millis(33);
/// Space beside a drawing for its controls and description.
const SIDE_TEXT: f32 = 230.0;
const STRESS: Color32 = Color32::GOLD;

pub struct Drawing {
    reduce_motion: bool,
    show_text: bool,
    /// Whether the simulation is playing; ambient animation runs only while
    /// playing and `reduce_motion` is off.
    playing: bool,
    visible: bool,
    motion: Motion,
}

impl Drawing {
    pub fn new() -> Self {
        let reduce_motion = web_sys::window()
            .and_then(|window| window.match_media("(prefers-reduced-motion: reduce)").ok())
            .flatten()
            .is_some_and(|query| query.matches());
        Self {
            reduce_motion,
            show_text: false,
            playing: false,
            visible: false,
            motion: Motion::default(),
        }
    }

    pub fn begin_frame(&mut self, playing: bool) {
        self.playing = playing;
        self.visible = false;
    }

    /// Update the playback state after controls run in the current frame.
    pub fn set_playing(&mut self, playing: bool) {
        self.playing = playing;
    }

    pub fn end_frame(&mut self, ctx: &egui::Context) {
        if !self.visible {
            self.motion.advance(ctx.input(|input| input.time), false);
        }
    }

    /// Whether the drawing animates on this frame: only while the simulation
    /// is playing and reduced motion is off.
    fn moving(&self) -> bool {
        Motion::is_moving(self.reduce_motion, self.playing)
    }

    /// The tank's drawing with its controls and, where there is room, its description.
    pub fn single(&mut self, ui: &mut Ui, tank: &Tank) {
        let scene = Scene::new(tank);
        let description = scene::describe(&scene, tank.snapshot());
        ui.add_space(6.0);
        let size = drawing_size(ui, &scene, ui.available_width());
        if ui.available_width() >= size.x + SIDE_TEXT {
            ui.horizontal_top(|ui| {
                let rect = ui.allocate_exact_size(size, egui::Sense::hover()).0;
                ui.vertical(|ui| {
                    self.controls(ui, &description);
                    caption(ui, &scene);
                    ui.weak(&description);
                });
                self.paint_at(ui, &scene, rect);
            });
        } else {
            self.controls(ui, &description);
            self.paint(ui, &scene, size);
            caption(ui, &scene);
            if self.show_text {
                ui.weak(&description);
            }
        }
        ui.add_space(8.0);
    }

    /// Both sides' drawings next to each other, each under its name.
    pub fn comparison(&mut self, ui: &mut Ui, comparison: &Comparison) {
        let scenes = comparison
            .sides()
            .each_ref()
            .map(|side| Scene::new(side.tank()));
        let description = comparison
            .sides()
            .iter()
            .zip(&scenes)
            .map(|(side, scene)| {
                format!(
                    "Side {}: {}",
                    side.name,
                    scene::describe(scene, side.tank().snapshot())
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        ui.add_space(6.0);
        self.controls(ui, &description);
        let gap = ui.spacing().item_spacing.x * 2.0;
        let width = (ui.available_width() - gap) / 2.0;
        ui.horizontal_top(|ui| {
            for (side, scene) in comparison.sides().iter().zip(&scenes) {
                ui.vertical(|ui| {
                    ui.set_width(width);
                    ui.label(RichText::new(&side.name).strong().color(super::ACCENT));
                    let size = drawing_size(ui, scene, width);
                    self.paint(ui, scene, size);
                    caption(ui, scene);
                });
                ui.add_space(gap - ui.spacing().item_spacing.x);
            }
        });
        if self.show_text {
            ui.weak(&description);
        }
        ui.add_space(8.0);
    }

    fn controls(&mut self, ui: &mut Ui, description: &str) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Describe tank").clicked() {
                self.show_text = !self.show_text;
                // The last output event is the one spoken.
                ui.ctx().output_mut(|output| {
                    output.events.push(egui::output::OutputEvent::ValueChanged(
                        WidgetInfo::labeled(WidgetType::Label, true, description),
                    ));
                });
            }
            ui.checkbox(&mut self.reduce_motion, "Reduce motion");
        });
    }

    fn paint(&mut self, ui: &mut Ui, scene: &Scene, size: egui::Vec2) {
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        self.paint_at(ui, scene, rect);
    }

    fn paint_at(&mut self, ui: &Ui, scene: &Scene, rect: egui::Rect) {
        if !ui.is_rect_visible(rect) {
            return;
        }
        let moving = self.moving();
        if !self.visible {
            self.motion.advance(ui.input(|input| input.time), moving);
            self.visible = true;
        }
        if moving {
            ui.ctx().request_repaint_after(FRAME_INTERVAL);
        }
        painter::paint(
            &ui.painter_at(rect.expand(1.0)),
            rect,
            scene,
            &Layout::new(scene.seed),
            self.motion.seconds(),
        );
    }
}

/// Stress and deaths under the drawing, for a glance without reading it.
fn caption(ui: &mut Ui, scene: &Scene) {
    if scene.stress.is_empty() && scene.recent_deaths == 0 {
        return;
    }
    let causes: Vec<_> = scene.stress.iter().map(|stress| stress.label()).collect();
    let mut text = if causes.is_empty() {
        String::new()
    } else if scene.shrimp.drawn() > 0 {
        format!("Shrimp stressed: {}.", causes.join(", "))
    } else {
        format!("Would stress shrimp: {}.", causes.join(", "))
    };
    if scene.recent_deaths > 0 {
        text += &format!(" {} shrimp died in the last two days.", scene.recent_deaths);
    }
    ui.colored_label(STRESS, text.trim_start());
}

/// The drawing keeps the tank's proportions within the width and a share of
/// the window's height, so readings stay in view on short screens.
fn drawing_size(ui: &Ui, scene: &Scene, width: f32) -> egui::Vec2 {
    let window = ui.ctx().content_rect().height();
    let max_height = (window * 0.3).clamp(90.0, 300.0);
    let total = 1.0 + HOOD + STAND;
    let tank_height = (width / scene.aspect).min(max_height / total).max(20.0);
    vec2(tank_height * scene.aspect, tank_height * total)
}
