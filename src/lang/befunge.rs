use super::{End, Run, Shot};

const STEPS: usize = 200_000;

pub fn run(run: &mut Run) {
    let mut grid: Vec<Vec<char>> = run.program.lines().map(|l| l.chars().collect()).collect();
    let width = grid.iter().map(Vec::len).max().unwrap_or(0);
    if width == 0 {
        run.end = End::Broken("the grid is empty".into());
        return;
    }
    for row in &mut grid {
        row.resize(width, ' ');
    }
    let height = grid.len();
    let mut input = run
        .input
        .clone()
        .chars()
        .collect::<Vec<_>>()
        .into_iter()
        .peekable();
    let (mut x, mut y) = (0usize, 0usize);
    let (mut dx, mut dy) = (1i32, 0i32);
    let mut stack: Vec<i64> = Vec::new();
    let mut quoting = false;
    let mut out = String::new();
    loop {
        if run.steps >= STEPS {
            run.end = End::Endless;
            break;
        }
        let symbol = grid[y][x];
        if symbol != ' ' || quoting {
            let text = grid
                .iter()
                .map(|row| row.iter().collect::<String>())
                .collect::<Vec<_>>()
                .join("\n");
            let (seen, said) = (stack.clone(), out.clone());
            run.shoot(|| Shot {
                x,
                y,
                stack: seen,
                quoting,
                text,
                out: said,
                ..Shot::default()
            });
        }
        run.steps += 1;
        let mut pop = || stack.pop().unwrap_or(0);
        let mut hop = 1;
        if quoting && symbol != '"' {
            stack.push(symbol as i64);
        } else {
            match symbol {
                '"' => quoting = !quoting,
                '0'..='9' => stack.push(symbol as i64 - '0' as i64),
                '+' | '-' | '*' | '/' | '%' | '`' => {
                    let b = pop();
                    let a = pop();
                    stack.push(match symbol {
                        '+' => a.wrapping_add(b),
                        '-' => a.wrapping_sub(b),
                        '*' => a.wrapping_mul(b),
                        '/' => a.checked_div(b).unwrap_or(0),
                        '%' => a.checked_rem(b).unwrap_or(0),
                        _ => i64::from(a > b),
                    });
                }
                '!' => {
                    let a = pop();
                    stack.push(i64::from(a == 0));
                }
                '>' => (dx, dy) = (1, 0),
                '<' => (dx, dy) = (-1, 0),
                '^' => (dx, dy) = (0, -1),
                'v' => (dx, dy) = (0, 1),
                '_' => (dx, dy) = if pop() == 0 { (1, 0) } else { (-1, 0) },
                '|' => (dx, dy) = if pop() == 0 { (0, 1) } else { (0, -1) },
                ':' => {
                    let a = pop();
                    stack.extend([a, a]);
                }
                '\\' => {
                    let b = pop();
                    let a = pop();
                    stack.extend([b, a]);
                }
                '$' => {
                    pop();
                }
                '.' => out.push_str(&format!("{} ", pop())),
                ',' => out.push(
                    u32::try_from(pop())
                        .ok()
                        .and_then(char::from_u32)
                        .unwrap_or('?'),
                ),
                '#' => hop = 2,
                '~' => stack.push(input.next().map_or(-1, |c| c as i64)),
                '&' => {
                    while input.next_if(|c| !c.is_ascii_digit()).is_some() {}
                    let mut digits = String::new();
                    while let Some(digit) = input.next_if(|c| c.is_ascii_digit()) {
                        digits.push(digit);
                    }
                    stack.push(digits.parse().unwrap_or(-1));
                }
                'g' | 'p' => {
                    let row = pop();
                    let column = pop();
                    let inside =
                        (0..height as i64).contains(&row) && (0..width as i64).contains(&column);
                    if !inside {
                        run.end = End::Broken(format!(
                            "there is no square at column {column}, row {row}"
                        ));
                        break;
                    }
                    let square = &mut grid[row as usize][column as usize];
                    if symbol == 'g' {
                        stack.push(*square as i64);
                    } else {
                        let value = pop();
                        *square = u32::try_from(value)
                            .ok()
                            .and_then(char::from_u32)
                            .unwrap_or('?');
                    }
                }
                '@' => break,
                ' ' => {}
                other => {
                    run.end = End::Broken(format!("`{other}` is not an instruction"));
                    break;
                }
            }
        }
        x = (x as i32 + dx * hop).rem_euclid(width as i32) as usize;
        y = (y as i32 + dy * hop).rem_euclid(height as i32) as usize;
    }
    run.out = out;
}
