use crate::error::Result;
use crate::explain::{self, Explanation};
use crate::parser::Diagnostic;
use crate::pet_pixel::Mood;
use crate::runner;
use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, List, ListItem, ListState, Padding, Paragraph, Wrap},
    DefaultTerminal, Frame,
};
use std::collections::HashMap;
use std::path::Path;

const SOFT_BG: Color = Color::Rgb(50, 40, 48);
const HEARTS: usize = 5;

struct App {
    path: String,
    diagnostics: Vec<Diagnostic>,
    list_state: ListState,
    explanations: HashMap<String, Explanation>,
    note: String,
}

pub fn run(path: &str) -> Result<()> {
    let mut app = App::new(path)?;
    let mut terminal = ratatui::init();
    let result = app.event_loop(&mut terminal);
    ratatui::restore();
    result
}

impl App {
    fn new(path: &str) -> Result<App> {
        let mut app = App {
            path: path.to_string(),
            diagnostics: Vec::new(),
            list_state: ListState::default(),
            explanations: explain::load()?,
            note: String::new(),
        };
        app.refresh();
        Ok(app)
    }

    fn refresh(&mut self) {
        match runner::run_check(&self.path) {
            Ok(found) => {
                self.diagnostics = found;
                self.note = format!("checked {}", self.path);
            }
            Err(e) => {
                self.diagnostics.clear();
                self.note = e.to_string();
            }
        }
        self.list_state.select(if self.diagnostics.is_empty() {
            None
        } else {
            Some(0)
        });
    }

    fn move_selection(&mut self, step: isize) {
        if self.diagnostics.is_empty() {
            return;
        }
        let last = self.diagnostics.len() as isize - 1;
        let now = self.list_state.selected().unwrap_or(0) as isize;
        self.list_state
            .select(Some((now + step).clamp(0, last) as usize));
    }

    fn event_loop(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        loop {
            terminal.draw(|frame| self.draw(frame))?;

            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
                    KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
                    KeyCode::Char('r') => self.refresh(),
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        let [main, help] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(frame.area());
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(42), Constraint::Percentage(58)])
                .areas(main);

        let accent = Mood::from_error_count(self.diagnostics.len()).color();

        self.draw_list(frame, left, accent);
        self.draw_kiki(frame, right, accent);
        frame.render_widget(help_bar(accent), help);
    }

    fn draw_list(&mut self, frame: &mut Frame, area: Rect, accent: Color) {
        let width = (area.width as usize).saturating_sub(6);

        let items: Vec<ListItem> = self
            .diagnostics
            .iter()
            .map(|d| {
                let code = d.code.as_deref().unwrap_or("-----");
                let mut lines = vec![Line::from(vec![
                    Span::styled(
                        code.to_string(),
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw("  "),
                    Span::styled(d.location.clone(), Style::default().fg(Color::DarkGray)),
                ])];
                for part in wrap(&d.message, width, 2) {
                    lines.push(Line::raw(part));
                }
                lines.push(Line::raw(""));
                ListItem::new(lines)
            })
            .collect();

        let title = Line::from(vec![
            Span::styled(
                " Errors ",
                Style::default().fg(accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" {} ", self.diagnostics.len()),
                Style::default()
                    .fg(Color::Black)
                    .bg(accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
        ]);
        let list = List::new(items)
            .block(
                Block::bordered()
                    .title(title)
                    .border_style(Style::default().fg(accent))
                    .padding(Padding::horizontal(1)),
            )
            .highlight_style(Style::default().bg(SOFT_BG).add_modifier(Modifier::BOLD))
            .highlight_symbol(Line::styled("▶ ", Style::default().fg(accent)));
        frame.render_stateful_widget(list, area, &mut self.list_state);
    }

    fn draw_kiki(&mut self, frame: &mut Frame, area: Rect, accent: Color) {
        let title = Line::from(vec![Span::styled(
            " Kiki ",
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        )]);
        let block = Block::bordered()
            .title(title)
            .border_style(Style::default().fg(accent))
            .padding(Padding::new(2, 2, 1, 0));
        let inner = block.inner(area);
        frame.render_widget(block, area);

        let mood = Mood::from_error_count(self.diagnostics.len());

        let mut top: Vec<Line> = mood.art_lines();
        top.push(Line::raw(""));
        top.push(hearts(self.diagnostics.len(), accent));
        top.push(Line::raw(""));
        top.push(Line::styled(
            mood.line(),
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        ));
        let top_height = top.len() as u16 + 2;

        let [top_area, bottom_area] =
            Layout::vertical([Constraint::Length(top_height), Constraint::Min(0)]).areas(inner);
        frame.render_widget(
            Paragraph::new(top)
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true }),
            top_area,
        );

        let mut lines: Vec<Line> = Vec::new();
        let selected = self
            .list_state
            .selected()
            .and_then(|i| self.diagnostics.get(i));
        if let Some(d) = selected {
            let known = d.code.as_ref().and_then(|c| self.explanations.get(c));

            let heading = match known {
                Some(e) => format!("{}  {}", e.code, e.title),
                None => d.message.clone(),
            };
            lines.push(Line::styled(
                heading,
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ));
            lines.push(Line::raw(""));
            lines.extend(code_snippet(&self.path, &d.location, accent));
            lines.push(Line::raw(""));

            let says = match (known, &d.code) {
                (Some(e), _) => e.plain.clone(),
                (None, Some(code)) => format!("I don't know this one yet. Try: rustc --explain {code}"),
                (None, None) => "A typing mistake, like a missing bracket, quote or semicolon. Look at the line above.".to_string(),
            };
            lines.push(Line::from(vec![
                Span::styled(
                    "Kiki says: ",
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(says),
            ]));
            if let Some(e) = known {
                lines.push(Line::raw(""));
                lines.push(Line::from(vec![
                    Span::styled(
                        "Try: ",
                        Style::default()
                            .fg(Color::Green)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(e.fix.clone()),
                ]));
            }
        } else {
            lines.push(Line::styled(
                self.note.clone(),
                Style::default().fg(Color::DarkGray),
            ));
        }
        frame.render_widget(
            Paragraph::new(lines).wrap(Wrap { trim: false }),
            bottom_area,
        );
    }
}

fn help_bar(accent: Color) -> Paragraph<'static> {
    let key = Style::default().fg(accent).add_modifier(Modifier::BOLD);
    let label = Style::default().fg(Color::DarkGray);
    Paragraph::new(Line::from(vec![
        Span::raw(" "),
        Span::styled("j/k", key),
        Span::styled(" move   ", label),
        Span::styled("r", key),
        Span::styled(" check again   ", label),
        Span::styled("q", key),
        Span::styled(" quit", label),
    ]))
}

fn hearts(errors: usize, accent: Color) -> Line<'static> {
    let full = HEARTS.saturating_sub(errors);
    let spans: Vec<Span> = (0..HEARTS)
        .map(|i| {
            if i < full {
                Span::styled("♥ ", Style::default().fg(accent))
            } else {
                Span::styled("♡ ", Style::default().fg(Color::DarkGray))
            }
        })
        .collect();
    Line::from(spans)
}

fn wrap(text: &str, width: usize, max_lines: usize) -> Vec<String> {
    let width = width.max(8);
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
        let needed = if current.is_empty() {
            word.chars().count()
        } else {
            current.chars().count() + 1 + word.chars().count()
        };
        if needed > width && !current.is_empty() {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }

    let was_cut = lines.len() > max_lines;
    lines.truncate(max_lines);
    if was_cut {
        if let Some(last) = lines.last_mut() {
            *last = format!(
                "{}…",
                last.chars()
                    .take(width.saturating_sub(1))
                    .collect::<String>()
            );
        }
    }
    for line in lines.iter_mut() {
        if line.chars().count() > width {
            *line = format!(
                "{}…",
                line.chars()
                    .take(width.saturating_sub(1))
                    .collect::<String>()
            );
        }
    }
    lines
}

fn code_snippet(root: &str, location: &str, accent: Color) -> Vec<Line<'static>> {
    let mut parts = location.rsplitn(3, ':');
    let col: usize = parts.next().and_then(|c| c.parse().ok()).unwrap_or(1);
    let line_no: usize = match parts.next().and_then(|l| l.parse().ok()) {
        Some(n) if n > 0 => n,
        _ => return Vec::new(),
    };
    let Some(file) = parts.next() else {
        return Vec::new();
    };
    let Ok(text) = std::fs::read_to_string(Path::new(root).join(file)) else {
        return Vec::new();
    };

    let source: Vec<&str> = text.lines().collect();
    if line_no > source.len() {
        return Vec::new();
    }

    let first = line_no.saturating_sub(1).max(1);
    let last = (line_no + 1).min(source.len());
    let dim = Style::default().fg(Color::DarkGray);

    let mut out = Vec::new();
    for n in first..=last {
        let code = source[n - 1].replace('\t', "    ");
        if n == line_no {
            out.push(Line::from(vec![
                Span::styled(format!("{n:>3} ▎"), Style::default().fg(accent)),
                Span::styled(code, Style::default().add_modifier(Modifier::BOLD)),
            ]));
            out.push(Line::from(vec![
                Span::styled("    ▎", Style::default().fg(accent)),
                Span::styled(
                    format!("{}^ here", " ".repeat(col.saturating_sub(1))),
                    Style::default().fg(accent).add_modifier(Modifier::BOLD),
                ),
            ]));
        } else {
            out.push(Line::from(vec![
                Span::styled(format!("{n:>3} ▎"), dim),
                Span::styled(code, dim),
            ]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_cuts_long_text_with_dots() {
        let lines = wrap(
            "mismatched types: expected `i32`, found `&str` and a lot more words here",
            20,
            2,
        );
        assert_eq!(lines.len(), 2);
        assert!(lines[1].ends_with('…'));
    }

    #[test]
    fn hearts_never_go_below_zero() {
        assert_eq!(hearts(99, Color::Red).spans.len(), HEARTS);
    }
}
