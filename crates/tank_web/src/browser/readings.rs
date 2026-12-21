use eframe::egui::{self, Color32, RichText, Ui};
use egui_plot::{Legend, Line, Plot, Points};
use tank_core::{EventSeverity, SimEvent, TankSnapshot};

use crate::history::{History, Reading};

use super::{ACCENT, ERROR};

pub fn overview(ui: &mut Ui, s: &TankSnapshot) {
    ui.add_space(6.0);
    if ui.available_width() >= 580.0 {
        ui.columns(2, |columns| {
            water(&mut columns[0], s);
            columns[0].add_space(10.0);
            equipment(&mut columns[0], s);
            shrimp(&mut columns[1], s);
            columns[1].add_space(10.0);
            plants(&mut columns[1], s);
        });
    } else {
        water(ui, s);
        ui.add_space(10.0);
        shrimp(ui, s);
        ui.add_space(10.0);
        equipment(ui, s);
        ui.add_space(10.0);
        plants(ui, s);
    }
}

fn water(ui: &mut Ui, s: &TankSnapshot) {
    table(
        ui,
        "Water",
        &[
            ("Water volume", format!("{:.1} L", s.water_volume_l)),
            ("Temperature", format!("{:.1} °C", s.water_temp_c)),
            ("Ambient temperature", format!("{:.1} °C", s.ambient_temp_c)),
            ("pH", format!("{:.2}", s.ph)),
            ("KH (alkalinity)", format!("{:.1} °dKH", s.kh_d)),
            ("GH (Ca+Mg)", format!("{:.1} °dGH", s.gh_d)),
            (
                "Est. TDS (7-ion)",
                format!("{:.0} mg/L", s.estimated_tds_7_ion_mg_per_l),
            ),
            ("TAN", format!("{:.3} mg N/L", s.tan_mg_n_per_l)),
            ("Free NH3-N", format!("{:.4} mg NH3-N/L", s.nh3_mg_n_per_l)),
            ("Nitrite", format!("{:.3} mg N/L", s.nitrite_mg_n_per_l)),
            ("Nitrate", format!("{:.3} mg N/L", s.nitrate_mg_n_per_l)),
            ("Dissolved oxygen", format!("{:.2} mg/L", s.do_mg_l)),
        ],
    );
}

fn shrimp(ui: &mut Ui, s: &TankSnapshot) {
    table(
        ui,
        "Shrimp",
        &[
            ("Total shrimp", s.total_shrimp_count.to_string()),
            ("Adults", s.adult_shrimp_count.to_string()),
            ("Sub-adults", s.sub_adult_count.to_string()),
            ("Juveniles", s.juveniles_count.to_string()),
            ("Berried females", s.berried_females_count.to_string()),
            (
                "Condition index",
                format!("{:.2}", s.shrimp_condition_index),
            ),
            (
                "Molt stress index",
                format!("{:.2}", s.shrimp_molt_stress_index),
            ),
        ],
    );
}

fn equipment(ui: &mut Ui, s: &TankSnapshot) {
    table(
        ui,
        "Equipment",
        &[
            ("Photoperiod", format!("{:.1} h", s.photoperiod_hours)),
            ("Light intensity", format!("{:.2}", s.light_intensity_index)),
            (
                "Heater",
                if s.heater_enabled {
                    format!("{:.1} °C", s.heater_setpoint_c)
                } else {
                    "Off".into()
                },
            ),
            (
                "Aeration",
                if s.aeration_enabled {
                    format!("{:.2}", s.aeration_intensity)
                } else {
                    "Off".into()
                },
            ),
            (
                "Filter cleanliness",
                format!("{:.2}", s.filter_cleanliness_index),
            ),
        ],
    );
}

fn plants(ui: &mut Ui, s: &TankSnapshot) {
    table(
        ui,
        "Plants and algae",
        &[
            (
                "Total plant biomass",
                format!("{:.2} g", s.total_plant_biomass_g),
            ),
            (
                "FastStem biomass",
                format!("{:.2} g", s.fast_stem_biomass_g),
            ),
            (
                "Rosette biomass",
                format!("{:.2} g", s.root_feeding_rosette_biomass_g),
            ),
            (
                "Suspended algae",
                format!("{:.2} g", s.suspended_algae_biomass_g),
            ),
            ("Periphyton", format!("{:.2} g", s.periphyton_biomass_g)),
            (
                "Algae nuisance index",
                format!("{:.2}", s.algae_nuisance_index),
            ),
        ],
    );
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

pub fn events(ui: &mut Ui, events: &[SimEvent]) {
    ui.heading("Tank events");
    if events.is_empty() {
        ui.label("No events yet.");
    }
    for event in events.iter().rev() {
        let (severity, color) = match event.severity {
            EventSeverity::Info => ("Info", Color32::LIGHT_GRAY),
            EventSeverity::Warning => ("Warning", Color32::GOLD),
            EventSeverity::Critical => ("Critical", ERROR),
        };
        ui.horizontal_wrapped(|ui| {
            ui.weak(format!("Day {} · {:02}:00", event.day, event.hour));
            ui.colored_label(color, severity);
        });
        ui.label(&event.summary);
        ui.separator();
    }
}

type Series = (&'static str, Color32, fn(&Reading) -> f64);

pub fn history(ui: &mut Ui, history: &History, narrow: bool) {
    chart(
        ui,
        history,
        narrow,
        "Nitrogen (mg N/L)",
        &[
            ("TAN", ACCENT, |r| r.nitrogen[0]),
            ("Nitrite", Color32::LIGHT_RED, |r| r.nitrogen[1]),
            ("Nitrate", Color32::LIGHT_BLUE, |r| r.nitrogen[2]),
        ],
    );
    chart(ui, history, narrow, "pH", &[("pH", ACCENT, |r| r.ph)]);
    chart(
        ui,
        history,
        narrow,
        "Temperature (°C)",
        &[("Temperature", Color32::GOLD, |r| r.temperature)],
    );
    chart(
        ui,
        history,
        narrow,
        "Shrimp count",
        &[("Shrimp", Color32::LIGHT_BLUE, |r| r.shrimp)],
    );
}

fn chart(ui: &mut Ui, history: &History, narrow: bool, title: &str, series: &[Series]) {
    ui.heading(title);
    let mut chart = Plot::new(title)
        .width(ui.available_width())
        .height(160.0)
        .x_axis_label("Day")
        .allow_scroll(false)
        .legend(Legend::default());
    if narrow {
        chart = chart.allow_drag(false).sense(egui::Sense::hover());
    }
    chart.show(ui, |plot| {
        for &(name, color, value) in series {
            let data: Vec<_> = history
                .points()
                .map(|point| [point.hour as f64 / 24.0, value(point)])
                .collect();
            if data.len() == 1 {
                plot.points(Points::new(name, data).color(color).radius(4.0));
            } else {
                plot.line(Line::new(name, data).color(color).width(2.0));
            }
        }
    });
    ui.add_space(6.0);
}
