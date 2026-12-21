use eframe::egui::{self, RichText, Ui};

use crate::compare::{Comparison, Rule, LETTERS, MAX_NAME_CHARS, MAX_RULES};

use super::{BrowserApp, Session, ERROR, TOUCH_SIZE};

/// Care-plan editor state: the selected side, the repeat fields and the rule being edited.
pub struct Plans {
    side: usize,
    every: String,
    at: String,
    editing: Option<usize>,
}

impl Default for Plans {
    fn default() -> Self {
        Self {
            side: 0,
            every: "7".into(),
            at: "0".into(),
            editing: None,
        }
    }
}

impl Plans {
    pub fn new(comparison: &Comparison) -> Self {
        Self {
            at: comparison.snapshot().hour.to_string(),
            ..Self::default()
        }
    }
}

pub(super) fn show(app: &mut BrowserApp, ui: &mut Ui, narrow: bool) {
    let Some(Session::Compare(comparison)) = app.tank.as_mut() else {
        return;
    };
    let (plans, form, message) = (&mut app.plans, &mut app.form, &mut app.message);
    let field_height = if narrow { TOUCH_SIZE } else { 0.0 };
    ui.add_space(10.0);
    ui.heading("Care plans");
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for (index, side) in comparison.sides().iter().enumerate() {
            let selected = plans.side == index;
            let label = format!("Side {}", side.name);
            if ui.add(egui::Button::selectable(selected, label)).clicked() && !selected {
                plans.side = index;
                plans.editing = None;
            }
        }
    });
    let day = comparison.snapshot().day;
    let side = comparison.side_mut(plans.side);
    ui.horizontal(|ui| {
        let label = ui.label("Name");
        let name = ui
            .add(
                egui::TextEdit::singleline(&mut side.name)
                    .desired_width(120.0)
                    .min_size(egui::vec2(0.0, field_height))
                    .char_limit(MAX_NAME_CHARS),
            )
            .labelled_by(label.id);
        if name.lost_focus() && side.name.trim().is_empty() {
            side.name = LETTERS[plans.side].into();
        }
    });
    if let Some(error) = side.stopped() {
        ui.colored_label(ERROR, format!("Stopped: {error}"));
    }
    ui.add_space(6.0);
    form.show(ui, narrow, side.tank().sources());
    ui.add_space(7.0);
    if ui.button("Queue for next hour").clicked() {
        app.files.supersede();
        let result = form.build().and_then(|action| side.queue(action));
        *message = Some(result.map(|()| {
            format!(
                "{} queued on {} for the next hour.",
                form.action.label(),
                side.name
            )
        }));
    }
    ui.add_space(8.0);
    ui.label(RichText::new("Repeat as a rule").strong());
    ui.horizontal_wrapped(|ui| {
        let every = ui.label("Every");
        ui.add(
            egui::TextEdit::singleline(&mut plans.every)
                .desired_width(40.0)
                .min_size(egui::vec2(0.0, field_height))
                .char_limit(3),
        )
        .labelled_by(every.id);
        let at = ui.label("days at hour");
        ui.add(
            egui::TextEdit::singleline(&mut plans.at)
                .desired_width(32.0)
                .min_size(egui::vec2(0.0, field_height))
                .char_limit(2),
        )
        .labelled_by(at.id);
    });
    let build = |from_day| {
        form.build()
            .and_then(|action| Rule::new(action, &plans.every, &plans.at, from_day))
    };
    let mut result = None;
    ui.horizontal_wrapped(|ui| match plans.editing {
        Some(index) => {
            if ui.button("Update rule").clicked() {
                result = Some(build(side.rules[index].from_day).map(|rule| {
                    side.rules[index] = rule;
                    plans.editing = None;
                    format!("Rule {} updated on {}.", index + 1, side.name)
                }));
            }
            if ui.button("Cancel edit").clicked() {
                plans.editing = None;
            }
        }
        None => {
            if ui.button("Add rule").clicked() {
                result = Some(if side.rules.len() >= MAX_RULES {
                    Err(format!("Each side holds at most {MAX_RULES} rules."))
                } else {
                    build(day).map(|rule| {
                        side.rules.push(rule);
                        format!("Rule added to {}.", side.name)
                    })
                });
            }
        }
    });
    if let Some(result) = result {
        app.files.supersede();
        *message = Some(result);
    }
    ui.add_space(6.0);
    if side.rules.is_empty() {
        ui.weak("No rules yet. Rules run before the hour they name, after one-off actions.");
    }
    let (mut edit, mut remove) = (None, None);
    for (index, rule) in side.rules.iter().enumerate() {
        ui.separator();
        ui.label(format!("{}. {}", index + 1, rule.describe()));
        ui.horizontal(|ui| {
            if ui.button("Edit").clicked() {
                edit = Some(index);
            }
            if ui.button("Remove").clicked() {
                remove = Some(index);
            }
        });
    }
    if let Some(index) = edit {
        let rule = &side.rules[index];
        form.fill(&rule.action);
        plans.every = rule.every_days.to_string();
        plans.at = rule.at_hour.to_string();
        plans.editing = Some(index);
    }
    if let Some(index) = remove {
        app.files.supersede();
        side.rules.remove(index);
        plans.editing = plans.editing.and_then(|editing| match editing.cmp(&index) {
            std::cmp::Ordering::Less => Some(editing),
            std::cmp::Ordering::Equal => None,
            std::cmp::Ordering::Greater => Some(editing - 1),
        });
        *message = Some(Ok(format!(
            "Rule {} removed from {}.",
            index + 1,
            side.name
        )));
    }
}
