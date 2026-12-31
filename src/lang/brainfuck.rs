use super::{End, MAX_STEPS, Run, Shot};

const TAPE: usize = 30_000;

fn jumps(program: &[char]) -> Result<Vec<usize>, String> {
    let mut table = vec![0; program.len()];
    let mut open = Vec::new();
    for (at, symbol) in program.iter().enumerate() {
        match symbol {
            '[' => open.push(at),
            ']' => {
                let start = open.pop().ok_or("there is a `]` with no `[` before it")?;
                table[start] = at;
                table[at] = start;
            }
            _ => {}
        }
    }
    if open.is_empty() {
        Ok(table)
    } else {
        Err("there is a `[` that never closes".into())
    }
}

pub fn run(run: &mut Run) {
    let program: Vec<char> = run.program.chars().collect();
    let table = match jumps(&program) {
        Ok(table) => table,
        Err(why) => {
            run.end = End::Broken(why);
            return;
        }
    };
    let mut input = run.input.clone().into_bytes().into_iter();
    let mut tape = vec![0u8; TAPE];
    let mut out = Vec::new();
    let mut ptr = 0;
    let mut far = 0;
    let mut at = 0;
    while at < program.len() {
        let symbol = program[at];
        if !"+-<>.,[]".contains(symbol) {
            at += 1;
            continue;
        }
        if run.steps >= MAX_STEPS {
            run.end = End::Endless;
            break;
        }
        run.shoot(|| Shot {
            at: Some(at),
            ptr,
            cells: tape[..=far].to_vec(),
            out: String::from_utf8_lossy(&out).into_owned(),
            ..Shot::default()
        });
        run.steps += 1;
        match symbol {
            '+' => tape[ptr] = tape[ptr].wrapping_add(1),
            '-' => tape[ptr] = tape[ptr].wrapping_sub(1),
            '>' if ptr + 1 == TAPE => {
                run.end = End::Broken("you walked off the right end of the tape".into());
                break;
            }
            '>' => {
                ptr += 1;
                far = far.max(ptr);
            }
            '<' if ptr == 0 => {
                run.end = End::Broken("you walked off the left end of the tape".into());
                break;
            }
            '<' => ptr -= 1,
            '.' => out.push(tape[ptr]),
            ',' => tape[ptr] = input.next().unwrap_or(0),
            '[' if tape[ptr] == 0 => at = table[at],
            ']' if tape[ptr] != 0 => at = table[at],
            _ => {}
        }
        at += 1;
    }
    run.out = String::from_utf8_lossy(&out).into_owned();
    let last = run.out.clone();
    run.shoot(|| Shot {
        ptr,
        cells: tape[..=far].to_vec(),
        out: last,
        ..Shot::default()
    });
}
