use eframe::egui::{self, Color32, RichText, Ui};
use egui_plot::{Legend, LegendGrouping, Line, LineStyle, MarkerShape, Plot, Points};
use tank_core::{EventSeverity, SimEvent, TankSnapshot};

use crate::{
    compare::{Comparison, Metric},
    history::{History, Reading},
};

use super::{clock_text, drawing::Drawing, hour_text, ACCENT, ERROR};

/// Label, decimals, unit and value. `None` reads as "Off".
type Row = (
    &'static str,
    usize,
    &'static str,
    fn(&TankSnapshot) -> Option<f64>,
);

const WATER: &[Row] = &[
    ("Water volume", 1, "L", |s| Some(s.water_volume_l)),
    ("Temperature", 1, "°C", |s| Some(s.water_temp_c)),
    ("Ambient temperature", 1, "°C", |s| Some(s.ambient_temp_c)),
    ("pH", 2, "", |s| Some(s.ph)),
    ("KH (alkalinity)", 1, "°dKH", |s| Some(s.kh_d)),
    ("GH (Ca+Mg)", 1, "°dGH", |s| Some(s.gh_d)),
    ("Est. TDS (7-ion)", 0, "mg/L", |s| {
        Some(s.estimated_tds_7_ion_mg_per_l)
    }),
    ("TAN", 3, "mg N/L", |s| Some(s.tan_mg_n_per_l)),
    ("Free NH3-N", 4, "mg NH3-N/L", |s| Some(s.nh3_mg_n_per_l)),
    ("Nitrite", 3, "mg N/L", |s| Some(s.nitrite_mg_n_per_l)),
    ("Nitrate", 3, "mg N/L", |s| Some(s.nitrate_mg_n_per_l)),
    ("Dissolved oxygen", 2, "mg/L", |s| Some(s.do_mg_l)),
];

const SHRIMP: &[Row] = &[
    ("Total shrimp", 0, "", |s| Some(s.total_shrimp_count.into())),
    ("Adults", 0, "", |s| Some(s.adult_shrimp_count.into())),
    ("Sub-adults", 0, "", |s| Some(s.sub_adult_count.into())),
    ("Juveniles", 0, "", |s| Some(s.juveniles_count.into())),
    ("Berried females", 0, "", |s| {
        Some(s.berried_females_count.into())
    }),
    ("Condition index", 2, "", |s| Some(s.shrimp_condition_index)),
    ("Molt stress index", 2, "", |s| {
        Some(s.shrimp_molt_stress_index)
    }),
];

const EQUIPMENT: &[Row] = &[
    ("Photoperiod", 1, "h", |s| Some(s.photoperiod_hours)),
    ("Light intensity", 2, "", |s| Some(s.light_intensity_index)),
    ("Heater", 1, "°C", |s| {
        s.heater_enabled.then_some(s.heater_setpoint_c)
    }),
    ("Aeration", 2, "", |s| {
        s.aeration_enabled.then_some(s.aeration_intensity)
    }),
    ("Filter cleanliness", 2, "", |s| {
        Some(s.filter_cleanliness_index)
    }),
];

const PLANTS: &[Row] = &[
    ("Total plant biomass", 2, "g", |s| {
        Some(s.total_plant_biomass_g)
    }),
    ("FastStem biomass", 2, "g", |s| Some(s.fast_stem_biomass_g)),
    ("Rosette biomass", 2, "g", |s| {
        Some(s.root_feeding_rosette_biomass_g)
    }),
    ("Suspended algae", 2, "g", |s| {
        Some(s.suspended_algae_biomass_g)
    }),
    ("Periphyton", 2, "g", |s| Some(s.periphyton_biomass_g)),
    ("Algae nuisance index", 2, "", |s| {
        Some(s.algae_nuisance_index)
    }),
];

fn number(value: Option<f64>, decimals: usize, unit: &str) -> String {
    let Some(value) = value else {
        return "Off".into();
    };
    let mut text = format!("{value:.decimals$}");
    if let Some(digits) = text.strip_prefix('-').filter(|digits| is_zero(digits)) {
        text = digits.into();
    }
    if unit.is_empty() {
        text
    } else {
        format!("{text} {unit}")
    }
}

fn is_zero(digits: &str) -> bool {
    digits.chars().all(|c| c == '0' || c == '.')
}

/// A signed difference that reads as 0 when it rounds to zero.
fn difference(a: Option<f64>, b: Option<f64>, decimals: usize) -> String {
    let (Some(a), Some(b)) = (a, b) else {
        return "—".into();
    };
    let text = format!("{:+.decimals$}", b - a);
    if is_zero(&text[1..]) {
        "0".into()
    } else {
        text.replace('-', "−")
    }
}

pub fn overview(ui: &mut Ui, s: &TankSnapshot) {
    ui.add_space(6.0);
    let table = |ui: &mut Ui, heading: &str, rows: &[Row]| {
        let rows: Vec<_> = rows
            .iter()
            .map(|&(label, decimals, unit, value)| (label, number(value(s), decimals, unit)))
            .collect();
        table(ui, heading, &rows);
    };
    if ui.available_width() >= 580.0 {
        ui.columns(2, |columns| {
            table(&mut columns[0], "Water", WATER);
            columns[0].add_space(10.0);
            table(&mut columns[0], "Equipment", EQUIPMENT);
            table(&mut columns[1], "Shrimp", SHRIMP);
            columns[1].add_space(10.0);
            table(&mut columns[1], "Plants and algae", PLANTS);
        });
    } else {
        for (heading, rows) in [
            ("Water", WATER),
            ("Shrimp", SHRIMP),
            ("Equipment", EQUIPMENT),
            ("Plants and algae", PLANTS),
        ] {
            table(ui, heading, rows);
            ui.add_space(10.0);
        }
    }
}

fn table(ui: &mut Ui, heading: &str, rows: &[(&str, String)]) {
    ui.heading(RichText::new(heading).color(ACCENT));
    egui::Grid::new(heading)
        .striped(true)
        .num_columns(2)
        .min_row_height(egui::Spacing::default().interact_size.y)
        .spacing([18.0, 6.0])
        .show(ui, |ui| {
            for (label, value) in rows {
                ui.label(*label);
                ui.label(RichText::new(value).strong());
                ui.end_row();
            }
        });
}

/// Rows of A, B and B − A: a four-column grid when wide, label over values when narrow.
fn compare_table(ui: &mut Ui, heading: &str, names: [&str; 2], rows: &[(String, [String; 3])]) {
    ui.heading(RichText::new(heading).color(ACCENT));
    let difference = format!("{} − {}", names[1], names[0]);
    if ui.available_width() < 440.0 {
        for (label, [a, b, d]) in rows {
            ui.label(label.as_str());
            ui.horizontal_wrapped(|ui| {
                for (name, value) in [(names[0], a), (names[1], b), (&*difference, d)] {
                    ui.weak(name);
                    ui.label(RichText::new(value).strong());
                }
            });
            ui.add_space(3.0);
        }
        return;
    }
    egui::Grid::new(heading)
        .striped(true)
        .num_columns(4)
        .min_row_height(egui::Spacing::default().interact_size.y)
        .spacing([18.0, 6.0])
        .show(ui, |ui| {
            ui.weak("");
            for name in [names[0], names[1], &difference] {
                ui.label(RichText::new(name).strong().color(ACCENT));
            }
            ui.end_row();
            for (label, values) in rows {
                ui.label(label.as_str());
                for value in values {
                    ui.label(RichText::new(value).strong());
                }
                ui.end_row();
            }
        });
}

fn with_unit(label: &str, unit: &str) -> String {
    if unit.is_empty() {
        label.into()
    } else {
        format!("{label} ({unit})")
    }
}

fn names(comparison: &Comparison) -> [&str; 2] {
    comparison.sides().each_ref().map(|side| side.name.as_str())
}

fn status(ui: &mut Ui, comparison: &Comparison) {
    for side in comparison.sides() {
        let view = side.tank().snapshot();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&side.name).strong().color(ACCENT));
            ui.label(clock_text(view));
            if let Some(error) = side.stopped() {
                ui.colored_label(ERROR, format!("Stopped: {error}"));
            }
        });
    }
}

pub fn compare_overview(ui: &mut Ui, comparison: &Comparison, drawing: &mut Drawing) {
    ui.add_space(6.0);
    status(ui, comparison);
    drawing.comparison(ui, comparison);
    let [a, b] = comparison
        .sides()
        .each_ref()
        .map(|side| side.tank().snapshot());
    let group = |ui: &mut Ui, (heading, rows): (&str, &[Row])| {
        ui.add_space(10.0);
        let rows: Vec<_> = rows
            .iter()
            .map(|&(label, decimals, unit, value)| {
                let values = [value(a), value(b)];
                (
                    with_unit(label, unit),
                    [
                        number(values[0], decimals, ""),
                        number(values[1], decimals, ""),
                        difference(values[0], values[1], decimals),
                    ],
                )
            })
            .collect();
        compare_table(ui, heading, names(comparison), &rows);
    };
    let [water, shrimp, plants, equipment] = [
        ("Water", WATER),
        ("Shrimp", SHRIMP),
        ("Plants and algae", PLANTS),
        ("Equipment", EQUIPMENT),
    ];
    if ui.available_width() >= 900.0 {
        ui.columns(2, |columns| {
            group(&mut columns[0], water);
            group(&mut columns[0], equipment);
            group(&mut columns[1], shrimp);
            group(&mut columns[1], plants);
        });
    } else {
        for rows in [water, shrimp, plants, equipment] {
            group(ui, rows);
        }
    }
}

pub fn summary(ui: &mut Ui, comparison: &Comparison) {
    ui.add_space(6.0);
    ui.label(format!(
        "Since {}. Final values are the latest readings.",
        hour_text(comparison.start_hour())
    ));
    status(ui, comparison);
    ui.add_space(8.0);
    let rows: Vec<_> = Metric::ALL
        .iter()
        .map(|&metric| {
            let (_, label, unit, decimals) = metric.info();
            let [a, b] = comparison
                .sides()
                .each_ref()
                .map(|side| side.metric(metric));
            let value =
                |value: Option<f64>| value.map_or("—".into(), |v| number(Some(v), decimals, ""));
            (
                with_unit(label, unit),
                [value(a), value(b), difference(a, b, decimals)],
            )
        })
        .collect();
    compare_table(ui, "Summary", names(comparison), &rows);
    ui.add_space(8.0);
    ui.weak("Survival counts living and removed shrimp against those present, added or hatched since the start.");
}

/// Newest first. A nonempty tag names the side.
pub fn events<'a>(ui: &mut Ui, events: impl Iterator<Item = (&'a str, &'a SimEvent)>) {
    ui.heading("Tank events");
    let mut empty = true;
    for (tag, event) in events {
        empty = false;
        let (severity, color) = match event.severity {
            EventSeverity::Info => ("Info", Color32::LIGHT_GRAY),
            EventSeverity::Warning => ("Warning", Color32::GOLD),
            EventSeverity::Critical => ("Critical", ERROR),
        };
        ui.horizontal_wrapped(|ui| {
            if !tag.is_empty() {
                ui.label(RichText::new(tag).strong().color(ACCENT));
            }
            ui.weak(format!("Day {} · {:02}:00", event.day, event.hour));
            ui.colored_label(color, severity);
        });
        ui.label(&event.summary);
        ui.separator();
    }
    if empty {
        ui.label("No events yet.");
    }
}

pub fn compare_events(ui: &mut Ui, comparison: &Comparison) {
    let start = comparison.start_hour();
    let mut tagged: Vec<_> = comparison
        .sides()
        .iter()
        .enumerate()
        .flat_map(|(index, side)| {
            side.events_since(start)
                .enumerate()
                .map(move |(order, event)| (index, order, side.name.as_str(), event))
        })
        .collect();
    // Newest first; within one hour, A before B and each side in log order.
    tagged.sort_by_key(|&(index, order, _, event)| {
        (std::cmp::Reverse((event.day, event.hour)), index, order)
    });
    ui.weak(format!("Events since {} on each side.", hour_text(start)));
    events(
        ui,
        tagged.into_iter().map(|(_, _, tag, event)| (tag, event)),
    );
}

/// Name prefix and history. A second source is side B, drawn lighter and dashed.
pub type Source<'a> = (&'a str, &'a History);

type Series = (&'static str, Color32, fn(&Reading) -> f64);

const CHARTS: [(&str, &[Series]); 4] = [
    (
        "Nitrogen (mg N/L)",
        &[
            ("TAN", ACCENT, |r| r.nitrogen[0]),
            ("Nitrite", Color32::LIGHT_RED, |r| r.nitrogen[1]),
            ("Nitrate", Color32::LIGHT_BLUE, |r| r.nitrogen[2]),
        ],
    ),
    ("pH", &[("pH", ACCENT, |r| r.ph)]),
    (
        "Temperature (°C)",
        &[("Temperature", Color32::GOLD, |r| r.temperature)],
    ),
    (
        "Shrimp count",
        &[("Shrimp", Color32::LIGHT_BLUE, |r| r.shrimp)],
    ),
];

pub fn history(ui: &mut Ui, sources: &[Source], narrow: bool) {
    for (title, series) in CHARTS {
        chart(ui, sources, narrow, title, series);
    }
}

pub fn compare_history(ui: &mut Ui, comparison: &Comparison, narrow: bool) {
    let [a, b] = comparison.sides();
    let sources = [
        (a.name.as_str(), a.tank().history()),
        (b.name.as_str(), b.tank().history()),
    ];
    ui.weak("Side B is dashed. Care actions are marked below the charts.");
    history(ui, &sources, narrow);
    ui.heading("Care actions");
    let plot = Plot::new("Care actions")
        .width(ui.available_width())
        .height(90.0)
        .x_axis_label("Day")
        .allow_scroll(false)
        .show_axes([true, false])
        .include_y(-0.5)
        .include_y(1.5)
        .legend(legend());
    show_plot(ui, narrow, |ui| {
        plot.show(ui, |plot| {
            for (row, side) in [a, b].into_iter().enumerate() {
                let points: Vec<_> = side
                    .markers()
                    .iter()
                    .map(|marker| [marker.hour as f64 / 24.0, 1.0 - row as f64])
                    .collect();
                let color = if row == 0 {
                    ACCENT
                } else {
                    lighter(Color32::LIGHT_RED)
                };
                plot.points(
                    Points::new(format!("{} care", side.name), points)
                        .id(egui::Id::new(("care", row)))
                        .color(color)
                        .shape(MarkerShape::Diamond)
                        .radius(4.0),
                );
            }
        })
    });
    ui.add_space(6.0);
}

/// Show a plot. egui_plot's axis strips always sense drags, so on touch
/// layouts the plot is drawn disabled, at full opacity, and every swipe
/// scrolls the page.
fn show_plot<R>(ui: &mut Ui, narrow: bool, show: impl FnOnce(&mut Ui) -> R) {
    ui.scope(|ui| {
        if narrow {
            ui.visuals_mut().disabled_alpha = 1.0;
            ui.disable();
        }
        show(ui);
    });
}

/// Legend entries follow item ids, which name sides by position, so two
/// sides with the same name still get one entry each.
fn legend() -> Legend {
    Legend::default().grouping(LegendGrouping::ById)
}

fn lighter(color: Color32) -> Color32 {
    color.lerp_to_gamma(Color32::WHITE, 0.45)
}

fn chart(ui: &mut Ui, sources: &[Source], narrow: bool, title: &str, series: &[Series]) {
    ui.heading(title);
    // Plot memory holds hidden legend entries, so the single-tank and
    // comparison charts each keep their own.
    let chart = Plot::new((title, sources.len()))
        .width(ui.available_width())
        // Leave room beside the longer legend when both sides are drawn.
        .height(if sources.len() > 1 { 220.0 } else { 160.0 })
        .x_axis_label("Day")
        .allow_scroll(false)
        .legend(legend());
    show_plot(ui, narrow, |ui| {
        chart.show(ui, |plot| {
            for (side, &(prefix, history)) in sources.iter().enumerate() {
                let dashed = side == 1;
                for &(name, color, value) in series {
                    let id = egui::Id::new((title, name, side));
                    let name = if prefix.is_empty() {
                        name.to_owned()
                    } else {
                        format!("{prefix} · {name}")
                    };
                    let color = if dashed { lighter(color) } else { color };
                    let data: Vec<_> = history
                        .points()
                        .map(|point| [point.hour as f64 / 24.0, value(point)])
                        .collect();
                    if data.len() == 1 {
                        plot.points(Points::new(name, data).id(id).color(color).radius(4.0));
                    } else {
                        let line = Line::new(name, data).id(id).color(color).width(2.0);
                        plot.line(if dashed {
                            line.style(LineStyle::dashed_loose())
                        } else {
                            line
                        });
                    }
                }
            }
        })
    });
    ui.add_space(6.0);
}
