use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Clone, Debug, Default)]
pub struct Editor {
    pub lines: Vec<Vec<char>>,
    pub row: usize,
    pub col: usize,
    pub many: bool,
}

impl Editor {
    pub fn new(text: &str, many: bool) -> Self {
        let mut lines: Vec<Vec<char>> = text.split('\n').map(|l| l.chars().collect()).collect();
        if lines.is_empty() {
            lines.push(Vec::new());
        }
        let row = lines.len() - 1;
        let col = lines[row].len();
        Editor {
            lines,
            row,
            col,
            many,
        }
    }

    pub fn text(&self) -> String {
        self.lines
            .iter()
            .map(|line| line.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn insert(&mut self, c: char) {
        if c == '\n' {
            if self.many {
                let rest = self.lines[self.row].split_off(self.col);
                self.row += 1;
                self.lines.insert(self.row, rest);
                self.col = 0;
            }
        } else if !c.is_control() || c == '\t' {
            self.lines[self.row].insert(self.col, c);
            self.col += 1;
        }
    }

    pub fn paste(&mut self, text: &str) {
        for c in text.replace("\r\n", "\n").replace('\r', "\n").chars() {
            self.insert(c);
        }
    }

    pub fn key(&mut self, key: KeyEvent) -> bool {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Char('u') if ctrl => {
                self.lines[self.row].clear();
                self.col = 0;
            }
            KeyCode::Char('w') if ctrl => {
                let line = &mut self.lines[self.row];
                let mut at = self.col;
                while at > 0 && line[at - 1] == ' ' {
                    at -= 1;
                }
                while at > 0 && line[at - 1] != ' ' {
                    at -= 1;
                }
                line.drain(at..self.col);
                self.col = at;
            }
            KeyCode::Char('a') if ctrl => self.col = 0,
            KeyCode::Char('e') if ctrl => self.col = self.lines[self.row].len(),
            KeyCode::Char(c) if !ctrl || key.modifiers.contains(KeyModifiers::ALT) => {
                self.insert(c);
            }
            KeyCode::Enter => self.insert('\n'),
            KeyCode::Backspace if self.col > 0 => {
                self.col -= 1;
                self.lines[self.row].remove(self.col);
            }
            KeyCode::Backspace if self.row > 0 => {
                let rest = self.lines.remove(self.row);
                self.row -= 1;
                self.col = self.lines[self.row].len();
                self.lines[self.row].extend(rest);
            }
            KeyCode::Delete if self.col < self.lines[self.row].len() => {
                self.lines[self.row].remove(self.col);
            }
            KeyCode::Delete if self.row + 1 < self.lines.len() => {
                let rest = self.lines.remove(self.row + 1);
                self.lines[self.row].extend(rest);
            }
            KeyCode::Left if self.col > 0 => self.col -= 1,
            KeyCode::Left if self.row > 0 => {
                self.row -= 1;
                self.col = self.lines[self.row].len();
            }
            KeyCode::Right if self.col < self.lines[self.row].len() => self.col += 1,
            KeyCode::Right if self.row + 1 < self.lines.len() => {
                self.row += 1;
                self.col = 0;
            }
            KeyCode::Up if self.row > 0 => {
                self.row -= 1;
                self.col = self.col.min(self.lines[self.row].len());
            }
            KeyCode::Down if self.row + 1 < self.lines.len() => {
                self.row += 1;
                self.col = self.col.min(self.lines[self.row].len());
            }
            KeyCode::Home => self.col = 0,
            KeyCode::End => self.col = self.lines[self.row].len(),
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_many_lines() {
        let mut editor = Editor::new("ab\ncd", true);
        editor.key(KeyCode::Up.into());
        editor.key(KeyCode::Enter.into());
        editor.key(KeyCode::Char('x').into());
        assert_eq!(editor.text(), "ab\nx\ncd");
        editor.key(KeyCode::Backspace.into());
        editor.key(KeyCode::Backspace.into());
        assert_eq!(editor.text(), "ab\ncd");
        editor.key(KeyCode::Delete.into());
        assert_eq!(editor.text(), "abcd");
    }

    #[test]
    fn single_line_ignores_newlines() {
        let mut editor = Editor::new("", false);
        editor.paste("a\nb");
        assert_eq!(editor.text(), "ab");
    }
}
