use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph, Wrap},
};
use tank_core::{EventSeverity, SimEvent};

use crate::TuiApp;

/// Position in the wrapped event rows. Rendering records the pane's size so
/// that keys can move by rows and pages.
#[derive(Debug, Clone, Default)]
pub(crate) struct LogScroll {
    /// First visible row, or `None` while following the latest event.
    top: Option<usize>,
    last_top: usize,
    page: usize,
    width: u16,
}

impl LogScroll {
    pub(crate) fn up(&mut self, rows: usize) {
        self.top = Some(self.top.unwrap_or(self.last_top).saturating_sub(rows));
    }

    pub(crate) fn down(&mut self, rows: usize) {
        self.top = self
            .top
            .map(|top| top.saturating_add(rows))
            .filter(|top| *top < self.last_top);
    }

    pub(crate) fn page_up(&mut self) {
        self.up(self.page);
    }

    pub(crate) fn page_down(&mut self) {
        self.down(self.page);
    }

    pub(crate) fn oldest(&mut self) {
        self.top = Some(0);
    }

    pub(crate) fn latest(&mut self) {
        self.top = None;
    }

    /// Keep the same rows in view when the snapshot drops its oldest events.
    pub(crate) fn retain_view(&mut self, before: &[SimEvent], after: &[SimEvent]) {
        if self.top.is_some() {
            let dropped = (0..before.len())
                .find(|&n| after.starts_with(&before[n..]))
                .unwrap_or(before.len());
            self.up(paragraph(&before[..dropped]).line_count(self.width));
        }
    }
}

fn paragraph(events: &[SimEvent]) -> Paragraph<'static> {
    let lines = events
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
        .collect::<Vec<_>>();
    Paragraph::new(lines).wrap(Wrap { trim: true })
}

pub fn render(frame: &mut Frame<'_>, area: Rect, app: &mut TuiApp) {
    let events = &app.snapshot.recent_events;
    let log = if events.is_empty() {
        Paragraph::new("No events yet")
    } else {
        paragraph(events)
    };
    let block = Block::default().borders(Borders::ALL);
    let inner = block.inner(area);
    let page = usize::from(inner.height);
    let rows = log.line_count(inner.width);

    let scroll = &mut app.log_scroll;
    scroll.width = inner.width;
    scroll.page = page;
    scroll.last_top = rows.saturating_sub(page);
    // A resize can leave the old position at or past the end.
    scroll.down(0);
    let top = scroll.top.unwrap_or(scroll.last_top);

    let title = if scroll.last_top == 0 {
        "Recent events".to_string()
    } else {
        let older = if top > 0 { "↑" } else { "" };
        let newer = if top < scroll.last_top { "↓" } else { "" };
        format!(
            "Recent events {}-{}/{rows} {older}{newer}",
            top + 1,
            top + page
        )
    };
    let offset = u16::try_from(top).unwrap_or(u16::MAX - inner.height);
    frame.render_widget(log.block(block.title(title)).scroll((offset, 0)), area);
}
