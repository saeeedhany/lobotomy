mod app;
mod art;
mod content;
mod editor;
mod explain;
mod judge;
mod lang;
mod pattern;
mod save;
mod theme;
mod ui;

use ratatui::crossterm::event::{
    self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyEventKind,
};
use ratatui::crossterm::execute;
use std::io::{self, stdout};
use std::time::{Duration, Instant};

const FRAME: Duration = Duration::from_millis(40);

const HELP: &str = "lobotomy: lose your old brain, one symbol at a time

usage: lobotomy

Regex, state machines, rewriting, brainfuck, befunge and combinators,
taught by questions. Progress is kept in ~/.local/share/lobotomy.

options:
  --help       show this text
  --version    show the version";

fn play(terminal: &mut ratatui::DefaultTerminal, app: &mut app::App) -> io::Result<()> {
    let mut last = Instant::now();
    while !app.quit {
        terminal.draw(|frame| ui::draw(frame, app))?;
        while event::poll(FRAME.saturating_sub(last.elapsed()))? {
            match event::read()? {
                Event::Key(key) if key.kind != KeyEventKind::Release => app.key(key),
                Event::Paste(text) => app.paste(&text),
                _ => {}
            }
            if app.quit {
                return Ok(());
            }
        }
        last = Instant::now();
        app.tick();
    }
    Ok(())
}

fn main() -> io::Result<()> {
    match std::env::args().nth(1).as_deref() {
        None => {}
        Some("--help" | "-h") => {
            println!("{HELP}");
            return Ok(());
        }
        Some("--version" | "-V") => {
            println!("lobotomy {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Some(other) => {
            eprintln!("lobotomy: I do not know `{other}`. Try --help.");
            std::process::exit(2);
        }
    }
    let save = save::Save::load().map_err(|error| {
        io::Error::other(format!("your saved progress cannot be read: {error}"))
    })?;
    let mut app = app::App::new(save);
    let mut terminal = ratatui::init();
    let _ = execute!(stdout(), EnableBracketedPaste);
    let result = play(&mut terminal, &mut app);
    let _ = execute!(stdout(), DisableBracketedPaste);
    ratatui::restore();
    result
}
