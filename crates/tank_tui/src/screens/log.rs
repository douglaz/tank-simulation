use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph, Wrap},
};
use tank_core::EventSeverity;

use crate::TuiApp;

pub fn render(frame: &mut Frame<'_>, area: Rect, app: &TuiApp) {
    let lines = if app.snapshot.recent_events.is_empty() {
        vec![Line::from("No events yet")]
    } else {
        app.snapshot
            .recent_events
            .iter()
            .flat_map(|event| {
                let style = match event.severity {
                    EventSeverity::Info => Style::default().fg(Color::DarkGray),
                    EventSeverity::Warning => Style::default().fg(Color::Yellow),
                    EventSeverity::Critical => Style::default().fg(Color::Red),
                };
                let causes = event
                    .cause_codes
                    .iter()
                    .map(|cause| format!("{cause:?}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                [
                    Line::from(Span::styled(
                        format!(
                            "Day {} {:02}:00 {:?} {:?}",
                            event.day, event.hour, event.severity, event.kind
                        ),
                        style,
                    )),
                    Line::from(format!("{}  [{causes}]", event.summary)),
                ]
            })
            .collect()
    };

    let log = Paragraph::new(lines)
        .block(
            Block::default()
                .title("Recent events")
                .borders(Borders::ALL),
        )
        .wrap(Wrap { trim: true });
    frame.render_widget(log, area);
}
