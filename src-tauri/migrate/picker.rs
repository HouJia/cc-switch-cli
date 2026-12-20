//! Keyboard UI only. SQL plans and writes stay in the shared transfer path.
use super::Direction;
use anyhow::Result;
use crossterm::{
    event::{
        self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEventKind,
        KeyModifiers,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint::*, Layout},
    style::Stylize,
    widgets::{List, ListState, Paragraph, Wrap},
    Terminal,
};
use std::{
    collections::BTreeSet,
    io::{stdout, Stdout},
};

struct Restore;
impl Drop for Restore {
    fn drop(&mut self) {
        let _ = execute!(
            stdout(),
            DisableBracketedPaste,
            LeaveAlternateScreen,
            crossterm::cursor::Show
        );
        let _ = disable_raw_mode();
    }
}

struct Screen {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    _restore: Restore,
}

impl Screen {
    fn open() -> Result<Self> {
        enable_raw_mode()?;
        let guard = Restore;
        execute!(stdout(), EnterAlternateScreen, EnableBracketedPaste)?;
        Ok(Self {
            terminal: Terminal::new(CrosstermBackend::new(stdout()))?,
            _restore: guard,
        })
    }

    fn key(&mut self, title: &str, rows: &[String], pos: usize, help: &str) -> Result<KeyCode> {
        loop {
            let mut small = false;
            self.terminal.draw(|frame| {
                let area = frame.area();
                small = area.width < 36 || area.height < 10;
                if small {
                    frame.render_widget(
                        Paragraph::new("请放大终端 / Resize to 36×10 · Esc")
                            .wrap(Wrap { trim: false }),
                        area,
                    );
                    return;
                }
                let [head, body, detail, keys] =
                    Layout::vertical([Length(2), Min(1), Length(4), Length(3)]).areas(area);
                frame.render_widget(
                    Paragraph::new(title)
                        .bold()
                        .cyan()
                        .wrap(Wrap { trim: false }),
                    head,
                );
                let mut state = ListState::default().with_selected(Some(pos));
                frame.render_stateful_widget(
                    List::new(rows.iter().map(String::as_str))
                        .highlight_symbol("❯ ")
                        .highlight_style(ratatui::style::Style::new().black().on_cyan().bold()),
                    body,
                    &mut state,
                );
                frame.render_widget(
                    Paragraph::new(rows[pos].as_str()).wrap(Wrap { trim: false }),
                    detail,
                );
                frame.render_widget(
                    Paragraph::new(help).wrap(Wrap { trim: false }).yellow(),
                    keys,
                );
            })?;
            if let Event::Key(k) = event::read()? {
                if k.kind != KeyEventKind::Press {
                    continue;
                }
                if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c') {
                    return Ok(KeyCode::Char('\u{3}'));
                }
                if !k
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                    && (!small || k.code == KeyCode::Esc)
                {
                    return Ok(k.code);
                }
            }
        }
    }
}

pub fn direction(initial: Direction) -> Result<Option<Direction>> {
    let mut ui = Screen::open()?;
    let rows = ["1. App → CLI".to_owned(), "2. CLI → App".to_owned()];
    let mut pos = usize::from(matches!(initial, Direction::ToApp));
    loop {
        match ui.key(
            "配置迁移 / Transfer",
            &rows,
            pos,
            "↑↓ 移动 / Move   Enter 选择 / Select   Esc 退出 / Exit",
        )? {
            KeyCode::Up | KeyCode::Down => pos = 1 - pos,
            KeyCode::Char('1') => pos = 0,
            KeyCode::Char('2') => pos = 1,
            KeyCode::Enter => {
                return Ok(Some(if pos == 0 {
                    Direction::FromApp
                } else {
                    Direction::ToApp
                }))
            }
            KeyCode::Esc | KeyCode::Char('\u{3}') => return Ok(None),
            _ => {}
        }
    }
}

#[derive(Default)]
struct Selection {
    pos: usize,
    marked: BTreeSet<usize>,
    numbers: String,
    review: bool,
    invalid: bool,
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Back,
    Cancel,
    Write(BTreeSet<usize>),
}

impl Selection {
    fn visible(&self, len: usize) -> Vec<usize> {
        if self.review {
            self.marked.iter().copied().collect()
        } else {
            (0..len).collect()
        }
    }
    fn handle(&mut self, key: KeyCode, labels: &[(String, bool)]) -> Option<Outcome> {
        use KeyCode::*;
        let len = labels.len();
        let count = if self.review { self.marked.len() } else { len };
        self.invalid = false;
        match key {
            Char('\u{3}') => return Some(Outcome::Cancel),
            Esc if self.review => {
                self.pos = self.visible(len)[self.pos];
                self.review = false;
            }
            Esc => return Some(Outcome::Back),
            Up => self.pos = self.pos.saturating_sub(1),
            Down => self.pos = (self.pos + 1).min(count - 1),
            Home => self.pos = 0,
            End => self.pos = count - 1,
            Char('y' | 'Y') if self.review => {
                return Some(Outcome::Write(std::mem::take(&mut self.marked)))
            }
            Enter | Char('n' | 'N') if self.review => return Some(Outcome::Cancel),
            _ if self.review => {}
            Char(ch @ ('0'..='9' | ',' | '，')) => self.numbers.push(ch),
            Backspace => {
                self.numbers.pop();
            }
            Char(' ') => {
                self.numbers.clear();
                if !self.marked.insert(self.pos) {
                    self.marked.remove(&self.pos);
                }
            }
            Char('a' | 'A') => {
                self.numbers.clear();
                self.marked = if self.marked.len() == len {
                    BTreeSet::new()
                } else {
                    (0..len).collect()
                };
            }
            Char('i' | 'I') => {
                self.numbers.clear();
                self.marked = (0..len).filter(|i| !self.marked.contains(i)).collect();
            }
            Char('m' | 'M') => {
                self.numbers.clear();
                self.marked = (0..len).filter(|&i| !labels[i].1).collect();
            }
            Enter => {
                if !self.numbers.is_empty() {
                    let parsed: Option<BTreeSet<_>> = self
                        .numbers
                        .split([',', '，'])
                        .map(|n| n.parse::<usize>().ok()?.checked_sub(1).filter(|&i| i < len))
                        .collect();
                    let Some(ids) = parsed else {
                        self.invalid = true;
                        return None;
                    };
                    self.marked = ids;
                    self.numbers.clear();
                }
                if self.marked.is_empty() {
                    self.invalid = true;
                } else {
                    self.review = true;
                    self.pos = 0;
                }
            }
            _ => {}
        }
        None
    }
}

fn row_number(index: usize, total: usize) -> String {
    let width = total.to_string().len();
    format!("{:>width$}", index + 1)
}

pub fn choose(direction: Direction, labels: &[(String, bool)]) -> Result<Outcome> {
    if labels.is_empty() {
        println!("没有可迁移的条目 / No records.");
        return Ok(Outcome::Cancel);
    }
    let mut ui = Screen::open()?;
    let mut sel = Selection::default();
    let route = match direction {
        Direction::FromApp => "App → CLI",
        Direction::ToApp => "CLI → App",
    };
    loop {
        let rows: Vec<_> = sel
            .visible(labels.len())
            .into_iter()
            .map(|i| {
                let mark = if sel.marked.contains(&i) { "✓" } else { " " };
                let number = row_number(i, labels.len());
                format!("[{mark}] {number}. {}", labels[i].0)
            })
            .collect();
        let replace = sel.marked.iter().filter(|&&i| labels[i].1).count();
        let title = format!(
            "{}  {route}  新增/Add {}  覆盖/Replace {replace}",
            if sel.review {
                "确认 / Review"
            } else {
                "选择 / Select"
            },
            sel.marked.len() - replace
        );
        let help = if sel.review {
            "可能含凭据 / May contain credentials\ny 备份并写入 / Backup & write   Enter 取消   Esc 返回".to_owned()
        } else {
            format!("↑↓ 移动  Space 勾选  A 全选/清空  M 仅缺项  I 反选\nEnter 复核 / Review  Esc 返回 / Back  {}{}",if sel.invalid{"检查选择 / Check selection "}else{""},sel.numbers)
        };
        let key = ui.key(&title, &rows, sel.pos, &help)?;
        if let Some(done) = sel.handle(key, labels) {
            return Ok(done);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    fn play(keys: &[KeyCode]) -> Option<Outcome> {
        let mut s = Selection::default();
        let labels = [("new".into(), false), ("old".into(), true)];
        keys.iter().find_map(|&k| s.handle(k, &labels))
    }
    #[test]
    fn arrows_and_review() {
        assert_eq!(
            play(&[
                Down,
                Char(' '),
                Enter,
                Esc,
                Up,
                Char(' '),
                Enter,
                Down,
                Char('y')
            ]),
            Some(Outcome::Write(BTreeSet::from([0, 1])))
        );
        assert_eq!(
            play(&[Char('a'), Char('m'), Enter, Char('y')]),
            Some(Outcome::Write(BTreeSet::from([0])))
        );
        assert_eq!(
            play(&[Char('2'), Char('，'), Char('1'), Enter, Char('y')]),
            Some(Outcome::Write(BTreeSet::from([0, 1])))
        );
    }
    #[test]
    fn numbers_keep_original_list_width() {
        assert_eq!(row_number(0, 1), "1");
        assert_eq!(row_number(0, 30), " 1");
        assert_eq!(row_number(8, 30), " 9");
        assert_eq!(row_number(9, 30), "10");
        assert_eq!(row_number(0, 100), "  1");
        assert_eq!(row_number(99, 100), "100");
    }

    #[test]
    fn invert_toggles_all_rows_only_in_selection() {
        let labels = [("new".into(), false), ("old".into(), true)];
        let mut s = Selection::default();
        assert!(s.handle(Char('m'), &labels).is_none());
        assert!(s.handle(Char('i'), &labels).is_none());
        assert_eq!(s.marked, BTreeSet::from([1]));
        assert!(s.handle(Char('I'), &labels).is_none());
        assert_eq!(s.marked, BTreeSet::from([0]));
        assert!(s.handle(Enter, &labels).is_none());
        assert!(s.handle(Char('i'), &labels).is_none());
        assert_eq!(s.marked, BTreeSet::from([0]));
        assert_eq!(play(&[Char('a'), Char('i'), Enter, Char('y')]), None);
        assert_eq!(
            play(&[Char('i'), Enter, Char('y')]),
            Some(Outcome::Write(BTreeSet::from([0, 1])))
        );
    }

    #[test]
    fn no_implicit_write() {
        assert_eq!(play(&[Enter, Char('y'), Esc]), Some(Outcome::Back));
        assert_eq!(play(&[Char('a'), Enter, Enter]), Some(Outcome::Cancel));
        assert_eq!(play(&[Char('m'), Enter, Esc, Esc]), Some(Outcome::Back));
        assert_eq!(play(&[Char('a'), Char('A'), Enter, Char('y')]), None);
        assert_eq!(play(&[Char('3'), Enter, Char('y')]), None);
    }
}
