use crate::content::Lang;
use crate::lang::{Run, ski_actor};

#[derive(Debug, PartialEq, Eq)]
pub struct Row {
    pub depth: usize,
    pub piece: String,
    pub means: String,
}

struct Reader {
    chars: Vec<char>,
    at: usize,
    groups: usize,
}

fn name(c: char) -> String {
    match c {
        ' ' => "a space".into(),
        '\t' => "a tab".into(),
        '`' => "a backtick".into(),
        c => format!("`{c}`"),
    }
}

fn short(c: char) -> Option<&'static str> {
    Some(match c {
        'd' => "a digit",
        'D' => "anything but a digit",
        'w' => "a letter, digit or _",
        'W' => "anything but a letter, digit or _",
        's' => "a blank",
        'S' => "anything but a blank",
        't' => "a tab",
        'n' => "a new line",
        'b' => "the edge of a word",
        'B' => "not the edge of a word",
        _ => return None,
    })
}

impl Reader {
    fn peek(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.at + ahead).copied()
    }

    fn starts(&self, text: &str) -> bool {
        text.chars()
            .enumerate()
            .all(|(n, c)| self.peek(n) == Some(c))
    }

    fn quantifier(&mut self) -> Option<(String, String)> {
        let from = self.at;
        let mut times = match self.peek(0)? {
            '*' => "any number of times, even none".to_string(),
            '+' => "one or more times".to_string(),
            '?' => "maybe, maybe not".to_string(),
            '{' => {
                let close = self.chars[self.at..].iter().position(|c| *c == '}')?;
                let inside: String = self.chars[self.at + 1..self.at + close].iter().collect();
                let (low, high) = inside
                    .split_once(',')
                    .map_or((inside.as_str(), None), |(a, b)| (a, Some(b)));
                low.parse::<u32>().ok()?;
                self.at += close;
                match high {
                    None => format!("exactly {low} times"),
                    Some("") => format!("{low} times or more"),
                    Some(high) => format!("{low} to {high} times"),
                }
            }
            _ => return None,
        };
        self.at += 1;
        match self.peek(0) {
            Some('?') => {
                self.at += 1;
                times.push_str(", as few as it can");
            }
            Some('+') => {
                self.at += 1;
                times.push_str(", and never gives back");
            }
            _ => {}
        }
        Some((self.chars[from..self.at].iter().collect(), times))
    }

    fn class(&mut self) -> Row {
        let from = self.at;
        self.at += 1;
        let not = self.peek(0) == Some('^');
        if not {
            self.at += 1;
        }
        let mut parts = Vec::new();
        let mut first = true;
        while let Some(c) = self.peek(0) {
            if c == ']' && !first {
                break;
            }
            first = false;
            self.at += 1;
            if c == '\\' {
                let next = self.peek(0).unwrap_or('\\');
                self.at += 1;
                parts.push(short(next).map_or_else(|| name(next), str::to_string));
            } else if self.peek(0) == Some('-') && self.peek(1).is_some_and(|c| c != ']') {
                let end = self.peek(1).unwrap_or(c);
                self.at += 2;
                parts.push(format!("{c} to {end}"));
            } else {
                parts.push(name(c));
            }
        }
        self.at += 1;
        let list = parts.join(", ");
        Row {
            depth: 0,
            piece: self.chars[from..self.at.min(self.chars.len())]
                .iter()
                .collect(),
            means: if not {
                format!("one character, but none of: {list}")
            } else {
                format!("one of: {list}")
            },
        }
    }

    fn group(&mut self, depth: usize) -> Vec<Row> {
        const KINDS: [(&str, &str); 6] = [
            ("(?<=", "look behind, this must come before:"),
            ("(?<!", "look behind, this must not come before:"),
            ("(?=", "look ahead, this must come next:"),
            ("(?!", "look ahead, this must not come next:"),
            ("(?:", "together:"),
            ("(?>", "together, never gives back:"),
        ];
        let (open, means) = match KINDS.iter().find(|(open, _)| self.starts(open)) {
            Some((open, means)) => ((*open).to_string(), (*means).to_string()),
            None => {
                self.groups += 1;
                ("(".to_string(), format!("remembered as \\{}:", self.groups))
            }
        };
        self.at += open.chars().count();
        let inner = self.sequence(depth + 1);
        self.at += 1;
        let mut rows = vec![Row {
            depth,
            piece: format!("{open} )"),
            means,
        }];
        rows.extend(inner);
        rows
    }

    fn sequence(&mut self, depth: usize) -> Vec<Row> {
        let mut rows: Vec<Row> = Vec::new();
        let mut word = false;
        while let Some(c) = self.peek(0) {
            if c == ')' {
                break;
            }
            let mut letter = false;
            let mut item = match c {
                '(' => self.group(depth),
                '[' => vec![self.class()],
                '\\' => {
                    let next = self.peek(1).unwrap_or('\\');
                    self.at += 2;
                    let means = match next {
                        '1'..='9' => format!("the same text as group {next} again"),
                        _ => short(next)
                            .map_or_else(|| format!("a real {}", name(next)), str::to_string),
                    };
                    vec![Row {
                        depth,
                        piece: format!("\\{next}"),
                        means,
                    }]
                }
                _ => {
                    self.at += 1;
                    let means = match c {
                        '.' => "any one character".to_string(),
                        '^' => "the start of the line".to_string(),
                        '$' => "the end of the line".to_string(),
                        '|' => "or".to_string(),
                        c => {
                            letter = true;
                            if c.is_alphabetic() {
                                format!("the letter `{c}`")
                            } else {
                                name(c)
                            }
                        }
                    };
                    vec![Row {
                        depth,
                        piece: c.to_string(),
                        means,
                    }]
                }
            };
            for row in &mut item {
                row.depth = row.depth.max(depth);
            }
            if let Some((mark, times)) = self.quantifier() {
                letter = false;
                let head = &mut item[0];
                head.piece.push_str(&mark);
                head.means = match head.means.strip_suffix(':') {
                    Some(means) if head.piece.starts_with('(') => format!("{means}, {times}:"),
                    _ => format!("{}, {times}", head.means),
                };
            }
            if letter
                && word
                && let Some(last) = rows.last_mut()
            {
                last.piece.push_str(&item[0].piece);
                last.means = format!("the text `{}`", last.piece);
            } else {
                rows.extend(item);
            }
            word = letter;
        }
        rows
    }
}

pub fn read_pattern(pattern: &str) -> Vec<Row> {
    let mut reader = Reader {
        chars: pattern.chars().collect(),
        at: 0,
        groups: 0,
    };
    reader.sequence(0)
}

pub fn narrate(run: &Run, now: usize) -> String {
    let Some(shot) = run.shots.get(now) else {
        return String::new();
    };
    match run.lang {
        Lang::Brainfuck => {
            let Some(symbol) = shot.at.and_then(|at| run.program.chars().nth(at)) else {
                return "the program is over".into();
            };
            let value = shot.cells.get(shot.ptr).copied().unwrap_or(0);
            match symbol {
                '+' => format!(
                    "`+` adds one to this box: {value} becomes {}",
                    value.wrapping_add(1)
                ),
                '-' => format!(
                    "`-` takes one away: {value} becomes {}",
                    value.wrapping_sub(1)
                ),
                '>' => "`>` moves the finger one box to the right".into(),
                '<' => "`<` moves the finger one box to the left".into(),
                '.' => format!("`.` prints this box as a character: number {value}"),
                ',' => "`,` reads the next character of the input into this box".into(),
                '[' if value == 0 => "`[` sees 0, so it jumps past its `]`".into(),
                '[' => format!("`[` sees {value}, not 0, so it goes into the loop"),
                _ if value == 0 => "`]` sees 0, so the loop is over".into(),
                _ => format!("`]` sees {value}, not 0, so it goes round again"),
            }
        }
        Lang::Befunge => {
            let symbol = shot
                .text
                .lines()
                .nth(shot.y)
                .and_then(|row| row.chars().nth(shot.x))
                .unwrap_or(' ');
            let top = shot.stack.last().copied().unwrap_or(0);
            if shot.quoting && symbol != '"' {
                return format!(
                    "text mode: {} goes on the pile as number {}",
                    name(symbol),
                    symbol as u32
                );
            }
            match symbol {
                '0'..='9' => format!("put {symbol} on the pile"),
                '>' => "walk to the right".into(),
                '<' => "walk to the left".into(),
                '^' => "walk up".into(),
                'v' => "walk down".into(),
                '+' | '-' | '*' | '/' | '%' => {
                    format!("take two numbers off the pile, put back the result of `{symbol}`")
                }
                '`' => "take two numbers: is the lower one greater? 1 for yes, 0 for no".into(),
                '!' => "turn 0 into 1, and anything else into 0".into(),
                '_' if top == 0 => "the top is 0, so go right".into(),
                '_' => format!("the top is {top}, not 0, so go left"),
                '|' if top == 0 => "the top is 0, so go down".into(),
                '|' => format!("the top is {top}, not 0, so go up"),
                ':' => format!("copy the top of the pile: {top}"),
                '\\' => "swap the two on top".into(),
                '$' => "throw the top away".into(),
                '.' => format!("take {top} off the pile and print it as a number"),
                ',' => format!("take {top} off the pile and print it as a character"),
                '#' => "jump over the next square".into(),
                '"' => "switch text mode on or off".into(),
                '&' => "read a number from the input".into(),
                '~' => "read a character from the input".into(),
                'g' => "get a character from the map".into(),
                'p' => "put a character into the map".into(),
                '@' => "stop".into(),
                _ => String::new(),
            }
        }
        Lang::Machine => {
            let at = shot.at.unwrap_or(0);
            match run.input.chars().nth(at) {
                None if shot.out == "yes" => "the text is over, in an accept state: yes".into(),
                None => "the text is over, not in an accept state: no".into(),
                Some(_) if shot.states.is_empty() => "it has nowhere to stand any more".into(),
                Some(c) => {
                    let next = run.shots.get(now + 1).map(|s| s.states.join(" and "));
                    match next.as_deref() {
                        Some("") | None => {
                            format!(
                                "in {}, read `{c}`: there is no arrow",
                                shot.states.join(" and ")
                            )
                        }
                        Some(next) => {
                            format!("in {}, read `{c}`: go to {next}", shot.states.join(" and "))
                        }
                    }
                }
            }
        }
        Lang::Markov => match shot.at.and_then(|at| run.program.lines().nth(at)) {
            None => "this is the text at the start".into(),
            Some(rule) => format!("the first rule that fits is `{}`", rule.trim()),
        },
        Lang::Ski => match ski_actor(&shot.text) {
            Some('I') => "next, `I` gives back the one thing after it".into(),
            Some('K') => "next, `K` keeps the first thing and drops the second".into(),
            Some(_) => "next, `S` hands the third thing to both of the others".into(),
            None => "nobody has enough to work with, so it is done".into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(pattern: &str) -> Vec<(usize, String, String)> {
        read_pattern(pattern)
            .into_iter()
            .map(|r| (r.depth, r.piece, r.means))
            .collect()
    }

    fn row(depth: usize, piece: &str, means: &str) -> (usize, String, String) {
        (depth, piece.into(), means.into())
    }

    #[test]
    fn reads_simple_patterns() {
        assert_eq!(
            read("ca.+"),
            [
                row(0, "ca", "the text `ca`"),
                row(0, ".+", "any one character, one or more times"),
            ]
        );
        assert_eq!(
            read("cou?"),
            [
                row(0, "co", "the text `co`"),
                row(0, "u?", "the letter `u`, maybe, maybe not"),
            ]
        );
        assert_eq!(read(r"\."), [row(0, r"\.", "a real `.`")]);
        assert_eq!(
            read("[^a-f_]{2,}"),
            [row(
                0,
                "[^a-f_]{2,}",
                "one character, but none of: a to f, `_`, 2 times or more"
            )]
        );
    }

    #[test]
    fn reads_groups_inside_out() {
        assert_eq!(
            read(r"(ha){2}(?=\d)\1"),
            [
                row(0, "( ){2}", r"remembered as \1, exactly 2 times:"),
                row(1, "ha", "the text `ha`"),
                row(0, "(?= )", "look ahead, this must come next:"),
                row(1, r"\d", "a digit"),
                row(0, r"\1", "the same text as group 1 again"),
            ]
        );
    }

    #[test]
    fn never_panics_on_half_a_pattern() {
        for pattern in [
            "(", "[", "[^", "\\", "a{", "a{2", "(?", "(?<", "*", "[a-", ")", "[]",
        ] {
            read_pattern(pattern);
        }
    }
}
