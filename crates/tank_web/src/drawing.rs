//! The live side view of the tank that heads the Overview.

use std::time::Duration;

use egui::{vec2, Color32, RichText, Ui, WidgetInfo, WidgetType};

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
pub const ACCENT: Color32 = Color32::from_rgb(108, 224, 188);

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
    pub fn new(reduce_motion: bool) -> Self {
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
                    ui.label(RichText::new(&side.name).strong().color(ACCENT));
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

#[cfg(test)]
mod tests {
    use egui::{Event, FullOutput, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape};

    use super::*;

    const FRAME: f64 = 0.05;

    /// Runs whole frames of the single-tank view in a desktop window.
    struct Screen {
        ctx: egui::Context,
        drawing: Drawing,
        tank: Tank,
        now: f64,
    }

    impl Screen {
        /// A playing tank, after enough frames for any motion to be under way.
        fn playing(reduce_motion: bool) -> Self {
            let options = tank_scenarios::startup_defaults_for_scenario("medium_planted").unwrap();
            let seed = tank_core::SimSeed(7);
            let mut screen = Self {
                ctx: egui::Context::default(),
                drawing: Drawing::new(reduce_motion),
                tank: Tank::start("medium_planted", seed, options).unwrap(),
                now: 10.0,
            };
            for _ in 0..3 {
                screen.frame(vec![]);
            }
            screen
        }

        fn frame(&mut self, events: Vec<Event>) -> FullOutput {
            self.now += FRAME;
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 900.0))),
                time: Some(self.now),
                events,
                ..Default::default()
            };
            self.ctx.run(input, |ctx| {
                self.drawing.begin_frame(true);
                egui::CentralPanel::default().show(ctx, |ui| self.drawing.single(ui, &self.tank));
                self.drawing.end_frame(ctx);
            })
        }

        /// Click Reduce motion where it is drawn. The release is the last
        /// frame run, and the one that changes the setting.
        fn click_reduce_motion(&mut self) {
            let output = self.frame(vec![]);
            // Only the wide layout shows the description without being asked.
            text_center(&output, "Day 0");
            let pos = text_center(&output, "Reduce motion");
            let button = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            self.frame(vec![Event::PointerMoved(pos), button(true)]);
            let before = self.drawing.reduce_motion;
            self.frame(vec![button(false)]);
            assert_ne!(self.drawing.reduce_motion, before, "the click missed");
        }

        /// Whether the drawing asked for another frame during the last one.
        /// egui also repaints after any click, so look at who asked.
        fn drawing_asked_to_repaint(&self) -> bool {
            let mut causes = vec![];
            // egui reports a frame's causes once the next frame begins.
            let _ = self
                .ctx
                .run(RawInput::default(), |ctx| causes = ctx.repaint_causes());
            causes.iter().any(|cause| cause.file == file!())
        }
    }

    fn text_center(output: &FullOutput, start: &str) -> Pos2 {
        output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                Shape::Text(text) if text.galley.text().starts_with(start) => {
                    Some(text.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{start} is not on screen"))
    }

    #[test]
    fn wide_layout_freezes_on_the_frame_that_ticks_reduce_motion() {
        let mut screen = Screen::playing(false);
        let start = screen.drawing.motion.seconds();
        screen.frame(vec![]);
        let moved = screen.drawing.motion.seconds() - start;
        assert!((moved - FRAME).abs() < 1e-9, "not moving before the click");

        screen.click_reduce_motion();
        // The two frames before the release moved; the release did not.
        let seconds = screen.drawing.motion.seconds();
        assert!(
            (seconds - start - 3.0 * FRAME).abs() < 1e-9,
            "the click frame still moved: {start} to {seconds}"
        );
        assert!(!screen.drawing_asked_to_repaint());
    }

    #[test]
    fn wide_layout_moves_from_the_frame_that_unticks_reduce_motion() {
        let mut screen = Screen::playing(true);
        screen.click_reduce_motion();
        // The first moving frame sets the baseline, so the next one advances
        // by exactly the time since the click.
        screen.frame(vec![]);
        let seconds = screen.drawing.motion.seconds();
        assert!(
            (seconds - FRAME).abs() < 1e-9,
            "motion did not start on the click frame: {seconds}"
        );
    }

    #[test]
    fn wide_layout_asks_to_repaint_on_the_frame_that_unticks_reduce_motion() {
        let mut screen = Screen::playing(true);
        assert!(!screen.drawing_asked_to_repaint());
        screen.click_reduce_motion();
        assert!(screen.drawing_asked_to_repaint());
    }
}
