use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph},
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
            self.up(wrapped_rows(&before[..dropped], self.width).len());
        }
    }
}

/// Every event as terminal rows no wider than `width`.
fn wrapped_rows(events: &[SimEvent], width: u16) -> Vec<Line<'static>> {
    let mut rows = Vec::new();
    for event in events {
        let style = match event.severity {
            EventSeverity::Info => Style::default().fg(Color::DarkGray),
            EventSeverity::Warning => Style::default().fg(Color::Yellow),
            EventSeverity::Critical => Style::default().fg(Color::Red),
        };
        let heading = format!(
            "Day {} {:02}:00 {:?} {:?}",
            event.day, event.hour, event.severity, event.kind
        );
        let causes = event
            .cause_codes
            .iter()
            .map(|cause| format!("{cause:?}"))
            .collect::<Vec<_>>()
            .join(", ");
        let summary = format!("{}  [{causes}]", event.summary);
        rows.extend(
            wrap(&heading, width)
                .into_iter()
                .map(|row| Line::styled(row, style)),
        );
        rows.extend(wrap(&summary, width).into_iter().map(Line::from));
    }
    rows
}

/// Wrap at whitespace, splitting only words wider than a whole row.
/// `Paragraph` can wrap too, but it can only scroll through `u16::MAX` rows.
fn wrap(text: &str, width: u16) -> Vec<String> {
    let width = usize::from(width);
    let mut rows = Vec::new();
    let mut row = String::new();
    let mut row_width = 0;
    // The last whitespace in the row: its start, its end and the width up to its end.
    let mut gap: Option<(usize, usize, usize)> = None;
    for grapheme in Span::raw(text).styled_graphemes(Style::default()) {
        let symbol = grapheme.symbol;
        let symbol_width = Span::raw(symbol).width();
        if symbol_width > width {
            continue;
        }
        let is_space = symbol == "\u{200b}"
            || (!matches!(symbol, "\u{a0}" | "\u{2007}" | "\u{202f}")
                && symbol.chars().all(char::is_whitespace));
        if is_space {
            if !row.is_empty() {
                let start = match gap {
                    Some((start, end, _)) if end == row.len() => start,
                    _ => row.len(),
                };
                row.push_str(symbol);
                row_width += symbol_width;
                gap = Some((start, row.len(), row_width));
            }
            continue;
        }
        while row_width + symbol_width > width {
            let (start, end, end_width) = gap.take().unwrap_or((row.len(), row.len(), row_width));
            let word = row.split_off(end);
            row.truncate(start);
            rows.push(std::mem::replace(&mut row, word));
            row_width -= end_width;
        }
        row.push_str(symbol);
        row_width += symbol_width;
    }
    if !row.is_empty() || rows.is_empty() {
        rows.push(row);
    }
    rows
}

/// The widest title that fits in `width` columns, dropping words before any of `range`.
fn title(range: Option<&str>, width: u16) -> String {
    let choices = match range {
        Some(range) => vec![
            format!("Recent events {range}"),
            format!("Events {range}"),
            range.to_string(),
        ],
        None => vec!["Recent events".to_string(), "Events".to_string()],
    };
    let fits = |title: &&String| Span::raw(title.as_str()).width() <= usize::from(width);
    let widest = choices.iter().find(fits).or(choices.last());
    widest.cloned().unwrap_or_default()
}

pub fn render(frame: &mut Frame<'_>, area: Rect, app: &mut TuiApp) {
    let block = Block::default().borders(Borders::ALL);
    let inner = block.inner(area);
    let page = usize::from(inner.height);
    let events = &app.snapshot.recent_events;
    let rows = if events.is_empty() {
        vec![Line::from("No events yet")]
    } else {
        wrapped_rows(events, inner.width)
    };

    let scroll = &mut app.log_scroll;
    scroll.width = inner.width;
    scroll.page = page;
    scroll.last_top = rows.len().saturating_sub(page);
    // A resize can leave the old position at or past the end.
    scroll.down(0);
    let top = scroll.top.unwrap_or(scroll.last_top);
    let bottom = rows.len().min(top + page);

    let range = (scroll.last_top > 0 && page > 0).then(|| {
        let older = if top > 0 { "↑" } else { "" };
        let newer = if top < scroll.last_top { "↓" } else { "" };
        format!("{}-{bottom}/{} {older}{newer}", top + 1, rows.len())
    });
    let title = title(range.as_deref(), inner.width);
    let visible = Paragraph::new(rows[top..bottom].to_vec());
    frame.render_widget(visible.block(block.title(title)), area);
}

#[cfg(test)]
mod tests {
    use ratatui::widgets::Wrap;

    use super::*;

    #[test]
    fn rows_match_the_paragraph_wrapping() {
        for text in [
            "",
            "Successful molts: 14 adult, 58 sub-adult  [RoutineAction]",
            "an-unbroken-word-wider-than-most-of-these-rows then short ones",
        ] {
            for width in 16..=70 {
                let area = Rect::new(0, 0, width, 80);
                let (mut ours, mut expected) = (Buffer::empty(area), Buffer::empty(area));
                let rows: Vec<_> = wrap(text, width).into_iter().map(Line::from).collect();
                let paragraph = Paragraph::new(text).wrap(Wrap { trim: true });
                assert_eq!(rows.len(), paragraph.line_count(width), "{width} {text}");
                Paragraph::new(rows).render(area, &mut ours);
                paragraph.render(area, &mut expected);
                assert_eq!(ours, expected, "{width} {text}");
            }
        }
    }

    #[test]
    fn rows_measure_columns_and_keep_fixed_spaces() {
        assert_eq!(wrap("  a水草水 b", 4), ["a水", "草水", "b"]);
        assert_eq!(
            wrap("cafe\u{301} 14\u{a0}g", 7),
            ["cafe\u{301}", "14\u{a0}g"]
        );
        assert_eq!(wrap("a 1\u{202f}kg", 4), ["a", "1\u{202f}kg"]);
        assert_eq!(wrap("a 1\u{2007}kg", 4), ["a", "1\u{2007}kg"]);
    }

    #[test]
    fn title_drops_words_before_any_of_the_range() {
        let range = "66004-66008/66008 ↑";
        for (range, width, expected) in [
            (Some(range), 33, "Recent events 66004-66008/66008 ↑"),
            (Some(range), 32, "Events 66004-66008/66008 ↑"),
            (Some(range), 26, "Events 66004-66008/66008 ↑"),
            (Some(range), 25, range),
            (None, 13, "Recent events"),
            (None, 12, "Events"),
        ] {
            assert_eq!(title(range, width), expected, "{width}");
        }
    }
}
