use super::{End, Run, Shot};

const STEPS: usize = 3000;
const LONGEST: usize = 3000;

#[derive(Clone, Debug, PartialEq)]
enum Term {
    Atom(char),
    Call(Box<Term>, Box<Term>),
}

use Term::{Atom, Call};

fn call(f: Term, x: Term) -> Term {
    Call(Box::new(f), Box::new(x))
}

fn parse(text: &str) -> Result<Term, String> {
    let mut levels: Vec<Option<Term>> = vec![None];
    for symbol in text.chars() {
        let part = match symbol {
            c if c.is_whitespace() => continue,
            '(' => {
                levels.push(None);
                continue;
            }
            ')' => {
                let done = levels.pop().flatten().ok_or("there are empty brackets")?;
                if levels.is_empty() {
                    return Err("there is a `)` with no `(` before it".into());
                }
                done
            }
            'S' | 'K' | 'I' => Atom(symbol),
            c if c.is_ascii_lowercase() => Atom(c),
            other => return Err(format!("`{other}` means nothing here")),
        };
        if let Some(top) = levels.last_mut() {
            *top = Some(match top.take() {
                Some(before) => call(before, part),
                None => part,
            });
        }
    }
    if levels.len() > 1 {
        return Err("there is a `(` that never closes".into());
    }
    levels
        .pop()
        .flatten()
        .ok_or_else(|| "there is nothing here yet".into())
}

fn print(term: &Term, out: &mut String) {
    match term {
        Atom(c) => out.push(*c),
        Call(f, x) => {
            print(f, out);
            out.push(' ');
            if matches!(**x, Call(..)) {
                out.push('(');
                print(x, out);
                out.push(')');
            } else {
                print(x, out);
            }
        }
    }
}

fn show(term: &Term) -> String {
    let mut out = String::new();
    print(term, &mut out);
    out
}

fn step(term: &Term) -> Option<Term> {
    let Call(f, x) = term else { return None };
    if **f == Atom('I') {
        return Some((**x).clone());
    }
    if let Call(g, y) = &**f {
        if **g == Atom('K') {
            return Some((**y).clone());
        }
        if let Call(h, z) = &**g
            && **h == Atom('S')
        {
            return Some(call(
                call((**z).clone(), (**x).clone()),
                call((**y).clone(), (**x).clone()),
            ));
        }
    }
    if let Some(next) = step(f) {
        return Some(call(next, (**x).clone()));
    }
    step(x).map(|next| call((**f).clone(), next))
}

fn find_actor(term: &Term) -> Option<char> {
    let Call(f, x) = term else { return None };
    let mut head = &**f;
    let mut given = 1;
    while let Call(g, _) = head {
        head = g;
        given += 1;
    }
    match head {
        Atom('I') => Some('I'),
        Atom('K') if given >= 2 => Some('K'),
        Atom('S') if given >= 3 => Some('S'),
        _ => find_actor(f).or_else(|| find_actor(x)),
    }
}

pub fn actor(text: &str) -> Option<char> {
    find_actor(&parse(text).ok()?)
}

pub fn tidy(text: &str) -> String {
    parse(text).map_or_else(|_| text.trim().to_string(), |term| show(&term))
}

pub fn run(run: &mut Run) {
    let whole = if run.input.trim().is_empty() {
        run.program.clone()
    } else {
        format!("({}) {}", run.program, run.input)
    };
    let mut term = match parse(&run.program).and_then(|_| parse(&whole)) {
        Ok(term) => term,
        Err(why) => {
            run.end = End::Broken(why);
            return;
        }
    };
    loop {
        let text = show(&term);
        run.out.clone_from(&text);
        let long = text.len() > LONGEST;
        run.shoot(|| Shot {
            text,
            ..Shot::default()
        });
        let Some(next) = step(&term) else { break };
        run.steps += 1;
        if long || run.steps >= STEPS {
            run.end = End::Endless;
            break;
        }
        term = next;
    }
}
