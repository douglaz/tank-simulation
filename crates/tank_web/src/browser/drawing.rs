//! The live side view of the tank that heads the Overview.

use std::{f32::consts::TAU, time::Duration};

use eframe::egui::{
    self,
    epaint::{shape_transform::adjust_colors, Mesh},
    pos2, vec2, Color32, Painter, Pos2, Rect, RichText, Shape, Stroke, Ui, WidgetInfo, WidgetType,
};
use tank_core::{PlantGuild, SubstrateKind};

use crate::{
    compare::Comparison,
    model::Tank,
    scene::{self, Layout, Motion, PlantSpot, Scene},
};

/// The hood and stand share this colour and nothing else uses it, so a test
/// can find the drawing on a screenshot.
const WOOD: Color32 = Color32::from_rgb(74, 52, 38);
const HOOD: f32 = 0.08;
const STAND: f32 = 0.1;
const FRAME_INTERVAL: Duration = Duration::from_millis(33);
/// Space beside a drawing for its controls and description.
const SIDE_TEXT: f32 = 230.0;
const STRESS: Color32 = Color32::GOLD;

pub struct Drawing {
    reduce_motion: bool,
    show_text: bool,
    /// Each played hour redraws the tank, so it holds still while playing
    /// rather than repainting between hours as well.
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

    pub fn end_frame(&mut self, ctx: &egui::Context) {
        if !self.visible {
            self.motion.advance(ctx.input(|input| input.time), false);
        }
    }

    fn moving(&self) -> bool {
        !self.reduce_motion && !self.playing
    }

    /// The tank's drawing with its controls and, where there is room, its description.
    pub fn single(&mut self, ui: &mut Ui, tank: &Tank) {
        let scene = Scene::new(tank);
        let description = scene::describe(&scene, tank.snapshot());
        ui.add_space(6.0);
        let size = drawing_size(ui, &scene, ui.available_width());
        if ui.available_width() >= size.x + SIDE_TEXT {
            ui.horizontal_top(|ui| {
                self.paint(ui, &scene, size);
                ui.vertical(|ui| {
                    self.controls(ui, &description);
                    caption(ui, &scene);
                    ui.weak(&description);
                });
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
        paint(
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

/// Paint `scene` into `rect` at animation time `t` seconds.
fn paint(painter: &Painter, rect: Rect, scene: &Scene, layout: &Layout, t: f64) {
    let total = 1.0 + HOOD + STAND;
    let tank_height = rect.height() / total;
    let glass = Rect::from_min_max(
        pos2(rect.left(), rect.top() + tank_height * HOOD),
        pos2(rect.right(), rect.bottom() - tank_height * STAND),
    );
    let surface = glass.bottom() - glass.height() * scene.water_level;
    let floor = glass.bottom()
        - (glass.height() * scene.substrate_depth).max(if scene.substrate.is_some() {
            3.0
        } else {
            0.0
        });
    let water = Rect::from_min_max(pos2(glass.left(), surface), glass.right_bottom());
    let night = if scene.lights_on { 0.0 } else { NIGHT_SHADE };
    let view = View {
        painter,
        dry: Pen {
            painter,
            haze: (Color32::TRANSPARENT, 0.0),
            night,
        },
        wet: Pen {
            painter,
            haze: (rgb(scene.murk_rgb), 0.75 * scene.murk),
            night,
        },
        glass,
        water,
        floor,
        t,
        scene,
        layout,
    };
    view.background();
    view.substrate();
    view.plants();
    view.equipment();
    view.food();
    view.shrimp();
    view.particles();
    view.frame(rect, tank_height);
}

struct View<'a> {
    /// The hood, stand, surface and glass, drawn as they are.
    painter: &'a Painter,
    /// The air above the water and the substrate.
    dry: Pen<'a>,
    /// Everything in the water.
    wet: Pen<'a>,
    glass: Rect,
    water: Rect,
    /// Top of the substrate.
    floor: f32,
    t: f64,
    scene: &'a Scene,
    layout: &'a Layout,
}

/// Night darkens everything behind the glass by this share, towards [`NIGHT`].
const NIGHT_SHADE: f32 = 120.0 / 255.0;
const NIGHT: Color32 = Color32::from_rgb(4, 13, 38);

/// Draws shapes with the haze and the night applied to their colours.
/// Laying them over the drawing as translucent layers looks the same but
/// costs a fill of the whole area on every repaint.
struct Pen<'a> {
    painter: &'a Painter,
    /// Haze colour and how far colours move towards it.
    haze: (Color32, f32),
    night: f32,
}

/// Move `color` a share `amount` towards `target`, as a layer of `target`
/// with that opacity on top would. A translucent shape only fades, since the
/// layer's own colour already reaches the shapes behind it.
fn toward(color: Color32, target: Color32, amount: f32) -> Color32 {
    if amount <= 0.0 {
        color
    } else if color.a() == u8::MAX {
        color.lerp_to_gamma(target, amount)
    } else {
        color.gamma_multiply(1.0 - amount)
    }
}

impl Pen<'_> {
    fn add(&self, shape: impl Into<Shape>) {
        let mut shape = shape.into();
        let ((haze, murk), night) = (self.haze, self.night);
        adjust_colors(&mut shape, move |color| {
            *color = toward(toward(*color, haze, murk), NIGHT, night);
        });
        self.painter.add(shape);
    }

    fn rect_filled(&self, rect: Rect, corner: f32, color: Color32) {
        self.add(Shape::rect_filled(rect, corner, color));
    }

    fn circle_filled(&self, center: Pos2, radius: f32, color: Color32) {
        self.add(Shape::circle_filled(center, radius, color));
    }

    fn circle_stroke(&self, center: Pos2, radius: f32, stroke: Stroke) {
        self.add(Shape::circle_stroke(center, radius, stroke));
    }

    fn line_segment(&self, points: [Pos2; 2], stroke: Stroke) {
        self.add(Shape::line_segment(points, stroke));
    }
}

fn rgb([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

impl View<'_> {
    fn x(&self, fraction: f32) -> f32 {
        self.glass.left() + self.glass.width() * fraction
    }

    fn depth(&self) -> f32 {
        (self.floor - self.water.top()).max(1.0)
    }

    fn background(&self) {
        let brightness = if self.scene.lights_on {
            0.65 + 0.35 * self.scene.light
        } else {
            1.0
        };
        let (top, bottom) = if self.scene.lights_on {
            ([76, 166, 204], [28, 98, 134])
        } else {
            ([34, 70, 104], [16, 40, 66])
        };
        // Algae film on the glass tints the whole water body. Each layer
        // over the full drawing costs a fill on every repaint, so the tint
        // goes into the water's own colours.
        let algae = self.scene.glass_algae;
        let green = Color32::from_rgb(70, 130, 40);
        let shade = |color: [u8; 3]| {
            rgb(color.map(|c| (f32::from(c) * brightness) as u8)).lerp_to_gamma(green, 0.3 * algae)
        };
        let air = Rect::from_min_max(
            self.glass.left_top(),
            pos2(self.glass.right(), self.water.top()),
        );
        self.dry
            .rect_filled(air, 0.0, Color32::from_rgb(24, 36, 42));
        let mut mesh = Mesh::default();
        for (y, color) in [(self.water.top(), top), (self.floor, bottom)] {
            mesh.colored_vertex(pos2(self.water.left(), y), shade(color));
            mesh.colored_vertex(pos2(self.water.right(), y), shade(color));
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 2, 3);
        self.wet.add(mesh);
        if self.scene.lights_on {
            // Soft light shafts from the hood.
            for (index, x) in [0.18_f32, 0.46, 0.74].into_iter().enumerate() {
                let sway = 0.01 * (self.t * 0.3 + index as f64).sin() as f32;
                let top = self.x(x + sway);
                let spread = self.glass.width() * 0.07;
                self.wet.add(Shape::convex_polygon(
                    vec![
                        pos2(top - spread * 0.5, self.water.top()),
                        pos2(top + spread * 0.5, self.water.top()),
                        pos2(top + spread * 1.4, self.floor),
                        pos2(top - spread * 0.2, self.floor),
                    ],
                    Color32::from_white_alpha((14.0 * self.scene.light + 6.0) as u8),
                    Stroke::NONE,
                ));
            }
        }
        if algae > 0.0 {
            // Thicker towards the side panes, fading into the water.
            let edge = green.gamma_multiply(0.2 + 0.5 * algae);
            let reach = self.glass.width() * (0.04 + 0.1 * algae);
            for (from, to) in [
                (self.water.left(), self.water.left() + reach),
                (self.water.right(), self.water.right() - reach),
            ] {
                let mut mesh = Mesh::default();
                for x in [from, to] {
                    let color = if x == from {
                        edge
                    } else {
                        Color32::TRANSPARENT
                    };
                    mesh.colored_vertex(pos2(x, self.water.top()), color);
                    mesh.colored_vertex(pos2(x, self.floor), color);
                }
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(1, 2, 3);
                self.wet.add(mesh);
            }
        }
    }

    fn substrate(&self) {
        let Some(kind) = self.scene.substrate else {
            return;
        };
        let (base, grain, count, size) = match kind {
            SubstrateKind::InertSand => ([196, 178, 138], [150, 130, 96], 90, 0.006),
            SubstrateKind::InertGravel => ([112, 110, 104], [160, 152, 140], 70, 0.014),
            SubstrateKind::ActivePlanted => ([52, 40, 34], [30, 24, 20], 90, 0.008),
            SubstrateKind::CoarsePorous => ([120, 68, 56], [80, 44, 38], 55, 0.018),
        };
        let bed = Rect::from_min_max(
            pos2(self.glass.left(), self.floor),
            self.glass.right_bottom(),
        );
        let mut top = Vec::with_capacity(25);
        for step in 0..=24 {
            let x = step as f32 / 24.0;
            let bump = (x * 13.0 + self.layout.rosettes[0].phase).sin() * 0.6
                + (x * 5.0 + self.layout.stems[0].phase).sin();
            top.push(pos2(
                self.x(x),
                self.floor - bump * bed.height().min(6.0) * 0.25,
            ));
        }
        // The rippled top is not convex, so draw the bed and then the ripples.
        self.dry.rect_filled(bed, 0.0, rgb(base));
        self.dry.add(Shape::line(top, Stroke::new(1.5, rgb(base))));
        let radius = (self.glass.width() * size).max(0.8);
        for g in self.layout.grains.iter().take(count) {
            let center = pos2(self.x(g.x), bed.top() + bed.height() * g.depth);
            let color = rgb(base).lerp_to_gamma(rgb(grain), 0.4 + 0.6 * g.shade);
            self.dry
                .circle_filled(center, radius * (0.6 + 0.8 * g.size), color);
        }
    }

    fn plants(&self) {
        for plant in &self.scene.plants {
            let color = Color32::from_rgb(64, 168, 76)
                .lerp_to_gamma(Color32::from_rgb(150, 120, 60), 1.0 - plant.health);
            match plant.guild {
                PlantGuild::FastStem => {
                    for spot in &self.layout.stems {
                        self.stem(spot, plant.size, color);
                    }
                }
                PlantGuild::RootFeedingRosette => {
                    for spot in &self.layout.rosettes {
                        self.rosette(spot, plant.size, color.gamma_multiply(0.85));
                    }
                }
            }
        }
    }

    fn sway(&self, phase: f32) -> f32 {
        let current = 0.3 + self.scene.filter.unwrap_or(0.0);
        0.05 * current * (self.t * 0.8 + f64::from(phase)).sin() as f32
    }

    /// The point a fraction `f` up a stem of the given guild size.
    fn stem_point(&self, spot: &PlantSpot, size: f32, f: f32) -> Pos2 {
        let height = self.depth() * 0.95 * (0.12 + 0.88 * size) * spot.scale;
        let lean = self.sway(spot.phase);
        pos2(
            self.x(spot.x) + height * lean * f * f * 4.0,
            self.floor - height * f,
        )
    }

    fn stem(&self, spot: &PlantSpot, size: f32, color: Color32) {
        let height = self.depth() * 0.95 * (0.12 + 0.88 * size) * spot.scale;
        let segments = ((height / 7.0) as usize).clamp(2, 40);
        let point = |i: usize| self.stem_point(spot, size, i as f32 / segments as f32);
        let points: Vec<Pos2> = (0..=segments).map(point).collect();
        let darker = color.gamma_multiply(0.75);
        self.wet.add(Shape::line(
            points,
            Stroke::new((height / 60.0).clamp(1.0, 2.5), darker),
        ));
        let leaf = (height / segments as f32).clamp(3.0, 9.0) * 1.1;
        for i in 1..=segments {
            let at = point(i);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let center = pos2(at.x + side * leaf * 0.7, at.y + leaf * 0.15);
            // A six-sided leaf tessellates to a fraction of an ellipse's vertices.
            let (long, wide) = (leaf * 0.75, leaf * 0.3);
            self.wet.add(Shape::convex_polygon(
                vec![
                    center + vec2(-long, 0.0),
                    center + vec2(-long * 0.3, -wide),
                    center + vec2(long * 0.3, -wide),
                    center + vec2(long, 0.0),
                    center + vec2(long * 0.3, wide),
                    center + vec2(-long * 0.3, wide),
                ],
                color,
                Stroke::NONE,
            ));
        }
    }

    fn rosette(&self, spot: &PlantSpot, size: f32, color: Color32) {
        let length = self.depth() * 0.5 * (0.15 + 0.85 * size) * spot.scale;
        let base = pos2(self.x(spot.x), self.floor + 1.0);
        let lean = self.sway(spot.phase);
        for leaf in 0..7 {
            let angle = (-60.0 + 20.0 * leaf as f32).to_radians() + lean * 0.5;
            let tip = base + vec2(angle.sin(), -angle.cos()) * length;
            let across = vec2(angle.cos(), angle.sin()) * length * 0.16;
            let middle = base + (tip - base) * 0.55;
            self.wet.add(Shape::convex_polygon(
                vec![base, middle + across, tip, middle - across],
                if leaf % 2 == 0 {
                    color
                } else {
                    color.gamma_multiply(0.85)
                },
                Stroke::NONE,
            ));
        }
    }

    fn equipment(&self) {
        let depth = self.depth();
        if let Some(flow) = self.scene.filter {
            let width = self.glass.width() * 0.07;
            let body = Rect::from_min_size(
                pos2(self.glass.right() - width - 3.0, self.water.top() - 4.0),
                vec2(width, depth * 0.45),
            );
            self.wet
                .rect_filled(body, 2.0, Color32::from_rgb(52, 62, 66));
            for slot in 1..5 {
                let y = body.top() + body.height() * (0.45 + 0.1 * slot as f32);
                self.wet.line_segment(
                    [pos2(body.left() + 3.0, y), pos2(body.right() - 3.0, y)],
                    Stroke::new(1.0, Color32::from_rgb(30, 38, 40)),
                );
            }
            // Outflow streaks moving away from the spout.
            let spout = pos2(body.left(), body.top() + 8.0);
            let reach = self.glass.width() * (0.15 + 0.35 * flow);
            for streak in 0..6 {
                let progress = (self.t * (0.3 + 0.9 * f64::from(flow)) + f64::from(streak) / 6.0)
                    .fract() as f32;
                let x = spout.x - reach * progress;
                let y = spout.y + depth * 0.04 * (streak as f32 * 1.7).sin() + progress * 6.0;
                let fade = (1.0 - progress) * (0.25 + 0.6 * flow);
                self.wet.line_segment(
                    [pos2(x, y), pos2(x + 8.0 + 6.0 * flow, y)],
                    Stroke::new(1.2, Color32::from_white_alpha((150.0 * fade) as u8)),
                );
            }
        }
        if let Some(intensity) = self.scene.aeration {
            let stone = pos2(self.x(0.06), self.floor - 3.0);
            self.wet.rect_filled(
                Rect::from_center_size(stone, vec2(12.0, 5.0)),
                2.0,
                Color32::from_rgb(150, 150, 150),
            );
            let count = (6.0 + 14.0 * intensity) as usize;
            let rise = stone.y - self.water.top();
            for bubble in 0..count {
                let progress = (self.t * (0.25 + 0.25 * f64::from(intensity))
                    + bubble as f64 / count as f64)
                    .fract() as f32;
                let wobble = (progress * 18.0 + bubble as f32).sin() * 3.0;
                let center = pos2(stone.x + wobble, stone.y - rise * progress);
                self.wet.circle_stroke(
                    center,
                    1.5 + 1.5 * progress,
                    Stroke::new(1.0, Color32::from_white_alpha(170)),
                );
            }
        }
    }

    fn food(&self) {
        let fed = self.scene.fed;
        if fed > 0.0 {
            // Pellets sink with the hours since the feed, then settle on the
            // substrate as the cue fades.
            for (index, particle) in self.layout.particles.iter().take(12).enumerate() {
                let fall = scene::pellet_fall(fed, particle[1], self.t);
                let x = self.x(0.3 + 0.4 * particle[0]);
                let y = self.water.top() + (self.depth() - 2.0) * fall;
                let color = Color32::from_rgb(150, 92, 50);
                self.wet.circle_filled(
                    pos2(x + (index as f32).sin() * 2.0, y),
                    1.8,
                    color.gamma_multiply(0.4 + 0.6 * fed),
                );
            }
        }
        let fresh = self.scene.water_changed;
        if fresh > 0.0 {
            // A swirl of fresh water pouring in near the surface.
            let center = pos2(self.x(0.38), self.water.top() + self.depth() * 0.35);
            let color = Color32::from_rgb(200, 240, 255).gamma_multiply(0.5 * fresh);
            for ring in 0..3 {
                let radius = self.depth() * (0.08 + 0.07 * ring as f32);
                let start = (self.t * 0.6 + f64::from(ring) * 2.1) % std::f64::consts::TAU;
                let points = (0..=16)
                    .map(|step| {
                        let angle = start as f32 + step as f32 / 16.0 * TAU * 0.7;
                        center + vec2(angle.cos() * radius * 1.6, angle.sin() * radius)
                    })
                    .collect();
                self.wet.add(Shape::line(points, Stroke::new(2.0, color)));
            }
            self.wet.line_segment(
                [pos2(center.x, self.water.top()), center],
                Stroke::new(4.0, color),
            );
        }
    }

    fn shrimp(&self) {
        let scene = self.scene;
        let adult = (self.glass.width() * 0.065).clamp(9.0, 30.0);
        let pace = if scene.sluggish() { 0.25 } else { 1.0 };
        let stems = scene
            .plants
            .iter()
            .find(|plant| plant.guild == PlantGuild::FastStem && plant.size > 0.1);
        let stages = std::iter::repeat_n((1.0, true), scene.shrimp.berried as usize)
            .chain(std::iter::repeat_n(
                (1.0, false),
                (scene.shrimp.adults - scene.shrimp.berried) as usize,
            ))
            .chain(std::iter::repeat_n(
                (0.72, false),
                scene.shrimp.sub_adults as usize,
            ))
            .chain(std::iter::repeat_n(
                (0.48, false),
                scene.shrimp.juveniles as usize,
            ));
        for ((scale, berried), spot) in stages.zip(&self.layout.shrimp) {
            let length = adult * scale;
            let (at, left) = match stems.filter(|_| spot.lift > 0.0) {
                // Climbing a stem, slowly, part way up.
                Some(plant) => {
                    let stem = &self.layout.stems[(spot.home * scene::STEMS as f32) as usize];
                    let climb = spot.lift
                        * (1.0 + 0.15 * (self.t * f64::from(spot.speed * pace)).sin() as f32);
                    let left = spot.phase > std::f32::consts::PI;
                    let side = if left { 1.0 } else { -1.0 };
                    let on = self.stem_point(stem, plant.size, climb.min(0.9));
                    (on + vec2(side * length * 0.35, 0.0), left)
                }
                None => {
                    let (x, left) = scene::shrimp_pose(spot, self.t, pace);
                    (pos2(self.x(x), self.floor - length * 0.25), left)
                }
            };
            let color = if scene.sluggish() {
                Color32::from_rgb(178, 120, 108)
            } else {
                Color32::from_rgb(214, 62, 44)
            };
            let bob = (self.t * 3.0 * f64::from(pace) + f64::from(spot.phase)).sin() as f32 * 0.06;
            self.one_shrimp(at, length, left, color, berried, bob, 1.0);
        }
        for (dead, x) in scene.dead.iter().zip(self.layout.dead) {
            let length = adult * 0.9;
            let at = pos2(self.x(x), self.floor - length * 0.12);
            let color = Color32::from_rgb(236, 210, 196);
            self.one_shrimp(at, length, x > 0.5, color, false, 0.0, -dead.opacity);
        }
    }

    /// A side-view shrimp centred on `at`. A negative `opacity` draws it
    /// on its back, as a dead shrimp.
    #[allow(clippy::too_many_arguments)]
    fn one_shrimp(
        &self,
        at: Pos2,
        length: f32,
        left: bool,
        color: Color32,
        berried: bool,
        bob: f32,
        opacity: f32,
    ) {
        let flip = if left { -1.0 } else { 1.0 };
        let upside = if opacity < 0.0 { -1.0 } else { 1.0 };
        let color = color.gamma_multiply(opacity.abs());
        let p = |x: f32, y: f32| at + vec2(x * flip * length, (y + bob * x) * upside * length);
        // Abdomen segments arching down to the tail, then the carapace.
        let segments = [
            (-0.32, 0.02, 0.1),
            (-0.2, -0.04, 0.12),
            (-0.06, -0.07, 0.14),
        ];
        let tail = [p(-0.5, 0.1), p(-0.4, 0.02), p(-0.38, 0.14)];
        self.wet
            .add(Shape::convex_polygon(tail.to_vec(), color, Stroke::NONE));
        for (x, y, r) in segments {
            self.wet.circle_filled(p(x, y), r * length, color);
        }
        self.wet.add(Shape::ellipse_filled(
            p(0.14, -0.06),
            vec2(0.22 * length, 0.13 * length),
            color,
        ));
        if berried {
            let eggs = Color32::from_rgb(214, 196, 70).gamma_multiply(opacity.abs());
            for (x, y) in [(-0.16, 0.08), (-0.06, 0.09), (-0.11, 0.13), (0.0, 0.06)] {
                self.wet.circle_filled(p(x, y), 0.055 * length, eggs);
            }
        }
        let thin = Stroke::new((length / 18.0).max(0.6), color);
        for leg in 0..4 {
            let x = -0.08 + 0.08 * leg as f32;
            self.wet.line_segment([p(x, 0.02), p(x - 0.03, 0.16)], thin);
        }
        self.wet.line_segment([p(0.32, -0.1), p(0.48, -0.16)], thin);
        for (bend, reach) in [(-0.3, 0.9), (-0.2, 0.75)] {
            self.wet.add(Shape::line(
                vec![p(0.3, -0.1), p(0.6, bend), p(reach, bend - 0.12)],
                Stroke::new((length / 30.0).max(0.5), color.gamma_multiply(0.8)),
            ));
        }
        self.wet.circle_filled(
            p(0.3, -0.1),
            (0.035 * length).max(0.8),
            Color32::from_black_alpha((220.0 * opacity.abs()) as u8),
        );
    }

    /// Particles suspended in the haze. The haze itself tints every
    /// shape in the water as it is drawn.
    fn particles(&self) {
        let murk = self.scene.murk;
        let color = rgb(self.scene.murk_rgb).lerp_to_gamma(Color32::WHITE, 0.3);
        let count = (murk * scene::MAX_PARTICLES as f32).round() as usize;
        for particle in self.layout.particles.iter().take(count) {
            let drift = (self.t * 0.02 + f64::from(particle[2])).fract() as f32;
            let pos = pos2(
                self.x((particle[0] + drift * 0.1).fract()),
                self.water.top() + self.depth() * particle[1],
            );
            self.dry.circle_filled(pos, 1.2, color);
        }
    }

    fn frame(&self, outer: Rect, tank_height: f32) {
        let hood = Rect::from_min_max(outer.left_top(), pos2(outer.right(), self.glass.top()));
        let stand = Rect::from_min_max(
            pos2(outer.left(), self.glass.bottom()),
            outer.right_bottom(),
        );
        self.painter.rect_filled(hood, 2.0, WOOD);
        self.painter.rect_filled(stand, 2.0, WOOD);
        if self.scene.lights_on {
            let glow = Rect::from_min_size(
                self.glass.left_top(),
                vec2(self.glass.width(), (tank_height * 0.03).max(2.0)),
            );
            let warm = Color32::from_rgb(255, 240, 196);
            self.painter
                .rect_filled(glow, 0.0, warm.gamma_multiply(0.4 + 0.5 * self.scene.light));
        }
        if self.scene.shrimp.hidden > 0 {
            let text = format!("+{}", self.scene.shrimp.hidden);
            let font = egui::FontId::proportional((self.glass.height() * 0.09).clamp(10.0, 14.0));
            let at = pos2(self.glass.left() + 4.0, self.water.top() + 3.0);
            let galley = self.painter.layout_no_wrap(text, font, Color32::WHITE);
            let back = Rect::from_min_size(at, galley.size()).expand2(vec2(3.0, 1.0));
            self.painter
                .rect_filled(back, 3.0, Color32::from_black_alpha(140));
            self.painter.galley(at, galley, Color32::WHITE);
        }
        // Water surface with a small ripple where the filter or air moves it.
        let ripple = self
            .scene
            .filter
            .unwrap_or(0.0)
            .max(self.scene.aeration.unwrap_or(0.0));
        let surface: Vec<Pos2> = (0..=32)
            .map(|step| {
                let x = step as f32 / 32.0;
                let wave = scene::surface_ripple(self.t, x) * ripple * 1.2;
                pos2(self.x(x), self.water.top() + wave)
            })
            .collect();
        self.painter.add(Shape::line(
            surface,
            Stroke::new(1.5, Color32::from_rgba_unmultiplied(210, 240, 250, 150)),
        ));
        let glass = Color32::from_rgba_unmultiplied(190, 225, 235, 170);
        self.painter.rect_stroke(
            self.glass,
            0.0,
            Stroke::new(1.5, glass),
            egui::StrokeKind::Inside,
        );
        self.painter.line_segment(
            [
                pos2(self.x(0.82), self.glass.top() + 4.0),
                pos2(self.x(0.9), self.glass.bottom() - 4.0),
            ],
            Stroke::new(3.0, Color32::from_white_alpha(14)),
        );
    }
}
