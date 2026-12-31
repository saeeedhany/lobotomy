use super::{End, Run, Shot};

const LONGEST: usize = 4000;
const STEPS: usize = 20_000;

struct Rule {
    line: usize,
    from: String,
    to: String,
    last: bool,
}

fn parse(program: &str) -> Result<Vec<Rule>, String> {
    let mut rules = Vec::new();
    for (line, body) in program.lines().enumerate() {
        if body.trim().is_empty() {
            continue;
        }
        let soft = body.find("->");
        let hard = body.find("=>");
        let (cut, last) = match (soft, hard) {
            (Some(a), Some(b)) if b < a => (b, true),
            (Some(a), _) => (a, false),
            (None, Some(b)) => (b, true),
            (None, None) => return Err(format!("line {} has no arrow in it", line + 1)),
        };
        rules.push(Rule {
            line,
            from: body[..cut].trim().to_string(),
            to: body[cut + 2..].trim().to_string(),
            last,
        });
    }
    Ok(rules)
}

pub fn run(run: &mut Run) {
    let rules = match parse(&run.program) {
        Ok(rules) => rules,
        Err(why) => {
            run.end = End::Broken(why);
            return;
        }
    };
    let mut text = run.input.clone();
    let first = text.clone();
    run.shoot(|| Shot {
        text: first,
        ..Shot::default()
    });
    while let Some((rule, at)) = rules
        .iter()
        .find_map(|rule| text.find(&rule.from).map(|at| (rule, at)))
    {
        text.replace_range(at..at + rule.from.len(), &rule.to);
        run.steps += 1;
        let now = text.clone();
        let line = rule.line;
        run.shoot(|| Shot {
            at: Some(line),
            text: now,
            ..Shot::default()
        });
        if rule.last {
            break;
        }
        if run.steps >= STEPS || text.len() > LONGEST {
            run.end = End::Endless;
            break;
        }
    }
    run.out = text;
}
