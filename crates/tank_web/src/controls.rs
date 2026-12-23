//! Playback, its always-visible controls, and one-tap care under the drawing.

use std::time::Duration;

use egui::{
    Align, CentralPanel, Color32, ComboBox, Context, FontId, Frame, RichText, TextFormat,
    TopBottomPanel, Ui,
};

use crate::{
    drawing::ACCENT,
    model::Tank,
    quick::{QuickAction, QuickResult},
};

pub const ERROR: Color32 = Color32::from_rgb(255, 153, 135);
const SPEEDS: [(u32, &str); 3] = [(1, "1 hour/s"), (24, "1 day/s"), (168, "7 days/s")];
const BATCH_MS: f64 = 1_000.0;
const FRAME_BUDGET_MS: f64 = 5.0;

/// Whether this frame has time for another hour, asked before each one. A frame
/// that egui lays out twice paints only the second pass, so time moves in the
/// first alone: each slice's last hour is painted.
pub fn frame_time(ctx: &Context, now_ms: impl Fn() -> f64) -> impl FnMut() -> bool {
    let first_pass = ctx.current_pass_index() == 0;
    let deadline = now_ms() + FRAME_BUDGET_MS;
    move || first_pass && now_ms() < deadline
}

/// Keeps `row` in view above the compact layout's scrolling content. Returns
/// the panel for that content, which lines up with the row.
pub fn pinned_row(ctx: &Context, row: impl FnOnce(&mut Ui)) -> CentralPanel {
    let frame = Frame::central_panel(&ctx.style());
    let mut above = frame;
    above.inner_margin.bottom = 0;
    TopBottomPanel::top("playback")
        .frame(above)
        .show_separator_line(false)
        .show(ctx, row);
    let mut below = frame;
    below.inner_margin.top = ctx.style().spacing.item_spacing.y as i8;
    CentralPanel::default().frame(below)
}

/// Whether time runs on its own, and when the next second's hours are due.
pub struct Playback {
    playing: bool,
    speed: u32,
    next_ms: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybackChange {
    Play,
    Pause,
    Speed,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            playing: false,
            speed: 1,
            next_ms: 0.0,
        }
    }
}

impl Playback {
    pub fn playing(&self) -> bool {
        self.playing
    }

    /// Start playing, with the first hours due at once.
    pub fn play(&mut self) {
        self.playing = true;
        self.next_ms = 0.0;
    }

    pub fn pause(&mut self) {
        self.playing = false;
    }

    /// The hours to schedule at `now_ms`, at most once a second and only while playing.
    pub fn due(&mut self, now_ms: f64) -> Option<u32> {
        (self.playing && now_ms >= self.next_ms).then(|| {
            self.next_ms = now_ms + BATCH_MS;
            self.speed
        })
    }

    /// Time from `now_ms` until more hours are due.
    pub fn wait(&self, now_ms: f64) -> Duration {
        Duration::from_secs_f64((self.next_ms - now_ms).max(0.0) / 1_000.0)
    }

    pub fn status(&self, remaining: u32) -> String {
        match (self.playing, remaining) {
            (true, _) => "Playing".into(),
            (false, 0) => "Paused".into(),
            (false, hours) => format!("Running · {hours} h left"),
        }
    }

    /// The Play or Pause button and the speed menu. Play waits for a manual step to end.
    pub fn buttons(&mut self, ui: &mut Ui, remaining: u32) -> Option<PlaybackChange> {
        let change = self.play_button(ui, remaining);
        self.speed_menu(ui, "Speed").or(change)
    }

    /// The compact layout's one-row controls: Play or Pause, the clock over the
    /// status, the speed, and the toggle for everything else.
    pub fn bar(
        &mut self,
        ui: &mut Ui,
        clock: &str,
        remaining: u32,
        more: &mut bool,
    ) -> Option<PlaybackChange> {
        ui.horizontal_wrapped(|ui| {
            // Narrow enough for one row on a 360-point phone.
            ui.spacing_mut().combo_width = 0.0;
            let change = self.play_button(ui, remaining);
            let mut text = egui::text::LayoutJob::default();
            let mut line = |text_: &str, size, color| {
                let format = TextFormat::simple(FontId::proportional(size), color);
                text.append(text_, 0.0, format);
            };
            line(clock, 14.0, ui.visuals().strong_text_color());
            let color = if self.playing {
                ACCENT
            } else {
                ui.visuals().text_color()
            };
            line(&format!("\n{}", self.status(remaining)), 12.0, color);
            ui.add(egui::Label::new(text).extend());
            let change = self.speed_menu(ui, "").or(change);
            more_button(ui, more);
            change
        })
        .inner
    }

    fn play_button(&mut self, ui: &mut Ui, remaining: u32) -> Option<PlaybackChange> {
        let label = if self.playing { "Pause" } else { "Play" };
        let button = egui::Button::new(RichText::new(label).strong())
            .selected(true)
            .min_size(egui::vec2(56.0, 0.0));
        let stepping = !self.playing && remaining > 0;
        if !ui.add_enabled(!stepping, button).clicked() {
            return None;
        }
        ui.ctx().request_repaint();
        Some(if self.playing {
            self.pause();
            PlaybackChange::Pause
        } else {
            self.play();
            PlaybackChange::Play
        })
    }

    fn speed_menu(&mut self, ui: &mut Ui, label: &str) -> Option<PlaybackChange> {
        let previous = self.speed;
        choose(
            ui,
            "speed",
            label,
            &mut self.speed,
            &SPEEDS.map(|(hours, _)| hours),
            |hours| {
                let speed = SPEEDS.iter().find(|(speed, _)| *speed == hours);
                speed.unwrap().1.into()
            },
        );
        (self.speed != previous).then_some(PlaybackChange::Speed)
    }
}

/// Shows or hides the secondary controls, with an arrow that points right
/// while they are hidden and down while they show.
fn more_button(ui: &mut Ui, open: &mut bool) {
    let arrow = egui::Id::new("more-arrow");
    let size = egui::Vec2::splat(ui.text_style_height(&egui::TextStyle::Button) * 0.8);
    let button = egui::Button::new((egui::Atom::custom(arrow, size), "More"))
        .selected(*open)
        .atom_ui(ui);
    if button.response.clicked() {
        *open = !*open;
    }
    if let Some(rect) = button.rect(arrow) {
        let icon = button.response.clone().with_new_rect(rect);
        egui::collapsing_header::paint_default_icon(ui, if *open { 1.0 } else { 0.0 }, &icon);
    }
}

pub fn choose<T: Clone + PartialEq>(
    ui: &mut Ui,
    id: &'static str,
    label: &str,
    value: &mut T,
    options: &[T],
    name: impl Fn(T) -> String,
) {
    let selected = name(value.clone());
    let combo = ComboBox::new(id, label)
        .selected_text(&selected)
        .show_ui(ui, |ui| {
            for option in options {
                ui.selectable_value(value, option.clone(), name(option.clone()));
            }
        });
    combo.response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, ui.is_enabled(), &selected)
    });
}

/// Hours since day 0, 00:00, as the tank clock shows them.
pub fn hour_text(hour: u64) -> String {
    format!("Day {} · {:02}:00", hour / 24, hour % 24)
}

/// The row of one-tap actions under a single tank's drawing, and what the last tap did.
#[derive(Default)]
pub struct QuickCare {
    notice: Option<Notice>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickTap {
    Action,
    MoreCare,
}

struct Notice {
    /// What the tap did and to what, or why it could not.
    result: Result<(QuickResult, String), String>,
    /// The tank's hour at the tap. Queued care has run once the clock moves on.
    hour: u64,
    /// Set until the notice has been scrolled into view.
    fresh: bool,
}

impl QuickCare {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        tank: &mut Tank,
        source: &str,
        playing: bool,
        compact: bool,
    ) -> Option<QuickTap> {
        let planned = tank.planned_equipment();
        let mut tap = None;
        ui.horizontal_wrapped(|ui| {
            for quick in QuickAction::ALL {
                let button = egui::Button::new(quick.label(&planned));
                if ui.add_enabled(quick.available(&planned), button).clicked() {
                    self.queue(tank, quick, source);
                    tap = Some(QuickTap::Action);
                }
            }
            if compact && ui.button("More care…").clicked() {
                tap = Some(QuickTap::MoreCare);
            }
        });
        if tap.is_some() {
            ui.ctx().request_repaint();
        }
        let status = tank
            .equipment()
            .status(&tank.planned_equipment(), tank.snapshot().hour);
        ui.label(status);
        self.notice(ui, tank, playing);
        ui.add_space(8.0);
        tap
    }

    fn queue(&mut self, tank: &mut Tank, quick: QuickAction, source: &str) {
        let mut what = quick.label(&tank.planned_equipment()).to_string();
        if quick == QuickAction::WaterChange {
            what += &format!(" ({})", source.replace('_', " "));
        }
        let result = tank.queue_quick(quick, source).map(|result| {
            if result == QuickResult::TakenBack {
                // Name the tap that no longer waits, which the button offers again.
                what = quick.label(&tank.planned_equipment()).into();
            }
            (result, what)
        });
        self.notice = Some(Notice {
            result,
            hour: tank.hour(),
            fresh: true,
        });
    }

    fn notice(&mut self, ui: &mut Ui, tank: &Tank, playing: bool) {
        let Some(notice) = &mut self.notice else {
            return;
        };
        let waiting = notice.hour == tank.hour();
        let (color, text) = match &notice.result {
            Ok((QuickResult::Queued, what)) if waiting => {
                let mut text = format!("{what}: queued for the next hour");
                let queued = tank.queued_actions().len();
                if queued > 1 {
                    text += &format!(" ({queued} waiting)");
                }
                text += if playing {
                    "."
                } else {
                    ". Press Play to run it."
                };
                (ACCENT, text)
            }
            Ok((QuickResult::TakenBack, what)) if waiting => (ACCENT, format!("{what}: undone.")),
            Ok((QuickResult::Queued, what)) => (
                ACCENT,
                format!("{what}: done at {}.", hour_text(notice.hour)),
            ),
            Err(error) if waiting => (ERROR, error.clone()),
            Ok((QuickResult::TakenBack, _)) | Err(_) => return,
        };
        let label = ui.colored_label(color, text);
        if std::mem::take(&mut notice.fresh) {
            label.scroll_to_me(None::<Align>);
        }
    }
}

#[cfg(test)]
mod tests {
    use egui::{vec2, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2};
    use tank_core::PlayerAction;

    use super::*;
    use crate::scene::Scene;

    const PHONE: Vec2 = vec2(360.0, 700.0);
    const TOUCH: f32 = 44.0;

    /// Runs whole frames of the compact layout: the pinned playback row above
    /// quick care and a tall readings area that scroll.
    struct Screen {
        ctx: egui::Context,
        size: Vec2,
        tank: Tank,
        playback: Playback,
        quick: QuickCare,
        more: bool,
        change: Option<PlaybackChange>,
        tap: Option<QuickTap>,
    }

    impl Screen {
        fn new(size: Vec2) -> Self {
            let ctx = egui::Context::default();
            ctx.style_mut(|style| {
                style.spacing.interact_size = Vec2::splat(TOUCH);
                style.spacing.button_padding = vec2(8.0, 4.0);
                style
                    .text_styles
                    .insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
            });
            let options = tank_scenarios::startup_defaults_for_scenario("nano_cycle").unwrap();
            let mut screen = Self {
                ctx,
                size,
                tank: Tank::start("nano_cycle", tank_core::SimSeed(7), options).unwrap(),
                playback: Playback::default(),
                quick: QuickCare::default(),
                more: false,
                change: None,
                tap: None,
            };
            screen.frame(vec![]);
            screen
        }

        /// Every text on screen with the rectangle it covers.
        fn frame(&mut self, events: Vec<Event>) -> Vec<(String, Rect)> {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                events,
                ..Default::default()
            };
            let output = self.ctx.run(input, |ctx| {
                let content = pinned_row(ctx, |ui| {
                    let clock = hour_text(self.tank.hour());
                    let remaining = self.tank.remaining();
                    self.change = self.playback.bar(ui, &clock, remaining, &mut self.more);
                });
                content.show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        let playing = self.playback.playing();
                        let tank = &mut self.tank;
                        self.tap = self.quick.show(ui, tank, "moderate", playing, true);
                        ui.add_space(2_000.0);
                    });
                });
            });
            output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    Shape::Text(text) => {
                        Some((text.galley.text().into(), text.visual_bounding_rect()))
                    }
                    _ => None,
                })
                .collect()
        }

        fn find(&mut self, label: &str) -> Rect {
            let texts = self.frame(vec![]);
            let found = texts.iter().find(|(text, _)| text == label);
            found.unwrap_or_else(|| panic!("no {label} in {texts:?}")).1
        }

        fn shows(&mut self, start: &str) -> bool {
            let texts = self.frame(vec![]);
            texts.iter().any(|(text, _)| text.starts_with(start))
        }

        fn click(&mut self, label: &str) {
            let pos = self.find(label).center();
            let button = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            // Arrive first: a move in the frame of the press is a drag, which scrolls.
            self.frame(vec![Event::PointerMoved(pos)]);
            self.frame(vec![button(true)]);
            self.frame(vec![button(false)]);
        }
    }

    #[test]
    fn play_is_due_at_once_then_every_second_until_paused() {
        let mut playback = Playback::default();
        assert_eq!(playback.due(5_000.0), None, "a new tank is paused");
        playback.play();
        assert_eq!(playback.wait(5_000.0), Duration::ZERO);
        assert_eq!(playback.due(5_000.0), Some(1));
        assert_eq!(playback.due(5_999.0), None);
        assert_eq!(playback.wait(5_750.0), Duration::from_millis(250));
        assert_eq!(playback.due(6_000.0), Some(1));
        playback.pause();
        assert_eq!(playback.due(9_000.0), None);
        playback.play();
        assert_eq!(playback.due(9_000.0), Some(1));
        playback.pause();
        playback.play();
        assert_eq!(playback.due(9_001.0), Some(1), "Play waits for nothing");
    }

    #[test]
    fn a_frame_laid_out_twice_paints_the_hour_of_a_care_cue() {
        for quick in [QuickAction::Feed, QuickAction::WaterChange] {
            let ctx = Context::default();
            let mut tank = Screen::new(PHONE).tank;
            tank.queue_quick(quick, "moderate").unwrap();
            tank.schedule(168).unwrap();
            // What each pass lays out; egui paints the last one.
            let mut passes = Vec::new();
            let _ = ctx.run(RawInput::default(), |ctx| {
                tank.advance_slice(frame_time(ctx, || 0.0)).unwrap();
                let scene = Scene::new(&tank);
                let cue = scene.fed.max(scene.water_changed);
                passes.push((ctx.current_pass_index(), tank.hour(), cue));
                ctx.request_discard("lay out again");
            });
            assert_eq!(passes, [(0, 1, 1.0), (1, 1, 1.0)], "{quick:?}");
            // The next frame runs the rest of the batch.
            let _ = ctx.run(RawInput::default(), |ctx| {
                tank.advance_slice(frame_time(ctx, || 0.0)).unwrap();
            });
            assert_eq!(tank.hour(), 168);
        }
    }

    #[test]
    fn phone_bar_fits_one_row_with_touch_targets() {
        let mut screen = Screen::new(PHONE);
        let play = screen.find("Play");
        let speed = screen.find("1 hour/s");
        let more = screen.find("More");
        let clock = screen.find("Day 0 · 00:00\nPaused");
        for other in [speed, more, clock] {
            assert!((other.center().y - play.center().y).abs() < 4.0, "wrapped");
        }
        assert!(play.right() < clock.left() && clock.right() < speed.left());
        assert!(speed.right() < more.left() && more.right() < PHONE.x);
        // The next row starts a full touch target below this one.
        let feed = screen.find("Feed 0.02 g");
        assert!(
            feed.center().y - play.center().y >= TOUCH,
            "targets too short"
        );
    }

    #[test]
    fn playback_row_stays_in_view_while_the_tab_scrolls() {
        // A short landscape phone at 150%, and a roomier one.
        for size in [vec2(562.0, 150.0), vec2(844.0, 340.0)] {
            let mut screen = Screen::new(size);
            let row = ["Play", "Day 0 · 00:00\nPaused", "1 hour/s", "More"];
            let before = row.map(|label| screen.find(label));
            let feed = screen.find("Feed 0.02 g");
            let content = Pos2::new(size.x / 2.0, size.y - 20.0);
            let wheel = Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -400.0),
                modifiers: Modifiers::NONE,
            };
            screen.frame(vec![Event::PointerMoved(content), wheel]);
            // egui spreads the scroll over several frames.
            for _ in 0..30 {
                screen.frame(vec![]);
            }
            let texts = screen.frame(vec![]);
            let moved = texts.iter().find(|(text, _)| text == "Feed 0.02 g");
            assert!(
                moved.is_none_or(|(_, rect)| rect.bottom() < feed.top()),
                "the content did not scroll: {moved:?}"
            );
            assert_eq!(row.map(|label| screen.find(label)), before);
            assert!(before.iter().all(|rect| rect.bottom() < size.y / 2.0));
            screen.click("Play");
            assert!(screen.playback.playing(), "the row works while scrolled");
        }
    }

    #[test]
    fn bar_plays_pauses_sets_speed_and_opens_more() {
        let mut screen = Screen::new(PHONE);
        screen.click("Play");
        assert_eq!(screen.change, Some(PlaybackChange::Play));
        assert!(screen.shows("Day 0 · 00:00\nPlaying"));
        screen.click("Pause");
        assert_eq!(screen.change, Some(PlaybackChange::Pause));
        assert!(!screen.playback.playing());

        screen.click("1 hour/s");
        screen.click("7 days/s");
        assert_eq!(screen.change, Some(PlaybackChange::Speed));
        // Start tank plays too, so a new tank keeps the chosen speed.
        screen.playback.play();
        assert_eq!(screen.playback.due(0.0), Some(168));
        screen.playback.pause();

        screen.click("More");
        assert!(screen.more);
        assert_eq!(screen.change, None, "More is not a playback change");
        screen.click("More");
        assert!(!screen.more);

        // A manual step must end, or be stopped, before Play works.
        screen.tank.schedule(24).unwrap();
        assert!(screen.shows("Day 0 · 00:00\nRunning · 24 h left"));
        screen.click("Play");
        assert!(!screen.playback.playing());
    }

    #[test]
    fn quick_taps_queue_care_and_report_when_it_runs() {
        let mut screen = Screen::new(PHONE);
        screen.click("Feed 0.02 g");
        assert_eq!(screen.tap, Some(QuickTap::Action));
        assert_eq!(
            screen.tank.queued_actions(),
            [PlayerAction::Feed { grams: 0.02 }]
        );
        assert!(screen.shows("Feed 0.02 g: queued for the next hour. Press Play to run it."));
        screen.click("25% water change");
        assert!(screen.shows(
            "25% water change (moderate): queued for the next hour (2 waiting). Press Play"
        ));
        screen.click("Light off");
        assert!(screen.shows("Light: night (6h/d), off next hour · Air: off"));
        screen.playback.play();
        assert!(screen.shows("Light off: queued for the next hour (3 waiting)."));
        assert!(!screen.shows("Light off: queued for the next hour (3 waiting). Press"));
        screen.click("Light on");
        assert!(screen.shows("Light off: undone."));
        assert!(screen.shows("Light: night (6h/d) · Air: off"));
        screen.click("Light off");
        assert!(screen.shows("Light off: queued for the next hour (3 waiting)."));

        screen.tank.step_hour().unwrap();
        assert!(screen.shows("Light off: done at Day 0 · 00:00."));
        assert!(screen.shows("Light: off · Air: off"));
        assert!(screen.shows("Light on"), "the button now switches it on");

        screen.click("More care…");
        assert_eq!(screen.tap, Some(QuickTap::MoreCare));
        assert!(screen.tank.queued_actions().is_empty());
    }

    #[test]
    fn rejected_quick_care_shows_the_engine_error_until_the_clock_moves() {
        let mut screen = Screen::new(PHONE);
        let full = PlayerAction::AddShrimp { count: 10_000 };
        screen.tank.queue(full.clone()).unwrap();
        let error = screen
            .tank
            .queue(PlayerAction::AddShrimp { count: 5 })
            .unwrap_err();
        screen.click("+5 shrimp");
        assert_eq!(screen.tank.queued_actions(), [full]);
        assert!(screen.shows(&error));
        screen.tank.step_hour().unwrap();
        assert!(!screen.shows(&error));
    }
}
