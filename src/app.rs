use crate::content::{self, Kind, Lang, Patient, Step, Tool, Track};
use crate::editor::Editor;
use crate::judge;
use crate::lang::{self, Run};
use crate::pattern::{self, Try};
use crate::save::Save;
use crate::theme::{self, THEMES};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::cell::Cell;
use std::time::{SystemTime, UNIX_EPOCH};

pub const FULL: u8 = 10;
pub const MENU: [&str; 7] = [
    "Continue",
    "The six worlds",
    "Intensive care",
    "Shock therapy",
    "Codex",
    "Free lab",
    "Themes",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    Map,
    Lesson,
    Done,
    Blackout,
    Codex,
    Lab,
    Ward,
    Themes,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Voice {
    Doctor,
    You,
    Right,
    Wrong,
    Hint,
    Answer,
}

#[derive(Default)]
pub struct Tape {
    pub run: Option<Run>,
    pub tries: Vec<Try>,
    pub slow: bool,
    pub shot: usize,
    pub playing: bool,
    pub watch: bool,
}

impl Tape {
    fn load(&mut self, run: Option<Run>, play: bool) {
        self.slow = false;
        self.tries.clear();
        let last = run.as_ref().map_or(0, |r| r.shots.len().saturating_sub(1));
        self.shot = if play { 0 } else { last };
        self.playing = play && last > 0;
        self.watch = play && last > 0;
        self.run = run;
    }

    fn search(&mut self, pattern: &str, text: &str) {
        *self = Tape {
            tries: pattern::walk(pattern, text),
            ..Tape::default()
        };
        self.playing = !self.tries.is_empty();
        self.watch = self.playing;
    }

    pub fn fresh(&self) -> bool {
        self.shot == 0 && !self.playing && self.last() > 0
    }

    pub fn last(&self) -> usize {
        if !self.tries.is_empty() {
            return self.tries.len();
        }
        self.run
            .as_ref()
            .map_or(0, |r| r.shots.len().saturating_sub(1))
    }

    fn tick(&mut self, tick: u64) {
        if !self.playing {
            return;
        }
        let last = self.last();
        let every = match last {
            0..=24 if self.slow => 25,
            _ if self.slow => 5,
            0..=20 => 10,
            21..=60 => 4,
            _ => 1,
        };
        if tick.is_multiple_of(every) {
            self.shot = (self.shot + 1 + last / 300).min(last);
            self.playing = self.shot < last;
        }
    }

    fn key(&mut self, key: KeyCode) -> bool {
        let last = self.last();
        match key {
            KeyCode::Left => self.shot = self.shot.saturating_sub(1),
            KeyCode::Right => self.shot = (self.shot + 1).min(last),
            KeyCode::Home => self.shot = 0,
            KeyCode::End => self.shot = last,
            KeyCode::Char(' ') => {
                if self.shot == last {
                    self.shot = 0;
                }
                self.playing = !self.playing;
                return true;
            }
            _ => return false,
        }
        self.playing = false;
        true
    }

    fn toggle(&mut self) {
        if self.run.is_some() {
            self.watch = !self.watch;
            if self.watch && self.shot == self.last() {
                self.shot = 0;
            }
            self.playing = false;
        }
    }
}

pub struct Play {
    pub place: Option<(usize, usize)>,
    pub steps: Vec<Step>,
    pub at: usize,
    pub cells: u8,
    pub log: Vec<(Voice, String)>,
    pub typed: usize,
    pub editor: Editor,
    pub choice: usize,
    pub struck: Vec<bool>,
    pub cases: Vec<Option<bool>>,
    pub hints: usize,
    pub solved: bool,
    pub revealed: bool,
    pub tape: Tape,
    pub leaving: bool,
    pub hurt: u8,
    pub patient: Option<usize>,
    pub tries: usize,
    pub won: Option<u64>,
    pub homes: Vec<(usize, usize)>,
    pub book: Option<usize>,
    pub scroll: Option<usize>,
    pub seen: Cell<(usize, usize)>,
}

impl Play {
    pub fn step(&self) -> &Step {
        &self.steps[self.at]
    }

    pub fn many(step: &Step) -> bool {
        step.kind == Kind::Code
            && matches!(
                step.lang,
                Some(Lang::Machine | Lang::Markov | Lang::Befunge)
            )
    }

    fn say(&mut self, voice: Voice, text: impl Into<String>) {
        self.log.push((voice, text.into()));
        self.typed = 0;
        self.scroll = None;
    }

    fn turn(&mut self, by: usize) {
        let count = self.struck.len();
        for _ in 0..count {
            self.choice = (self.choice + by) % count;
            if !self.struck[self.choice] {
                break;
            }
        }
    }

    pub fn home(&self) -> (usize, usize) {
        self.homes[self.at]
    }

    fn page_by(&mut self, down: bool) {
        let (now, most) = self.seen.get();
        self.scroll = Some(if down {
            (now + 5).min(most)
        } else {
            now.saturating_sub(5)
        });
    }

    fn search(&mut self) {
        let step = self.step();
        let text = judge::full_text(step, self.revealed);
        let typed = self.editor.text();
        let pattern = if step.kind == Kind::Replace {
            pattern::parse_swap(&typed).map_or(String::new(), |swap| swap.pattern)
        } else {
            typed
        };
        if !pattern.is_empty() {
            self.tape.search(&pattern, &text);
        }
    }

    fn try_it(&mut self) {
        let step = self.step();
        let Some(language) = step.lang else { return };
        let case = self.cases.iter().position(|c| *c == Some(false));
        let input = step
            .tests
            .get(case.unwrap_or(0))
            .map_or("", |test| &test.input);
        let run = lang::run(language, &self.editor.text(), input);
        if let (lang::End::Broken(why), true) = (&run.end, run.shots.len() < 2) {
            let why = why.clone();
            self.say(Voice::Wrong, why);
        }
        self.tape.load(Some(run), true);
        self.tape.slow = self.tape.last() <= 24;
    }

    fn typing(&self) -> bool {
        self.log
            .last()
            .is_some_and(|(_, text)| self.typed < text.chars().count())
    }
}

pub struct Lab {
    pub lang: Option<Lang>,
    pub program: Editor,
    pub input: Editor,
    pub on_input: bool,
    pub tape: Tape,
}

pub struct App {
    pub tracks: Vec<Track>,
    pub patients: Vec<Patient>,
    pub ward: usize,
    pub theme: usize,
    pub since: u64,
    pub save: Save,
    pub screen: Screen,
    pub tick: u64,
    pub menu: usize,
    pub track: usize,
    pub lesson: usize,
    pub play: Option<Play>,
    pub codex: usize,
    pub lab: Lab,
    pub notice: String,
    pub skip: bool,
    pub quit: bool,
    pub last: (u8, usize),
    seed: u64,
}

fn samples(lang: Option<Lang>) -> (&'static str, &'static str) {
    match lang {
        None => (
            r"\b\w+@\w+\.\w+\b",
            "write to omar@example.com\nor sara@site.org, not to me@home",
        ),
        Some(Lang::Machine) => (
            "start even\naccept even\neven 0 even\neven 1 odd\nodd 0 odd\nodd 1 even",
            "10110",
        ),
        Some(Lang::Markov) => ("|0 -> 0||\n1 -> 0|\n0 -> ", "1101"),
        Some(Lang::Brainfuck) => (",[>++++[-<-------->]<.,]", "brain"),
        Some(Lang::Befunge) => ("&>:.1-:v\n ^     _@", "5"),
        Some(Lang::Ski) => ("S (K (S I)) K", "x y"),
    }
}

impl App {
    pub fn new(save: Save) -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(7, |t| t.as_nanos() as u64)
            | 1;
        theme::wear(theme::find(&save.theme));
        let mut app = App {
            tracks: content::load(),
            patients: content::patients(),
            ward: 0,
            theme: theme::worn(),
            since: 0,
            save,
            screen: Screen::Title,
            tick: 0,
            menu: 0,
            track: 0,
            lesson: 0,
            play: None,
            codex: 0,
            lab: Lab {
                lang: None,
                program: Editor::default(),
                input: Editor::default(),
                on_input: false,
                tape: Tape::default(),
            },
            notice: String::new(),
            skip: false,
            quit: false,
            last: (0, 0),
            seed,
        };
        app.set_lab(None);
        app.go_to_next();
        app
    }

    fn random(&mut self, below: usize) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 8) as usize % below.max(1)
    }

    fn key_of(&self, track: usize, lesson: usize) -> String {
        let track = &self.tracks[track];
        format!("{}/{}", track.id, track.lessons[lesson].id)
    }

    pub fn best(&self, track: usize, lesson: usize) -> Option<u8> {
        self.save.done.get(&self.key_of(track, lesson)).copied()
    }

    pub fn open(&self, track: usize, lesson: usize) -> bool {
        self.best(track, lesson).is_some()
            || match (track, lesson) {
                (0, 0) => true,
                (t, 0) => self
                    .best(t - 1, self.tracks[t - 1].lessons.len() - 1)
                    .is_some(),
                (t, l) => self.best(t, l - 1).is_some(),
            }
    }

    pub fn total(&self) -> usize {
        self.tracks.iter().map(|t| t.lessons.len()).sum()
    }

    pub fn finished(&self) -> usize {
        self.places()
            .into_iter()
            .filter(|(t, l)| self.best(*t, *l).is_some())
            .count()
    }

    pub fn places(&self) -> Vec<(usize, usize)> {
        self.tracks
            .iter()
            .enumerate()
            .flat_map(|(t, track)| (0..track.lessons.len()).map(move |l| (t, l)))
            .collect()
    }

    pub fn next_place(&self) -> Option<(usize, usize)> {
        self.places()
            .into_iter()
            .find(|(t, l)| self.best(*t, *l).is_none())
    }

    fn go_to_next(&mut self) {
        if let Some((track, lesson)) = self.next_place() {
            (self.track, self.lesson) = (track, lesson);
        }
    }

    pub fn terms(&self) -> Vec<(usize, &Step, bool)> {
        self.places()
            .into_iter()
            .flat_map(|(t, l)| {
                let known = self.best(t, l).is_some();
                self.tracks[t].lessons[l]
                    .steps
                    .iter()
                    .filter(|s| s.kind == Kind::Define)
                    .map(move |s| (t, s, known))
            })
            .collect()
    }

    pub fn tools(&self, (track, lesson): (usize, usize)) -> Vec<&Tool> {
        let mut out: Vec<&Tool> = Vec::new();
        for lesson in self.tracks[track].lessons[..=lesson].iter().rev() {
            for tool in &lesson.tools {
                if out.iter().all(|t| t.sign != tool.sign) {
                    out.push(tool);
                }
            }
        }
        out
    }

    fn begin(
        &mut self,
        place: Option<(usize, usize)>,
        mut steps: Vec<Step>,
        homes: Vec<(usize, usize)>,
    ) {
        for step in &mut steps {
            for at in (1..step.options.len()).rev() {
                let other = self.random(at + 1);
                step.options.swap(at, other);
            }
        }
        self.play = Some(Play {
            place,
            steps,
            at: 0,
            cells: FULL,
            log: Vec::new(),
            typed: 0,
            editor: Editor::default(),
            choice: 0,
            struck: Vec::new(),
            cases: Vec::new(),
            hints: 0,
            solved: false,
            revealed: false,
            tape: Tape::default(),
            leaving: false,
            hurt: 0,
            patient: None,
            tries: 0,
            won: None,
            homes,
            book: None,
            scroll: None,
            seen: Cell::default(),
        });
        self.screen = Screen::Lesson;
        self.set_step();
    }

    fn set_step(&mut self) {
        let Some(play) = &mut self.play else { return };
        let step = play.step().clone();
        play.log.clear();
        play.say(Voice::Doctor, step.say.clone());
        play.editor = Editor::new(&step.starter, Play::many(&step));
        play.choice = 0;
        play.struck = vec![false; step.options.len()];
        play.cases = vec![None; step.tests.len()];
        play.hints = 0;
        play.solved = matches!(step.kind, Kind::Define | Kind::Watch);
        play.revealed = false;
        play.tape = Tape::default();
        play.won = None;
        play.leaving = false;
        play.book = None;
        if step.kind == Kind::Watch {
            if let Some(demo) = &step.demo {
                let run = lang::run(demo.lang, &demo.program, &demo.input);
                play.tape.load(Some(run), true);
            } else if step.command.is_empty() {
                play.tape.search(&step.pattern, &step.text);
            } else if let Ok(swap) = pattern::parse_swap(&step.command) {
                play.tape.search(&swap.pattern, &step.text);
            }
            play.tape.slow = true;
            play.tape.playing = false;
        }
    }

    pub fn start(&mut self, track: usize, lesson: usize) {
        (self.track, self.lesson) = (track, lesson);
        let steps = self.tracks[track].lessons[lesson].steps.clone();
        let homes = vec![(track, lesson); steps.len()];
        self.begin(Some((track, lesson)), steps, homes);
    }

    fn shock(&mut self) {
        let mut pool: Vec<(Step, (usize, usize))> = self
            .places()
            .into_iter()
            .filter(|(t, l)| self.best(*t, *l).is_some())
            .flat_map(|(t, l)| {
                let steps = self.tracks[t].lessons[l].steps.iter().cloned();
                steps.map(move |step| (step, (t, l)))
            })
            .filter(|(step, _)| !matches!(step.kind, Kind::Define | Kind::Watch))
            .collect();
        let mut steps = Vec::new();
        while steps.len() < 6 && !pool.is_empty() {
            let at = self.random(pool.len());
            steps.push(pool.swap_remove(at));
        }
        if steps.is_empty() {
            self.notice =
                "There is nothing to shock yet. Finish one lesson, then come back.".into();
        } else {
            let (steps, homes) = steps.into_iter().unzip();
            self.begin(None, steps, homes);
        }
    }

    pub fn tick(&mut self) {
        self.tick += 1;
        let tick = self.tick;
        if self.screen == Screen::Lab {
            self.lab.tape.tick(tick);
        }
        if self.screen == Screen::Lesson
            && let Some(play) = &mut self.play
        {
            play.hurt = play.hurt.saturating_sub(1);
            if play.typing() {
                play.typed += 5;
            } else if play.book.is_none() {
                play.tape.tick(tick);
            }
        }
    }

    pub fn paste(&mut self, text: &str) {
        match self.screen {
            Screen::Lesson => {
                if let Some(play) = &mut self.play
                    && !play.solved
                    && !play.tape.watch
                {
                    play.editor.paste(text);
                }
            }
            Screen::Lab => {
                self.lab.tape.watch = false;
                let lab = &mut self.lab;
                if lab.on_input {
                    lab.input.paste(text);
                } else {
                    lab.program.paste(text);
                }
            }
            _ => {}
        }
    }

    pub fn key(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.quit = true;
            return;
        }
        self.notice.clear();
        let place = |app: &App| (app.screen, app.play.as_ref().map(|play| play.at));
        let before = place(self);
        self.route(key);
        if place(self) != before {
            self.since = self.tick;
        }
    }

    fn route(&mut self, key: KeyEvent) {
        if key.code == KeyCode::F(2) && self.screen != Screen::Themes {
            self.choose_theme((theme::worn() + 1) % THEMES.len());
            self.notice = format!("Theme: {}", theme::look().name);
            return;
        }
        match self.screen {
            Screen::Title => self.title_key(key.code),
            Screen::Map => self.map_key(key.code),
            Screen::Lesson => self.lesson_key(key),
            Screen::Done => self.done_key(key.code),
            Screen::Blackout => self.blackout_key(key.code),
            Screen::Codex => self.codex_key(key.code),
            Screen::Lab => self.lab_key(key),
            Screen::Ward => self.ward_key(key.code),
            Screen::Themes => self.themes_key(key.code),
        }
    }

    fn title_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Up | KeyCode::Char('k') => {
                self.menu = (self.menu + MENU.len() - 1) % MENU.len();
            }
            KeyCode::Down | KeyCode::Char('j') => self.menu = (self.menu + 1) % MENU.len(),
            KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
            KeyCode::Enter => match self.menu {
                0 => match self.next_place() {
                    Some((track, lesson)) => self.start(track, lesson),
                    None => self.screen = Screen::Map,
                },
                1 => self.screen = Screen::Map,
                2 => self.screen = Screen::Ward,
                3 => self.shock(),
                4 => self.screen = Screen::Codex,
                5 => self.screen = Screen::Lab,
                _ => {
                    self.theme = theme::worn();
                    self.screen = Screen::Themes;
                }
            },
            _ => {}
        }
    }

    fn choose_theme(&mut self, at: usize) {
        theme::wear(at);
        self.theme = at;
        self.save.theme = theme::look().id.to_string();
        if let Err(error) = self.save.write() {
            self.notice = format!("I could not save your theme: {error}");
        }
    }

    fn themes_key(&mut self, key: KeyCode) {
        let count = THEMES.len();
        match key {
            KeyCode::Up | KeyCode::Char('k') => self.theme = (self.theme + count - 1) % count,
            KeyCode::Down | KeyCode::Char('j') => self.theme = (self.theme + 1) % count,
            KeyCode::Enter => {
                self.choose_theme(self.theme);
                self.screen = Screen::Title;
            }
            KeyCode::Esc | KeyCode::Char('q') => {
                self.theme = theme::find(&self.save.theme);
                self.screen = Screen::Title;
            }
            _ => {}
        }
        theme::wear(self.theme);
    }

    pub fn par(&self, at: usize) -> usize {
        let step = &self.patients[at].step;
        judge::size(step, &step.solution)
    }

    pub fn rescued(&self, at: usize) -> Option<usize> {
        self.save.saved.get(&self.patients[at].id).copied()
    }

    fn ward_key(&mut self, key: KeyCode) {
        let count = self.patients.len();
        let world = self.patients[self.ward].world;
        let first = |world: usize| self.patients.iter().position(|p| p.world == world);
        match key {
            KeyCode::Esc | KeyCode::Char('q') => self.screen = Screen::Title,
            KeyCode::Up | KeyCode::Char('k') => self.ward = (self.ward + count - 1) % count,
            KeyCode::Down | KeyCode::Char('j') => self.ward = (self.ward + 1) % count,
            KeyCode::Right | KeyCode::Tab | KeyCode::Char('l') => {
                self.ward = first((world + 1) % 6).unwrap_or(0);
            }
            KeyCode::Left | KeyCode::BackTab | KeyCode::Char('h') => {
                self.ward = first((world + 5) % 6).unwrap_or(0);
            }
            KeyCode::Enter => self.operate(self.ward),
            _ => {}
        }
    }

    pub fn operate(&mut self, at: usize) {
        self.ward = at;
        let patient = self.patients[at].clone();
        let last = self.tracks[patient.world].lessons.len() - 1;
        self.begin(None, vec![patient.step], vec![(patient.world, last)]);
        if let Some(play) = &mut self.play {
            play.patient = Some(at);
        }
    }

    fn map_key(&mut self, key: KeyCode) {
        let armed = std::mem::take(&mut self.skip);
        let worlds = self.tracks.len();
        let rooms = self.tracks[self.track].lessons.len();
        match key {
            KeyCode::Esc | KeyCode::Char('q') => self.screen = Screen::Title,
            KeyCode::Right | KeyCode::Tab | KeyCode::Char('l') => {
                self.track = (self.track + 1) % worlds;
                self.lesson = 0;
            }
            KeyCode::Left | KeyCode::BackTab | KeyCode::Char('h') => {
                self.track = (self.track + worlds - 1) % worlds;
                self.lesson = 0;
            }
            KeyCode::Up | KeyCode::Char('k') => self.lesson = (self.lesson + rooms - 1) % rooms,
            KeyCode::Down | KeyCode::Char('j') => self.lesson = (self.lesson + 1) % rooms,
            KeyCode::Enter if armed || self.open(self.track, self.lesson) => {
                self.start(self.track, self.lesson);
            }
            KeyCode::Enter => {
                self.skip = true;
                self.notice =
                    "You have not reached this room yet. Press enter again to break in.".into();
            }
            _ => {}
        }
    }

    fn done_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Enter => {
                let place = self.play.take().and_then(|play| play.place);
                let after = place.and_then(|(t, l)| {
                    if l + 1 < self.tracks[t].lessons.len() {
                        Some((t, l + 1))
                    } else if t + 1 < self.tracks.len() {
                        Some((t + 1, 0))
                    } else {
                        None
                    }
                });
                match after {
                    Some((track, lesson)) => self.start(track, lesson),
                    None => self.screen = Screen::Title,
                }
            }
            KeyCode::Esc | KeyCode::Char('q' | 'm') => {
                self.play = None;
                self.go_to_next();
                self.screen = Screen::Map;
            }
            _ => {}
        }
    }

    fn blackout_key(&mut self, key: KeyCode) {
        let place = self.play.as_ref().and_then(|play| play.place);
        match (key, place) {
            (KeyCode::Enter, Some((track, lesson))) => self.start(track, lesson),
            (KeyCode::Enter | KeyCode::Esc, _) => {
                self.play = None;
                self.screen = Screen::Map;
            }
            _ => {}
        }
    }

    fn codex_key(&mut self, key: KeyCode) {
        let count = self.terms().len();
        match key {
            KeyCode::Esc | KeyCode::Char('q') => self.screen = Screen::Title,
            KeyCode::Up | KeyCode::Char('k') => self.codex = (self.codex + count - 1) % count,
            KeyCode::Down | KeyCode::Char('j') => self.codex = (self.codex + 1) % count,
            KeyCode::PageUp => self.codex = self.codex.saturating_sub(10),
            KeyCode::PageDown => self.codex = (self.codex + 10).min(count - 1),
            _ => {}
        }
    }

    fn set_lab(&mut self, lang: Option<Lang>) {
        let (program, input) = samples(lang);
        let many = !matches!(lang, None | Some(Lang::Brainfuck | Lang::Ski));
        self.lab = Lab {
            lang,
            program: Editor::new(program, many),
            input: Editor::new(input, lang.is_none()),
            on_input: false,
            tape: Tape::default(),
        };
    }

    fn lab_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let lab = &mut self.lab;
        match key.code {
            KeyCode::Esc if lab.tape.watch => lab.tape.watch = false,
            KeyCode::Esc => self.screen = Screen::Title,
            KeyCode::Char('n') if ctrl => {
                let next = match lab.lang {
                    None => Some(Lang::ALL[0]),
                    Some(now) => Lang::ALL
                        .iter()
                        .position(|l| *l == now)
                        .and_then(|at| Lang::ALL.get(at + 1))
                        .copied(),
                };
                self.set_lab(next);
            }
            KeyCode::Char('t') if ctrl => lab.tape.toggle(),
            KeyCode::Tab => {
                lab.on_input = !lab.on_input;
                lab.tape.watch = false;
            }
            KeyCode::Char('r') if ctrl => run_lab(lab),
            _ if lab.tape.watch => {
                lab.tape.key(key.code);
            }
            KeyCode::Enter
                if lab.lang.is_some()
                    && !(if lab.on_input {
                        &lab.input
                    } else {
                        &lab.program
                    })
                    .many =>
            {
                run_lab(lab);
            }
            _ => {
                let editor = if lab.on_input {
                    &mut lab.input
                } else {
                    &mut lab.program
                };
                editor.key(key);
            }
        }
    }

    fn lesson_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let Some(play) = &mut self.play else { return };
        let leaving = std::mem::take(&mut play.leaving);
        let kind = play.step().kind;
        let many = Play::many(play.step());
        if key.code == KeyCode::F(1) || (ctrl && key.code == KeyCode::Char('k')) {
            play.book = play.book.is_none().then_some(0);
            return;
        }
        if let Some(at) = play.book {
            play.book = match key.code {
                KeyCode::Up => Some(at.saturating_sub(1)),
                KeyCode::Down => Some(at + 1),
                _ => None,
            };
            return;
        }
        if matches!(key.code, KeyCode::PageUp | KeyCode::PageDown) {
            play.typed = usize::MAX;
            play.page_by(key.code == KeyCode::PageDown);
            return;
        }
        if key.code == KeyCode::Esc {
            if play.tape.watch && !play.solved {
                play.tape.watch = false;
            } else if leaving || (play.patient.is_some() && play.solved) {
                self.screen = if play.patient.is_some() {
                    Screen::Ward
                } else {
                    Screen::Map
                };
                self.play = None;
            } else {
                play.leaving = true;
                self.notice = "Leave? Press esc again. You will start this one over.".into();
            }
            return;
        }
        if play.typing() {
            play.typed = usize::MAX;
            if key.code == KeyCode::Enter && play.solved && kind != Kind::Define {
                return;
            }
        }
        if ctrl && key.code == KeyCode::Char('t') {
            if matches!(kind, Kind::Regex | Kind::Replace) {
                if play.tape.watch {
                    play.tape.watch = false;
                } else {
                    play.search();
                }
            } else if kind == Kind::Code && !play.solved && !play.tape.watch {
                play.try_it();
            } else if kind != Kind::Watch {
                play.tape.toggle();
            }
            return;
        }
        if key.code == KeyCode::Enter && kind == Kind::Watch && play.tape.fresh() {
            play.tape.playing = true;
            return;
        }
        if play.tape.watch && play.tape.key(key.code) {
            return;
        }
        if play.solved {
            if key.code == KeyCode::Enter {
                self.advance();
            } else if key.code == KeyCode::Char('r') && play.patient.is_some() {
                play.solved = false;
                play.won = None;
                play.tape = Tape::default();
                play.say(Voice::Doctor, "Again, then. What can you cut away?");
            }
            return;
        }
        let check = (ctrl && key.code == KeyCode::Char('r'))
            || key.code == KeyCode::F(5)
            || (key.code == KeyCode::Enter && !many);
        match key.code {
            KeyCode::Tab => self.hint(),
            _ if check => {
                play.tape.watch = false;
                if kind == Kind::Ask {
                    self.choose();
                } else {
                    self.check();
                }
            }
            _ if kind == Kind::Ask => {
                let count = play.struck.len();
                match key.code {
                    KeyCode::Up | KeyCode::Char('k') => play.turn(count - 1),
                    KeyCode::Down | KeyCode::Char('j') => play.turn(1),
                    KeyCode::Char(c) => {
                        if let Some(at) = c.to_digit(10).map(|d| d as usize)
                            && (1..=count).contains(&at)
                        {
                            play.choice = at - 1;
                        }
                    }
                    _ => {}
                }
            }
            _ => {
                play.tape.watch = false;
                play.editor.key(key);
            }
        }
    }

    fn hit(&mut self, amount: u8) {
        let Some(play) = &mut self.play else { return };
        play.hurt = 10;
        if play.patient.is_some() {
            return;
        }
        play.cells = play.cells.saturating_sub(amount);
        if play.cells == 0 {
            self.screen = Screen::Blackout;
        }
    }

    fn choose(&mut self) {
        let Some(play) = &mut self.play else { return };
        let at = play.choice;
        if play.struck[at] {
            return;
        }
        let option = play.step().options[at].clone();
        play.say(Voice::You, option.text);
        if option.right {
            play.say(Voice::Right, option.reply);
            play.solved = true;
            play.won = Some(self.tick);
        } else {
            play.struck[at] = true;
            play.turn(1);
            play.say(Voice::Wrong, option.reply);
            self.hit(1);
        }
    }

    fn check(&mut self) {
        let Some(play) = &mut self.play else { return };
        let step = play.step().clone();
        let answer = play.editor.text();
        let verdict = judge::judge(&step, &answer);
        if !answer.trim().is_empty() {
            let shown = if Play::many(&step) {
                "Here, try this one.".to_string()
            } else {
                format!("`{answer}`")
            };
            play.say(Voice::You, shown);
        }
        if let (Kind::Code, Some(language)) = (step.kind, step.lang) {
            play.cases = step
                .tests
                .iter()
                .map(|case| {
                    let run = lang::run(language, &answer, &case.input);
                    Some(
                        run.end == lang::End::Done
                            && lang::same_output(language, &run.out, &case.out),
                    )
                })
                .collect();
        }
        play.revealed |= verdict.reveal;
        play.tape.load(verdict.run, verdict.right);
        if verdict.right {
            play.solved = true;
            play.revealed = true;
            play.won = Some(self.tick);
            let Some(at) = play.patient else {
                play.say(Voice::Right, verdict.reply);
                return;
            };
            let size = judge::size(&step, &answer);
            let par = judge::size(&step, &step.solution);
            let score = match size.cmp(&par) {
                std::cmp::Ordering::Less => {
                    format!("*{size} symbols.* Mine has {par}. You beat the doctor.")
                }
                std::cmp::Ordering::Equal => {
                    format!("*{size} symbols*, exactly as many as mine. A perfect cut.")
                }
                std::cmp::Ordering::Greater => format!(
                    "*{size} symbols.* It can be done with {par}. Press `r` to cut deeper, or move on."
                ),
            };
            play.say(Voice::Right, format!("{}\n\n{score}", verdict.reply));
            if let Err(error) = self.save.rescue(&self.patients[at].id, size) {
                self.notice = format!("I could not save your progress: {error}");
            }
        } else {
            play.say(Voice::Wrong, verdict.reply);
            if !verdict.free {
                play.tries += 1;
                self.hit(1);
            }
        }
    }

    fn hint(&mut self) {
        let Some(play) = &mut self.play else { return };
        let step = play.step().clone();
        if step.kind == Kind::Ask {
            play.say(
                Voice::Hint,
                "No hints for these. Pick the one you doubt least. The wrong ones explain themselves.",
            );
            return;
        }
        if play.patient.is_some() && play.hints >= step.hints.len() {
            play.say(
                Voice::Hint,
                "That was all I can tell you. In here nobody gives you the answer.",
            );
            return;
        }
        let cost = u8::from(play.cells > 1 && play.hints > 0 && play.patient.is_none());
        if let Some(hint) = step.hints.get(play.hints) {
            play.say(Voice::Hint, hint.clone());
            play.cells -= cost;
        } else if play.hints == step.hints.len() {
            let answer = if step.kind == Kind::Predict {
                step.answers[0].clone()
            } else {
                step.solution.clone()
            };
            play.say(
                Voice::Hint,
                "This is one answer. Type it in yourself, and before you go on, say why it works.",
            );
            play.log.push((Voice::Answer, answer));
            play.cells -= cost;
        } else {
            return;
        }
        play.hints += 1;
    }

    fn advance(&mut self) {
        let Some(play) = &mut self.play else { return };
        if play.at + 1 < play.steps.len() {
            play.at += 1;
            self.set_step();
            return;
        }
        if play.patient.is_some() {
            self.play = None;
            self.ward = (self.ward + 1) % self.patients.len();
            self.screen = Screen::Ward;
            return;
        }
        let (place, cells) = (play.place, play.cells);
        if let Some((track, lesson)) = place {
            let words = play.steps.iter().filter(|s| s.kind == Kind::Define).count();
            self.last = (cells, words);
            let key = self.key_of(track, lesson);
            if let Err(error) = self.save.finish(key, cells) {
                self.notice = format!("I could not save your progress: {error}");
            }
        } else {
            self.last = (cells, 0);
        }
        self.screen = Screen::Done;
    }
}

fn run_lab(lab: &mut Lab) {
    if let Some(language) = lab.lang {
        let run = lang::run(language, &lab.program.text(), &lab.input.text());
        lab.tape.load(Some(run), true);
    }
}
