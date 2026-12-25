//! The keys of a form of a command.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

pub use crate::shared::form::*;

impl Form {
    pub fn paste(&mut self, text: &str) {
        match self.values.get_mut(self.at) {
            Some(Value::Text(input)) => input.insert(text),
            Some(Value::Optional(on, input)) => {
                *on = true;
                input.insert(text);
            }
            _ => {}
        }
        self.edited();
        self.revalidate();
    }

    /// Whether the key changed the form.
    pub fn key(&mut self, key: KeyEvent, page: usize) -> bool {
        let count = self.values.len();
        if count == 0 {
            return false;
        }
        let before = self.at;
        match key.code {
            KeyCode::Tab if self.pick(true) => {}
            KeyCode::BackTab if self.pick(false) => {}
            KeyCode::Down | KeyCode::Tab => self.at = (self.at + 1) % count,
            KeyCode::Up | KeyCode::BackTab => self.at = (self.at + count - 1) % count,
            KeyCode::PageDown => self.at = (self.at + page).min(count - 1),
            KeyCode::PageUp => self.at = self.at.saturating_sub(page),
            _ => {
                let field = &self.spec.fields[self.at];
                match (&mut self.values[self.at], &field.kind) {
                    (Value::Flag(on), _) => match key.code {
                        KeyCode::Char(' ') | KeyCode::Left | KeyCode::Right => *on = !*on,
                        KeyCode::Backspace | KeyCode::Delete => *on = false,
                        _ => return false,
                    },
                    (Value::Choice(chosen), Kind::Choice(values)) => match key.code {
                        KeyCode::Right | KeyCode::Char(' ') => {
                            *chosen = match *chosen {
                                None => Some(0),
                                Some(i) if i + 1 < values.len() => Some(i + 1),
                                Some(_) => None,
                            }
                        }
                        KeyCode::Left => {
                            *chosen = match *chosen {
                                None => Some(values.len() - 1),
                                Some(0) => None,
                                Some(i) => Some(i - 1),
                            }
                        }
                        KeyCode::Backspace | KeyCode::Delete => *chosen = None,
                        // To the next value that starts with it
                        KeyCode::Char(c) => {
                            let from = chosen.map_or(0, |i| i + 1);
                            let found = (0..values.len())
                                .map(|step| (from + step) % values.len())
                                .find(|&i| {
                                    let first = values[i].0.chars().next();
                                    first.is_some_and(|f| f.eq_ignore_ascii_case(&c))
                                });
                            match found {
                                Some(i) => *chosen = Some(i),
                                None => return false,
                            }
                        }
                        _ => return false,
                    },
                    (Value::Optional(on, input), _) => match key.code {
                        KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') if input.is_empty() => {
                            *on = !*on
                        }
                        KeyCode::Backspace if input.is_empty() => *on = false,
                        _ if input.key(key) => *on = true,
                        _ => return false,
                    },
                    (Value::Text(input), _) => {
                        if !input.key(key) {
                            return false;
                        }
                    }
                    _ => return false,
                }
                self.edited();
                self.revalidate();
            }
        }
        if self.position("core") == Some(before) {
            self.follow_core();
        }
        if self.at != before {
            self.entered();
        }
        true
    }
}
