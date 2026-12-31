use fancy_regex::{Regex, RegexBuilder};

pub type Span = (usize, usize);

fn build(pattern: &str) -> Result<Regex, String> {
    RegexBuilder::new(&format!("(?m){pattern}"))
        .backtrack_limit(100_000)
        .build()
        .map_err(|error| {
            let text = error.to_string();
            let line = text.lines().last().unwrap_or("").trim();
            line.trim_start_matches("error: ").to_string()
        })
}

pub fn spans(pattern: &str, text: &str) -> Result<Vec<Span>, String> {
    if pattern.is_empty() {
        return Ok(Vec::new());
    }
    let regex = build(pattern)?;
    let mut found = Vec::new();
    let mut base = 0;
    for line in text.split('\n') {
        for hit in regex.find_iter(line) {
            let hit = hit.map_err(|_| "it ran out of patience while backtracking".to_string())?;
            found.push((base + hit.start(), base + hit.end()));
        }
        base += line.len() + 1;
    }
    Ok(found)
}

pub type Try = (usize, Option<usize>);

pub fn walk(pattern: &str, text: &str) -> Vec<Try> {
    let Ok(regex) = build(pattern) else {
        return Vec::new();
    };
    let mut tries = Vec::new();
    let mut base = 0;
    for line in text.split('\n') {
        let mut free = 0;
        for (at, _) in line.char_indices() {
            if at < free {
                continue;
            }
            let hit = regex
                .find_from_pos(line, at)
                .ok()
                .flatten()
                .filter(|hit| hit.start() == at)
                .map(|hit| hit.end());
            tries.push((base + at, hit.map(|end| base + end)));
            free = hit.unwrap_or(0);
        }
        base += line.len() + 1;
    }
    tries
}

pub struct Swap {
    pub pattern: String,
    with: String,
    every: bool,
}

pub fn parse_swap(command: &str) -> Result<Swap, String> {
    let mut chars = command.trim_start().chars();
    if chars.next() != Some('s') {
        return Err("start with `s`, as in `s/old/new/`".into());
    }
    let cut = chars
        .next()
        .ok_or("after `s` comes a separator, usually `/`")?;
    let mut parts = vec![String::new()];
    while let Some(c) = chars.next() {
        if c == cut {
            parts.push(String::new());
            continue;
        }
        let Some(part) = parts.last_mut() else { break };
        if c == '\\' {
            match chars.next() {
                Some(next) if next == cut => part.push(cut),
                Some(next) => part.extend(['\\', next]),
                None => part.push('\\'),
            }
        } else {
            part.push(c);
        }
    }
    let [pattern, with, flags] = parts.as_slice() else {
        return Err(format!("I need three separators: `s{cut}old{cut}new{cut}`"));
    };
    if pattern.is_empty() {
        return Err("the part to look for is empty".into());
    }
    if !matches!(flags.trim(), "" | "g") {
        return Err("the only flag here is `g`".into());
    }
    Ok(Swap {
        pattern: pattern.clone(),
        with: with.clone(),
        every: flags.trim() == "g",
    })
}

pub fn apply(swap: &Swap, text: &str) -> Result<String, String> {
    let regex = build(&swap.pattern)?;
    let mut lines = Vec::new();
    for line in text.lines() {
        let mut out = String::new();
        let mut from = 0;
        for caps in regex.captures_iter(line) {
            let caps = caps.map_err(|_| "it ran out of patience while backtracking".to_string())?;
            let Some(whole) = caps.get(0) else { continue };
            out.push_str(&line[from..whole.start()]);
            let mut with = swap.with.chars();
            while let Some(c) = with.next() {
                match c {
                    '&' => out.push_str(whole.as_str()),
                    '\\' => match with.next() {
                        Some(d) if d.is_ascii_digit() => {
                            let group = d as usize - '0' as usize;
                            if group >= caps.len() {
                                return Err(format!("there is no group {group} to put back"));
                            }
                            out.push_str(caps.get(group).map_or("", |m| m.as_str()));
                        }
                        Some(other) => out.push(other),
                        None => out.push('\\'),
                    },
                    c => out.push(c),
                }
            }
            from = whole.end();
            if !swap.every {
                break;
            }
        }
        out.push_str(&line[from..]);
        lines.push(out);
    }
    Ok(lines.join("\n"))
}

pub fn swap(command: &str, text: &str) -> Result<String, String> {
    apply(&parse_swap(command)?, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swaps_like_sed() {
        assert_eq!(swap("s/a/b/", "aa\naa").unwrap(), "ba\nba");
        assert_eq!(swap("s/a/b/g", "aa").unwrap(), "bb");
        assert_eq!(swap(r"s/(\w+) (\w+)/\2 \1/", "one two").unwrap(), "two one");
        assert_eq!(swap("s/o/[&]/g", "foo").unwrap(), "f[o][o]");
        assert_eq!(swap(r"s/\//./g", "a/b").unwrap(), "a.b");
        assert_eq!(swap("s#/#.#g", "a/b").unwrap(), "a.b");
        assert!(swap("s/a/b", "a").is_err());
        assert!(swap(r"s/a/\1/", "a").is_err());
    }

    #[test]
    fn walks_like_the_engine() {
        assert_eq!(
            walk("ab", "aab\nab"),
            [(0, None), (1, Some(3)), (4, Some(6))]
        );
    }

    #[test]
    fn finds_spans_line_by_line() {
        assert_eq!(spans("^a", "a\nba\na").unwrap(), [(0, 1), (5, 6)]);
        assert_eq!(spans("", "abc").unwrap(), []);
        assert!(spans("(", "a").is_err());
    }
}
