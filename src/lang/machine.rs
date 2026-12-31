use super::{End, Run, Shot};

pub fn run(run: &mut Run) {
    let mut start = None;
    let mut accept: Vec<String> = Vec::new();
    let mut moves: Vec<(String, char, String)> = Vec::new();
    for (line, body) in run.program.lines().enumerate() {
        let words: Vec<&str> = body.split_whitespace().collect();
        match words.as_slice() {
            [] => {}
            ["start", state] => start = Some(state.to_string()),
            ["accept", states @ ..] => accept.extend(states.iter().map(|s| s.to_string())),
            [from, symbol, to] if symbol.chars().count() == 1 => {
                moves.push((
                    from.to_string(),
                    symbol.chars().next().unwrap_or('.'),
                    to.to_string(),
                ));
            }
            _ => {
                run.end = End::Broken(format!(
                    "line {} should read: from, one symbol, to",
                    line + 1
                ));
                return;
            }
        }
    }
    let Some(start) = start else {
        run.end = End::Broken("no line says where to `start`".into());
        return;
    };
    let mut states = vec![start];
    let input: Vec<char> = run.input.chars().collect();
    for at in 0..=input.len() {
        let now = states.clone();
        let good = at == input.len() && now.iter().any(|s| accept.contains(s));
        let word = if at < input.len() {
            ""
        } else if good {
            "yes"
        } else {
            "no"
        };
        run.shoot(|| Shot {
            at: Some(at),
            states: now,
            out: word.to_string(),
            ..Shot::default()
        });
        run.steps += 1;
        if at == input.len() {
            run.out = word.to_string();
            return;
        }
        let mut next: Vec<String> = Vec::new();
        for (from, symbol, to) in &moves {
            let fits = *symbol == '.' || *symbol == input[at];
            if fits && states.contains(from) && !next.contains(to) {
                next.push(to.clone());
            }
        }
        states = next;
    }
}
