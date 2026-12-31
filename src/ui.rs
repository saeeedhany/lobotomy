use crate::app::{App, FULL, MENU, Play, Screen, Tape, Voice};
use crate::art;
use crate::content::{Kind, Lang, Step, Tool};
use crate::editor::Editor;
use crate::explain;
use crate::judge;
use crate::lang::{End, Run, Shot};
use crate::pattern::{self, Span as Hit, Try};
use crate::theme::{THEMES, look};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Padding, Paragraph};

pub fn track_color(track: usize) -> Color {
    look().tracks[track.min(5)]
}

fn fg(color: Color) -> Style {
    Style::new().fg(color)
}

fn bold(color: Color) -> Style {
    fg(color).add_modifier(Modifier::BOLD)
}

fn code_style() -> Style {
    Style::new().fg(look().gold).bg(look().raised)
}

fn panel(title: &str, color: Color) -> Block<'static> {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(color))
        .style(Style::new().bg(look().card))
        .padding(Padding::horizontal(1));
    if title.is_empty() {
        block
    } else {
        let tint = if color == look().edge {
            look().dim
        } else {
            color
        };
        block.title(Span::styled(format!(" {title} "), bold(tint)))
    }
}

fn boxed(frame: &mut Frame, area: Rect, title: &str, color: Color) -> Rect {
    let block = panel(title, color);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    inner
}

fn center(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}

fn pack(letters: &[(char, Style)]) -> Line<'static> {
    let mut spans: Vec<Span> = Vec::new();
    let mut run = String::new();
    let mut style = Style::new();
    for (c, now) in letters {
        if *now != style && !run.is_empty() {
            spans.push(Span::styled(std::mem::take(&mut run), style));
        }
        style = *now;
        run.push(*c);
    }
    if !run.is_empty() {
        spans.push(Span::styled(run, style));
    }
    Line::from(spans)
}

pub fn rich(text: &str, width: u16, base: Style, strong: Color) -> Vec<Line<'static>> {
    let width = usize::from(width.max(8));
    let mut lines = Vec::new();
    for part in text.trim().split('\n') {
        let mut letters: Vec<(char, Style)> = Vec::new();
        let (mut code, mut loud) = (false, false);
        for c in part.chars() {
            match c {
                '`' => code = !code,
                '*' if !code => loud = !loud,
                c => letters.push((
                    c,
                    if code {
                        code_style()
                    } else if loud {
                        bold(strong)
                    } else {
                        base
                    },
                )),
            }
        }
        let mut rest = letters.as_slice();
        while rest.len() > width {
            let cut = rest[..=width]
                .iter()
                .rposition(|(c, _)| *c == ' ')
                .filter(|at| *at > 0);
            let (line, next) = match cut {
                Some(at) => (&rest[..at], &rest[at + 1..]),
                None => rest.split_at(width),
            };
            lines.push(pack(line));
            rest = next;
        }
        lines.push(pack(rest));
    }
    lines
}

fn plain(text: &str, style: Style) -> Vec<Line<'static>> {
    text.trim_end_matches('\n')
        .split('\n')
        .map(|line| Line::styled(line.to_string(), style))
        .collect()
}

fn bar(frame: &mut Frame, area: Rect) {
    frame.render_widget(Block::new().style(Style::new().bg(look().card)), area);
}

fn keys(frame: &mut Frame, area: Rect, color: Color, pairs: &[(&str, &str)]) {
    bar(frame, area);
    let need: usize = pairs
        .iter()
        .map(|(key, what)| key.chars().count() + what.chars().count() + 6)
        .sum();
    let gap = if need < usize::from(area.width) {
        "   "
    } else {
        " "
    };
    let mut spans = vec![Span::raw(" ")];
    for (at, (key, what)) in pairs.iter().enumerate() {
        let style = if at == 0 {
            Style::new().fg(look().ink).bg(color)
        } else {
            Style::new().fg(color).bg(look().raised)
        };
        spans.push(Span::styled(
            format!(" {key} "),
            style.add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(format!(" {what}{gap}"), fg(look().dim)));
    }
    frame.render_widget(Line::from(spans), area);
}

fn progress(done: usize, total: usize, width: usize, color: Color) -> Vec<Span<'static>> {
    let full = (done * width).div_ceil(total.max(1)).min(width);
    vec![
        Span::styled("━".repeat(full), fg(color)),
        Span::styled("━".repeat(width - full), fg(look().raised)),
    ]
}

fn dots(cells: u8, color: Color) -> Vec<Span<'static>> {
    vec![
        Span::styled("●".repeat(cells.into()), fg(color)),
        Span::styled("○".repeat((FULL - cells.min(FULL)).into()), fg(look().edge)),
    ]
}

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    frame.render_widget(
        Block::new().style(Style::new().bg(look().bg).fg(look().text)),
        area,
    );
    if area.width < 76 || area.height < 22 {
        let text = format!(
            "This needs a bit more room.\n{} x {} now, 76 x 22 at least.",
            area.width, area.height
        );
        let middle = center(area, area.width, 2);
        frame.render_widget(
            Paragraph::new(text).centered().style(fg(look().flesh)),
            middle,
        );
        return;
    }
    let [body, foot] = Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(area);
    match app.screen {
        Screen::Title => title(frame, app, body, foot),
        Screen::Map => map(frame, app, body, foot),
        Screen::Lesson => lesson(frame, app, body, foot),
        Screen::Done => done(frame, app, body, foot),
        Screen::Blackout => blackout(frame, app, body, foot),
        Screen::Codex => codex(frame, app, body, foot),
        Screen::Lab => lab(frame, app, body, foot),
        Screen::Ward => ward(frame, app, body, foot),
        Screen::Themes => themes(frame, app, body, foot),
    }
    if matches!(app.screen, Screen::Title | Screen::Done | Screen::Blackout) {
        art::dust(frame.buffer_mut(), body, app.tick);
    }
    let won = app.play.as_ref().and_then(|play| play.won);
    if let (Screen::Lesson, Some(won)) = (app.screen, won) {
        art::confetti(frame.buffer_mut(), body, app.tick - won);
    }
    if app.screen == Screen::Done {
        art::confetti(frame.buffer_mut(), body, app.tick - app.since);
    }
    if app.since > 0 {
        art::dissolve(frame.buffer_mut(), body, app.tick - app.since);
    }
    if !app.notice.is_empty() {
        frame.render_widget(ratatui::widgets::Clear, foot);
        let line = Line::styled(format!("  {}", app.notice), bold(look().gold)).bg_all();
        frame.render_widget(line, foot);
    }
}

trait BgAll {
    fn bg_all(self) -> Self;
}

impl BgAll for Line<'static> {
    fn bg_all(self) -> Self {
        self.style(Style::new().bg(look().raised))
    }
}

fn rewired(app: &App) -> [f64; 6] {
    let mut out = [0.0; 6];
    for (at, track) in app.tracks.iter().enumerate().take(6) {
        let done = (0..track.lessons.len())
            .filter(|l| app.best(at, *l).is_some())
            .count();
        out[at] = done as f64 / track.lessons.len() as f64;
    }
    out
}

fn title(frame: &mut Frame, app: &App, body: Rect, foot: Rect) {
    let wide = body.width >= 118;
    let (logo_at, menu_at) = if wide {
        let middle = center(body, 118, 26);
        let brain = Rect::new(middle.x, middle.y + 1, 56, 24.min(middle.height));
        art::brain(frame.buffer_mut(), brain, app.tick, &rewired(app));
        (
            (middle.x + 62, middle.y + 4),
            Rect::new(middle.x + 62, middle.y + 10, 55, 14.min(middle.height - 10)),
        )
    } else {
        let tall = body.height.saturating_sub(14).min(18);
        let brain = center(
            Rect::new(body.x, body.y, body.width, tall),
            (tall * 5 / 2).min(body.width),
            tall,
        );
        art::brain(frame.buffer_mut(), brain, app.tick, &rewired(app));
        let left = body.x + (body.width - art::LOGO_WIDTH) / 2;
        (
            (left, body.y + tall),
            Rect::new(left, body.y + tall + 5, 55, body.height - tall - 5),
        )
    };
    art::logo(frame.buffer_mut(), logo_at.0, logo_at.1, app.tick);
    let (done, total) = (app.finished(), app.total());
    let mut lines = vec![
        Line::styled("lose your old brain, one symbol at a time", fg(look().dim)),
        Line::raw(""),
    ];
    for (at, item) in MENU.iter().enumerate() {
        let here = at == app.menu;
        let extra = match at {
            0 => match app.next_place() {
                Some((t, l)) => {
                    format!("{}: {}", app.tracks[t].name, app.tracks[t].lessons[l].title)
                }
                None => "everything is done. walk around".into(),
            },
            1 => format!("{done} of {total} lessons"),
            2 => {
                let saved = (0..app.patients.len()).filter(|n| app.rescued(*n).is_some());
                format!("{} of {} hard cases", saved.count(), app.patients.len())
            }
            3 => "six random things you should know".into(),
            4 => {
                let terms = app.terms();
                format!(
                    "{} of {} definitions",
                    terms.iter().filter(|t| t.2).count(),
                    terms.len()
                )
            }
            5 => "six languages, no questions".into(),
            _ => look().name.into(),
        };
        let mut line = Line::from(vec![
            Span::styled(if here { "▌ " } else { "  " }, bold(look().flesh)),
            Span::styled(
                format!("{item:<17}"),
                if here {
                    bold(look().text)
                } else {
                    fg(look().text)
                },
            ),
            Span::styled(extra, fg(if here { look().flesh } else { look().dim })),
        ]);
        if here {
            let spare = usize::from(menu_at.width).saturating_sub(line.width());
            line.spans.push(Span::raw(" ".repeat(spare)));
            line = line.style(Style::new().bg(look().raised));
        }
        lines.push(line);
    }
    if usize::from(menu_at.height) >= lines.len() + 3 {
        let width = usize::from(menu_at.width);
        lines.push(Line::raw(""));
        lines.push(Line::from(progress(done, total, width, look().flesh)));
        lines.push(Line::styled(
            format!("{}% of your old brain is gone", done * 100 / total),
            fg(look().dim),
        ));
    }
    frame.render_widget(Paragraph::new(lines), menu_at);
    keys(
        frame,
        foot,
        look().flesh,
        &[
            ("enter", "go"),
            ("↑ ↓", "choose"),
            ("F2", "next theme"),
            ("q", "quit"),
        ],
    );
}

fn map(frame: &mut Frame, app: &App, body: Rect, foot: Rect) {
    let color = track_color(app.track);
    let wide = body.width >= 112;
    let [left, middle, right] = Layout::horizontal([
        Constraint::Length(25),
        Constraint::Fill(1),
        Constraint::Length(if wide { 46 } else { 0 }),
    ])
    .areas(body);

    let inner = boxed(frame, left, "worlds", look().edge);
    let mut lines = Vec::new();
    for (at, track) in app.tracks.iter().enumerate() {
        let here = at == app.track;
        let count = track.lessons.len();
        let done = (0..count).filter(|l| app.best(at, *l).is_some()).count();
        let tint = track_color(at);
        lines.push(Line::from(vec![
            Span::styled(if here { "▌ " } else { "  " }, fg(tint)),
            Span::styled(
                track.name.clone(),
                if here { bold(tint) } else { fg(look().text) },
            ),
        ]));
        let width = usize::from(inner.width.saturating_sub(8)).max(4);
        let full = done * width / count;
        lines.push(Line::from(vec![
            Span::styled(if here { "▌ " } else { "  " }, fg(tint)),
            Span::styled("━".repeat(full), fg(tint)),
            Span::styled("━".repeat(width - full), fg(look().raised)),
            Span::styled(format!(" {done}/{count}"), fg(look().dim)),
        ]));
        if inner.height >= 18 {
            lines.push(Line::raw(""));
        }
    }
    frame.render_widget(Paragraph::new(lines), inner);

    let track = &app.tracks[app.track];
    let inner = boxed(frame, middle, &track.name.to_lowercase(), color);
    let mut about = vec![Line::styled(track.tagline.clone(), bold(look().text))];
    about.extend(rich(&track.about, inner.width, fg(look().dim), color));
    let about_height = about.len() as u16 + 1;
    let [head, list, detail] = Layout::vertical([
        Constraint::Length(about_height),
        Constraint::Fill(1),
        Constraint::Length(if wide { 0 } else { 5 }),
    ])
    .areas(inner);
    frame.render_widget(Paragraph::new(about), head);
    let airy = usize::from(list.height) >= track.lessons.len() * 2;
    let mut lines = Vec::new();
    for (at, lesson) in track.lessons.iter().enumerate() {
        let here = at == app.lesson;
        let best = app.best(app.track, at);
        let open = app.open(app.track, at);
        let (mark, tint) = match (best, open) {
            (Some(_), _) => ("●", color),
            (None, true) => ("◉", look().gold),
            (None, false) => ("○", look().edge),
        };
        let style = match (here, open) {
            (true, _) => bold(look().text).bg(look().raised),
            (false, true) => fg(look().text),
            (false, false) => fg(look().dim),
        };
        let mut spans = vec![
            Span::styled(if here { "▸ " } else { "  " }, bold(color)),
            Span::styled(format!("{mark} "), fg(tint)),
            Span::styled(format!(" {} ", lesson.title), style),
        ];
        if let Some(cells) = best {
            spans.push(Span::styled(
                format!("  {}", if cells == FULL { "★ flawless" } else { "" }),
                fg(look().gold),
            ));
        }
        lines.push(Line::from(spans));
        if airy && at + 1 < track.lessons.len() {
            lines.push(Line::styled(
                "  │",
                fg(if best.is_some() { color } else { look().raised }),
            ));
        }
    }
    let step = if airy { 2 } else { 1 };
    let at = (app.lesson * step) as u16;
    let scroll = (at + 2).saturating_sub(list.height);
    frame.render_widget(Paragraph::new(lines).scroll((scroll, 0)), list);

    let lesson = &track.lessons[app.lesson];
    let mut info = rich(
        &lesson.question,
        if wide { right.width - 4 } else { detail.width },
        bold(look().text),
        color,
    );
    info.push(Line::raw(""));
    let words: Vec<&str> = lesson
        .steps
        .iter()
        .filter(|s| s.kind == Kind::Define)
        .map(|s| s.term.as_str())
        .collect();
    match app.best(app.track, app.lesson) {
        Some(cells) => {
            let mut line = vec![Span::styled("best  ", fg(look().dim))];
            line.extend(dots(cells, look().flesh));
            info.push(Line::from(line));
            for word in words {
                info.push(Line::from(vec![
                    Span::styled("◆ ", fg(color)),
                    Span::styled(word.to_string(), fg(look().text)),
                ]));
            }
        }
        None => info.push(Line::styled(
            format!(
                "{} steps, {} new {}",
                lesson.steps.len(),
                words.len(),
                if words.len() == 1 { "word" } else { "words" }
            ),
            fg(look().dim),
        )),
    }
    if wide {
        let inner = boxed(frame, right, "this room", look().edge);
        let art_height = inner.height.saturating_sub(12).min(17);
        let [top, bottom] =
            Layout::vertical([Constraint::Length(art_height), Constraint::Fill(1)]).areas(inner);
        if art_height >= 8 {
            let area = center(top, art_height * 5 / 2, art_height);
            art::brain(frame.buffer_mut(), area, app.tick, &rewired(app));
        }
        let text = Rect {
            y: bottom.y + 1,
            height: bottom.height.saturating_sub(1),
            ..bottom
        };
        frame.render_widget(Paragraph::new(info), text);
    } else {
        frame.render_widget(Paragraph::new(info), detail);
    }
    keys(
        frame,
        foot,
        color,
        &[
            ("enter", "go in"),
            ("← →", "world"),
            ("↑ ↓", "room"),
            ("esc", "back"),
        ],
    );
}

fn lesson(frame: &mut Frame, app: &App, body: Rect, foot: Rect) {
    let Some(play) = &app.play else { return };
    let color = match (play.place, play.patient) {
        (Some((t, _)), _) => track_color(t),
        (_, Some(at)) => track_color(app.patients[at].world),
        _ => look().gold,
    };
    let step = play.step();
    let [head, _, main] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(body);

    let mut left = vec![Span::raw("  ")];
    match play.place {
        Some((t, l)) => {
            left.push(Span::styled(app.tracks[t].name.clone(), bold(color)));
            left.push(Span::styled("  ›  ", fg(look().edge)));
            left.push(Span::styled(
                app.tracks[t].lessons[l].title.clone(),
                bold(look().text),
            ));
        }
        None => match play.patient {
            Some(at) => {
                left.push(Span::styled("Intensive care", bold(color)));
                left.push(Span::styled("  ›  ", fg(look().edge)));
                left.push(Span::styled(
                    app.patients[at].title.clone(),
                    bold(look().text),
                ));
            }
            None => left.push(Span::styled("Shock therapy", bold(color))),
        },
    }
    left.push(Span::raw("   "));
    left.push(Span::styled(
        match step.kind {
            Kind::Watch => " watch ",
            Kind::Predict => " predict ",
            Kind::Ask => " think ",
            Kind::Define => " new word ",
            Kind::Regex | Kind::Replace | Kind::Code => " your turn ",
        },
        Style::new()
            .fg(look().ink)
            .bg(color)
            .add_modifier(Modifier::BOLD),
    ));
    let mut right = Vec::new();
    for at in 0..play.steps.len() {
        right.push(Span::styled(
            "━━",
            fg(match at {
                a if a < play.at || (a == play.at && play.solved) => color,
                a if a == play.at => look().text,
                _ => look().raised,
            }),
        ));
        right.push(Span::raw(" "));
    }
    right.push(Span::raw("    "));
    let hurt = play.hurt > 0 && play.hurt / 2 % 2 == 0;
    right.extend(dots(
        play.cells,
        if hurt { look().blood } else { look().flesh },
    ));
    right.push(Span::styled(" cells  ", fg(look().dim)));
    if let Some(at) = play.patient {
        let size = judge::size(step, &play.editor.text());
        let par = app.par(at);
        let tint = if size > par { look().gold } else { look().good };
        right = vec![
            Span::styled("size ", fg(look().dim)),
            Span::styled(size.to_string(), bold(tint)),
            Span::styled(format!("   doctor {par}"), fg(look().dim)),
        ];
        if let Some(best) = app.rescued(at) {
            right.push(Span::styled(format!("   you {best}"), fg(look().dim)));
        }
        right.push(Span::styled(
            format!("   mistakes {}  ", play.tries),
            fg(look().dim),
        ));
    }
    bar(frame, head);
    let right = Line::from(right);
    let room = usize::from(head.width).saturating_sub(right.width() + 1);
    let mut left = Line::from(left);
    if left.width() > room && (play.place.is_some() || play.patient.is_some()) {
        left.spans.drain(1..3);
    }
    if left.width() > room {
        left.spans.truncate(left.spans.len() - 2);
    }
    frame.render_widget(left, head);
    frame.render_widget(right.right_aligned(), head);

    if step.kind == Kind::Define {
        definition(frame, step, main, color);
        keys(
            frame,
            foot,
            color,
            &[("enter", "I got it"), ("esc", "leave")],
        );
        return;
    }

    let wide = main.width >= 104;
    let (talk, work) = if wide {
        let [a, b] = Layout::horizontal([Constraint::Percentage(42), Constraint::Percentage(58)])
            .areas(main);
        (a, b)
    } else {
        let [a, b] =
            Layout::vertical([Constraint::Percentage(44), Constraint::Percentage(56)]).areas(main);
        (a, b)
    };
    let tools = &app.tracks[play.home().0].lessons[play.home().1].tools;
    let talk = if wide && talk.height >= 26 && step.kind != Kind::Ask {
        let lines = tool_lines(tools.iter(), talk.width - 4, color);
        let height = (lines.len() as u16 + 2).min(talk.height / 2);
        let [talk, box_at] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(height)]).areas(talk);
        let inner = boxed(frame, box_at, "your tools", look().edge);
        frame.render_widget(Paragraph::new(lines), inner);
        talk
    } else {
        talk
    };
    let pinned = !step.task.is_empty() && work.height >= 24;
    let used = conversation(frame, play, talk, color, !pinned);
    let spare = talk.height.saturating_sub(used + 4);
    if wide && spare >= 12 {
        let height = spare.min(18);
        let hole = Rect::new(
            talk.x + 1,
            talk.bottom() - 1 - height,
            talk.width - 2,
            height,
        );
        let brain = center(hole, height * 5 / 2, height);
        art::brain(frame.buffer_mut(), brain, app.tick, &rewired(app));
    }
    let work = if pinned {
        let lines = rich(
            &step.task,
            work.width.saturating_sub(4),
            fg(look().text),
            color,
        );
        let height = lines.len() as u16 + 2;
        let [top, rest] =
            Layout::vertical([Constraint::Length(height), Constraint::Fill(1)]).areas(work);
        let edge = if play.solved {
            look().good
        } else {
            look().gold
        };
        let inner = boxed(frame, top, "your job", edge);
        frame.render_widget(Paragraph::new(lines), inner);
        rest
    } else {
        work
    };
    match step.kind {
        Kind::Watch => watch(frame, play, work, color),
        Kind::Ask => ask(frame, play, work, color),
        Kind::Predict => predict(frame, play, work, color),
        Kind::Regex => regex(frame, play, work, color),
        Kind::Replace => replace(frame, play, work, color),
        Kind::Code => code(frame, play, work, color),
        Kind::Define => {}
    }

    let mut hints: Vec<(&str, &str)> = Vec::new();
    if step.kind == Kind::Watch && play.tape.fresh() {
        hints.push(("enter", "play"));
    } else if play.solved {
        hints.push(("enter", "go on"));
        if play.patient.is_some() {
            hints.push(("r", "cut deeper"));
        }
    } else if step.kind == Kind::Ask {
        hints.extend([("↑ ↓", "choose"), ("enter", "say it")]);
    } else {
        hints.push(if Play::many(step) {
            ("ctrl r", "check")
        } else {
            ("enter", "check")
        });
        hints.push(if play.hints == 0 || play.patient.is_some() {
            ("tab", "free hint")
        } else {
            ("tab", "hint, 1 cell")
        });
    }
    if play.tape.watch {
        hints.extend([("← →", "step"), ("space", "play")]);
    } else if step.kind == Kind::Code && !play.solved {
        hints.push(("ctrl t", "try it, free"));
    } else if play.tape.run.is_some() {
        hints.push(("ctrl t", "walk through"));
    } else if matches!(step.kind, Kind::Regex | Kind::Replace) {
        hints.push(("ctrl t", "watch it"));
    }
    hints.push(("F1", "tools"));
    hints.push(("esc", "leave"));
    keys(frame, foot, color, &hints);
    if let Some(at) = play.book {
        book(frame, &app.tools(play.home()), body, at, color);
    }
}

fn tool_lines<'a>(
    tools: impl Iterator<Item = &'a Tool> + Clone,
    width: u16,
    color: Color,
) -> Vec<Line<'static>> {
    let column = tools
        .clone()
        .map(|t| t.sign.chars().count())
        .max()
        .unwrap_or(0)
        + 2;
    let mut lines = Vec::new();
    for tool in tools {
        let text = if tool.eg.is_empty() {
            tool.means.clone()
        } else {
            format!("{}. {}", tool.means, tool.eg)
        };
        let room = width.saturating_sub(column as u16);
        for (at, mut line) in rich(&text, room, fg(look().dim), look().text)
            .into_iter()
            .enumerate()
        {
            let sign = if at == 0 { tool.sign.as_str() } else { "" };
            line.spans
                .insert(0, Span::styled(format!("{sign:<column$}"), bold(color)));
            lines.push(line);
        }
    }
    lines
}

fn book(frame: &mut Frame, tools: &[&Tool], body: Rect, at: usize, color: Color) {
    let width = 90.min(body.width - 4);
    let lines = tool_lines(tools.iter().copied(), width - 4, color);
    let area = center(body, width, (lines.len() as u16 + 2).min(body.height - 2));
    frame.render_widget(ratatui::widgets::Clear, area);
    frame.render_widget(Block::new().style(Style::new().bg(look().card)), area);
    let inner = boxed(
        frame,
        area,
        "everything you have so far, newest first   ↑ ↓ scroll",
        color,
    );
    let most = (lines.len() as u16).saturating_sub(inner.height);
    let scroll = (at.min(usize::from(u16::MAX)) as u16).min(most);
    frame.render_widget(Paragraph::new(lines).scroll((scroll, 0)), inner);
}

fn reading(frame: &mut Frame, pattern: &str, area: Rect) {
    let rows = explain::read_pattern(pattern);
    if rows.is_empty() || area.height < 3 {
        return;
    }
    let height = (rows.len() as u16 + 2).min(area.height);
    let area = Rect { height, ..area };
    let inner = boxed(
        frame,
        area,
        "in plain words, this pattern says",
        look().edge,
    );
    let column = rows
        .iter()
        .map(|row| row.depth * 2 + row.piece.chars().count())
        .max()
        .unwrap_or(0)
        .min(24)
        + 3;
    let mut lines: Vec<Line> = rows
        .iter()
        .map(|row| {
            let piece = format!("{}{}", "  ".repeat(row.depth), row.piece.replace(' ', "␣"));
            let mut line = Line::from(Span::styled(format!("{piece:<column$}"), bold(look().gold)));
            line.spans.extend(
                rich(&row.means, u16::MAX, fg(look().text), look().text)
                    .into_iter()
                    .flat_map(|line| line.spans),
            );
            line
        })
        .collect();
    let room = usize::from(inner.height);
    if lines.len() > room && room > 1 {
        let left = lines.len() - room + 1;
        lines.truncate(room - 1);
        lines.push(Line::styled(format!("and {left} more"), fg(look().dim)));
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

fn walk_words(text: &str, tries: &[Try], now: usize) -> Line<'static> {
    let Some((at, end)) = tries.get(now) else {
        let hits = tries.iter().filter(|t| t.1.is_some()).count();
        let what = if hits == 1 { "match" } else { "matches" };
        return Line::styled(
            format!("the end of the text: {hits} {what}"),
            bold(look().text),
        );
    };
    let letter = text[*at..].chars().next().unwrap_or(' ');
    let letter = if letter == ' ' {
        "a space".to_string()
    } else {
        letter.to_string()
    };
    match end {
        None => Line::from(vec![
            Span::styled("standing at ", fg(look().dim)),
            Span::styled(letter, bold(look().gold)),
            Span::styled(": it does not fit here, step right", fg(look().dim)),
        ]),
        Some(end) if end == at => Line::from(vec![
            Span::styled("just before ", fg(look().dim)),
            Span::styled(letter, bold(look().gold)),
            Span::styled(": it fits, and takes no letters", fg(look().good)),
        ]),
        Some(end) => Line::from(vec![
            Span::styled("standing at ", fg(look().dim)),
            Span::styled(letter, bold(look().gold)),
            Span::styled(": it fits, and takes ", fg(look().dim)),
            Span::styled(text[*at..*end].to_string(), bold(look().good)),
        ]),
    }
}

fn walk_page(text: &str, tries: &[Try], now: usize) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let mut base = 0;
    let here = tries.get(now);
    for (row, line) in text.split('\n').enumerate() {
        let mut letters = Vec::new();
        for (offset, c) in line.char_indices() {
            let at = base + offset;
            let inside = |t: &&Try| t.1.is_some_and(|end| t.0 <= at && at < end);
            let past = tries.iter().take(now + 1).position(|t| inside(&t));
            let style = if let Some(n) = past {
                let tint = if n % 2 == 0 {
                    look().good
                } else {
                    look().good_dark
                };
                Style::new()
                    .fg(look().ink)
                    .bg(tint)
                    .add_modifier(Modifier::BOLD)
            } else if here.is_some_and(|t| t.0 == at) {
                marker()
            } else if here.is_none_or(|t| at < t.0) {
                fg(look().dim)
            } else {
                fg(look().text)
            };
            letters.push((c, style));
        }
        let mut out = pack(&letters);
        out.spans.insert(
            0,
            Span::styled(format!("{:>2}  ", row + 1), fg(look().edge)),
        );
        lines.push(out);
        base += line.len() + 1;
    }
    lines
}

fn search_view(frame: &mut Frame, tape: &Tape, text: &str, area: Rect, color: Color) -> Rect {
    let mut lines = walk_page(text, &tape.tries, tape.shot);
    lines.push(Line::raw(""));
    lines.push(walk_words(text, &tape.tries, tape.shot));
    let height = (lines.len() as u16 + 2).min(area.height.saturating_sub(3));
    let [top, rest] =
        Layout::vertical([Constraint::Length(height), Constraint::Fill(1)]).areas(area);
    let title = format!(
        "{}  the search, step {} of {}",
        if tape.playing { "▶" } else { "‖" },
        tape.shot,
        tape.last()
    );
    let inner = boxed(frame, top, &title, color);
    if lines.len() > usize::from(inner.height) {
        lines.retain(|line| line.width() > 0);
    }
    frame.render_widget(Paragraph::new(lines), inner);
    rest
}

fn watch(frame: &mut Frame, play: &Play, area: Rect, color: Color) {
    let step = play.step();
    if let Some(demo) = &step.demo {
        let fed = matches!(demo.lang, Lang::Brainfuck | Lang::Befunge) && !demo.input.is_empty();
        let [top, rest] = Layout::vertical([
            Constraint::Length(if fed { 1 } else { 0 }),
            Constraint::Fill(1),
        ])
        .areas(area);
        if fed {
            let line = Line::from(vec![
                Span::styled("  the input is ", fg(look().dim)),
                Span::styled(demo.input.clone(), bold(look().gold)),
            ]);
            frame.render_widget(line, top);
        }
        tape(frame, &play.tape, rest, color);
        return;
    }
    let rest = search_view(frame, &play.tape, &step.text, area, color);
    let swap = pattern::parse_swap(&step.command).ok();
    let (title, shown) = match &swap {
        Some(_) => ("the command", &step.command),
        None => ("the pattern", &step.pattern),
    };
    let [entry, rest] = Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]).areas(rest);
    let inner = boxed(frame, entry, title, look().edge);
    frame.render_widget(Line::styled(shown.clone(), bold(look().gold)), inner);
    let Some(swap) = swap else {
        reading(frame, &step.pattern, rest);
        return;
    };
    let after = if play.tape.shot == play.tape.last() {
        pattern::apply(&swap, &step.text).unwrap_or_default()
    } else {
        String::new()
    };
    let height = (step.text.lines().count() as u16 + 2).min(rest.height);
    let [result, rest] =
        Layout::vertical([Constraint::Length(height), Constraint::Fill(1)]).areas(rest);
    let inner = boxed(frame, result, "the text after it", look().edge);
    frame.render_widget(Paragraph::new(plain(&after, bold(look().good))), inner);
    reading(frame, &swap.pattern, rest);
}

fn conversation(frame: &mut Frame, play: &Play, area: Rect, color: Color, job: bool) -> u16 {
    let edge = if play.hurt > 0 {
        look().blood
    } else if play.solved && play.won.is_some() {
        look().good
    } else {
        look().edge
    };
    let inner = boxed(frame, area, "the doctor", edge);
    let mut lines: Vec<Line> = Vec::new();
    for (at, (voice, text)) in play.log.iter().enumerate() {
        let (mark, tint, base) = match voice {
            Voice::Doctor => ("", color, fg(look().text)),
            Voice::You => ("you", look().dim, fg(look().dim)),
            Voice::Right => ("✓ yes", look().good, fg(look().text)),
            Voice::Wrong => ("✗ look again", look().blood, fg(look().text)),
            Voice::Hint => ("? hint", look().gold, fg(look().text)),
            Voice::Answer => ("", look().gold, code_style()),
        };
        if at > 0 && *voice != Voice::Answer {
            lines.push(Line::raw(""));
        }
        let mut part = Vec::new();
        if !mark.is_empty() {
            part.push(Line::styled(mark, bold(tint)));
        }
        let width = inner.width.saturating_sub(2);
        let mut body = if *voice == Voice::Answer {
            plain(text, base)
        } else {
            rich(text, width, base, tint)
        };
        if at + 1 == play.log.len() && *voice != Voice::Answer {
            let mut left = play.typed;
            for line in &mut body {
                let mut kept = Vec::new();
                for span in line.spans.drain(..) {
                    let size = span.content.chars().count();
                    let text: String = span.content.chars().take(left).collect();
                    kept.push(Span::styled(text, span.style));
                    left = left.saturating_sub(size);
                }
                line.spans = kept;
            }
        }
        part.extend(body);
        if *voice == Voice::Doctor {
            lines.extend(part);
            let task = &play.step().task;
            if job && at == 0 && !task.is_empty() {
                lines.push(Line::raw(""));
                lines.push(Line::styled("your job", bold(look().gold)));
                lines.extend(rich(task, width, fg(look().text), color));
            }
        } else {
            for mut line in part {
                line.spans.insert(0, Span::styled("▎ ", fg(tint)));
                lines.push(line);
            }
        }
    }
    let lines_used = lines.len() as u16;
    let most = lines.len().saturating_sub(inner.height.into());
    let auto = if play.log.len() == 1 { 0 } else { most };
    let scroll = play.scroll.unwrap_or(auto).min(most);
    play.seen.set((scroll, most));
    frame.render_widget(Paragraph::new(lines).scroll((scroll as u16, 0)), inner);
    if most > 0 && area.height > 2 {
        let text = match (scroll > 0, scroll < most) {
            (true, true) => " ↑ ↓ more: pgup, pgdn ",
            (true, false) => " ↑ more: pgup ",
            _ => " ↓ more: pgdn ",
        };
        let row = Rect::new(area.x + 2, area.bottom() - 1, area.width - 4, 1);
        frame.render_widget(Line::styled(text, bold(look().gold)).right_aligned(), row);
    }
    lines_used
}

fn definition(frame: &mut Frame, step: &Step, area: Rect, color: Color) {
    let width = 84.min(area.width - 4);
    let mut lines = definition_lines(step, width - 6, color);
    if lines.len() as u16 + 4 > area.height {
        lines.retain(|line| line.width() > 0);
    }
    let height = lines.len() as u16 + 4;
    let area = center(area, width, height);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(color))
        .style(Style::new().bg(look().card))
        .title(Span::styled(" ◆ new in your codex ", bold(color)))
        .padding(Padding::new(2, 2, 1, 1));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(Paragraph::new(lines), inner);
}

fn definition_lines(step: &Step, width: u16, color: Color) -> Vec<Line<'static>> {
    let mut lines = vec![
        Line::styled(step.term.clone(), bold(color)),
        Line::raw(""),
        Line::styled("the definition", fg(look().dim)),
    ];
    lines.extend(rich(&step.formal, width, fg(look().text), color));
    lines.push(Line::raw(""));
    lines.push(Line::styled("in plain words", fg(look().dim)));
    lines.extend(rich(&step.plain, width, fg(look().text), color));
    if !step.show.is_empty() {
        lines.push(Line::raw(""));
        lines.push(Line::styled("for example", fg(look().dim)));
        for line in plain(&step.show, fg(look().gold)) {
            let mut line = line;
            line.spans.insert(0, Span::styled("▎ ", fg(color)));
            lines.push(line);
        }
    }
    lines
}

fn show_box(frame: &mut Frame, text: &str, area: Rect) -> Rect {
    if text.is_empty() {
        return area;
    }
    let height = text.trim_end().lines().count() as u16 + 2;
    let [top, rest] =
        Layout::vertical([Constraint::Length(height), Constraint::Fill(1)]).areas(area);
    let inner = boxed(frame, top, "look", look().edge);
    frame.render_widget(Paragraph::new(plain(text, fg(look().gold))), inner);
    rest
}

fn ask(frame: &mut Frame, play: &Play, area: Rect, color: Color) {
    let step = play.step();
    let area = show_box(frame, &step.show, area);
    let mut y = area.y;
    for (at, option) in step.options.iter().enumerate() {
        let here = at == play.choice;
        let gone = play.struck[at];
        let won = play.solved && option.right;
        let (edge, text) = match (won, gone, here) {
            (true, _, _) => (look().good, bold(look().good)),
            (_, true, _) => (
                look().raised,
                fg(look().edge).add_modifier(Modifier::CROSSED_OUT),
            ),
            (_, _, true) if !play.solved => (color, bold(look().text)),
            _ => (look().edge, fg(look().dim)),
        };
        let lines: Vec<Line> = rich(
            &format!("{}  {}", at + 1, option.text),
            area.width.saturating_sub(4),
            text,
            color,
        );
        let height = lines.len() as u16 + 2;
        if y + height > area.bottom() {
            break;
        }
        let inner = boxed(frame, Rect::new(area.x, y, area.width, height), "", edge);
        frame.render_widget(Paragraph::new(lines), inner);
        y += height;
    }
}

fn input(frame: &mut Frame, editor: &Editor, area: Rect, title: &str, color: Color, live: bool) {
    let inner = boxed(frame, area, title, color);
    let width = usize::from(inner.width).max(1);
    let mut rows: Vec<Line> = Vec::new();
    let mut cursor = (0u16, 0u16);
    for (at, line) in editor.lines.iter().enumerate() {
        let first = rows.len();
        if at == editor.row {
            cursor = (
                (editor.col % width) as u16,
                (first + editor.col / width) as u16,
            );
        }
        for piece in line.chunks(width) {
            let text: String = piece
                .iter()
                .map(|c| if *c == '\t' { '→' } else { *c })
                .collect();
            rows.push(Line::styled(text, bold(look().text)));
        }
        if line.len() % width == 0 {
            rows.push(Line::raw(""));
        }
    }
    let scroll = (cursor.1 + 1).saturating_sub(inner.height);
    frame.render_widget(Paragraph::new(rows).scroll((scroll, 0)), inner);
    if live && inner.height > 0 {
        frame.set_cursor_position((inner.x + cursor.0, inner.y + cursor.1 - scroll));
    }
}

fn predict(frame: &mut Frame, play: &Play, area: Rect, color: Color) {
    let area = show_box(frame, &play.step().show, area);
    let [top, rest] = Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]).areas(area);
    let edge = if play.solved { look().good } else { color };
    input(
        frame,
        &play.editor,
        top,
        "your prediction",
        edge,
        !play.solved,
    );
    if play.tape.run.is_some() {
        tape(frame, &play.tape, rest, color);
    }
}

fn page(text: &str, got: &[Hit], want: Option<&[Hit]>) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let mut base = 0;
    for (row, line) in text.split('\n').enumerate() {
        let tail = line.trim_end_matches(' ').len();
        let mut letters: Vec<(char, Style)> = Vec::new();
        let empty = |at: usize| got.contains(&(at, at));
        for (offset, c) in line.char_indices() {
            let at = base + offset;
            if empty(at) {
                letters.push(('┊', fg(look().blood)));
            }
            let hit = got.iter().position(|h| h.0 <= at && at < h.1);
            let goal = want.and_then(|w| w.iter().find(|h| h.0 <= at && at < h.1));
            let shown = match c {
                ' ' if offset >= tail => '·',
                '\t' => '→',
                c => c,
            };
            let paint = |color: Color| Style::new().fg(look().ink).bg(color);
            let style = match (hit, goal) {
                (Some(n), g) => {
                    let exact = want.is_none() || g == Some(&got[n]);
                    let color = match (exact, g) {
                        (true, _) if n % 2 == 0 => look().good,
                        (true, _) => look().good_dark,
                        (false, Some(_)) => look().gold,
                        (false, None) => look().blood,
                    };
                    paint(color).add_modifier(Modifier::BOLD)
                }
                (None, Some(_)) => bold(look().gold).add_modifier(Modifier::UNDERLINED),
                (None, None) if shown != c => fg(look().edge),
                (None, None) => fg(look().text),
            };
            letters.push((shown, style));
        }
        if empty(base + line.len()) {
            letters.push(('┊', fg(look().blood)));
        }
        let mut out = pack(&letters);
        out.spans.insert(
            0,
            Span::styled(format!("{:>2}  ", row + 1), fg(look().edge)),
        );
        lines.push(out);
        base += line.len() + 1;
    }
    lines
}

fn regex(frame: &mut Frame, play: &Play, area: Rect, color: Color) {
    let step = play.step();
    let text = judge::full_text(step, play.revealed);
    let want = judge::targets(step, &text);
    let pattern = play.editor.text();
    let result = pattern::spans(&pattern, &text);
    let got = result.clone().unwrap_or_default();
    let area = if play.tape.watch {
        search_view(frame, &play.tape, &text, area, color)
    } else {
        let height = (text.split('\n').count() as u16 + 2).min(area.height.saturating_sub(5));
        let [top, rest] =
            Layout::vertical([Constraint::Length(height), Constraint::Fill(1)]).areas(area);
        let inner = boxed(frame, top, "the page", look().edge);
        frame.render_widget(Paragraph::new(page(&text, &got, Some(&want))), inner);
        rest
    };
    let [entry, status, below] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(4),
        Constraint::Fill(1),
    ])
    .areas(area);
    if result.is_ok() {
        reading(frame, &pattern, below);
    }

    let caught = want.iter().filter(|w| got.contains(w)).count();
    let extra = got.iter().filter(|g| !want.contains(g)).count();
    let exact = caught == want.len() && extra == 0;
    let edge = match (&result, exact) {
        (Err(_), _) => look().blood,
        (_, true) => look().good,
        _ => color,
    };
    input(
        frame,
        &play.editor,
        entry,
        "your pattern",
        edge,
        !play.solved,
    );
    let mut lines = vec![match &result {
        Err(why) => Line::styled(format!("  not a pattern yet: {why}"), fg(look().dim)),
        Ok(_) => Line::from(vec![
            Span::styled(
                format!("  {caught} of {} targets", want.len()),
                fg(look().good),
            ),
            Span::styled("   ", fg(look().edge)),
            Span::styled(
                format!("{extra} wrong"),
                fg(if extra > 0 { look().blood } else { look().dim }),
            ),
            Span::styled(
                if exact && !play.solved {
                    "     press enter"
                } else {
                    ""
                },
                bold(look().text),
            ),
        ]),
    }];
    if status.height > 2 {
        lines.push(Line::raw(""));
        lines.push(Line::from(vec![
            Span::raw("  "),
            Span::styled(
                "target",
                bold(look().gold).add_modifier(Modifier::UNDERLINED),
            ),
            Span::raw("  "),
            Span::styled(" caught ", Style::new().fg(look().ink).bg(look().good)),
            Span::raw("  "),
            Span::styled(" wrong size ", Style::new().fg(look().ink).bg(look().gold)),
            Span::raw("  "),
            Span::styled(
                " not a target ",
                Style::new().fg(look().ink).bg(look().blood),
            ),
        ]));
    }
    frame.render_widget(Paragraph::new(lines), status);
}

fn replace(frame: &mut Frame, play: &Play, area: Rect, color: Color) {
    let step = play.step();
    let text = judge::full_text(step, play.revealed);
    let command = play.editor.text();
    let goal = pattern::swap(&step.solution, &text).unwrap_or_default();
    let swap = pattern::parse_swap(&command);
    let mine = swap
        .as_ref()
        .map_or_else(|why| Err(why.clone()), |swap| pattern::apply(swap, &text));
    let hits = swap
        .ok()
        .and_then(|swap| pattern::spans(&swap.pattern, &text).ok())
        .unwrap_or_default();
    let mut lines = Vec::new();
    let before = page(&text, &hits, None);
    let results = mine.clone().unwrap_or_else(|_| text.clone());
    for ((line, now), aim) in before
        .into_iter()
        .zip(results.split('\n'))
        .zip(goal.split('\n'))
    {
        let right = now == aim;
        lines.push(line);
        lines.push(Line::from(vec![
            Span::styled("yours ", fg(look().dim)),
            Span::styled(
                now.to_string(),
                if right {
                    bold(look().good)
                } else {
                    fg(look().blood)
                },
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("goal  ", fg(look().dim)),
            Span::styled(aim.to_string(), fg(look().gold)),
        ]));
        lines.push(Line::raw(""));
    }
    lines.pop();
    let area = if play.tape.watch {
        search_view(frame, &play.tape, &text, area, color)
    } else {
        let height = (lines.len() as u16 + 2).min(area.height.saturating_sub(4));
        let [top, rest] =
            Layout::vertical([Constraint::Length(height), Constraint::Fill(1)]).areas(area);
        let inner = boxed(frame, top, "the page", look().edge);
        frame.render_widget(Paragraph::new(lines), inner);
        rest
    };
    let [entry, status, below] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(2),
        Constraint::Fill(1),
    ])
    .areas(area);
    if let Ok(swap) = pattern::parse_swap(&command)
        && mine.is_ok()
    {
        reading(frame, &swap.pattern, below);
    }
    let edge = if mine.as_ref() == Ok(&goal) {
        look().good
    } else {
        color
    };
    input(
        frame,
        &play.editor,
        entry,
        "your command: s/old/new/",
        edge,
        !play.solved,
    );
    if let Err(why) = mine {
        frame.render_widget(
            Line::styled(
                format!("  not a command yet: {}", why.replace('`', "")),
                fg(look().dim),
            ),
            status,
        );
    }
}

fn code(frame: &mut Frame, play: &Play, area: Rect, color: Color) {
    let step = play.step();
    let Some(language) = step.lang else { return };
    let width = usize::from(area.width.saturating_sub(4)).max(1);
    let rows: usize = play
        .editor
        .lines
        .iter()
        .map(|line| line.len() / width + 1)
        .sum();
    let floor = if Play::many(step) { 5 } else { 1 };
    let running = play.tape.run.is_some();
    let room = area
        .height
        .saturating_sub(if running { 16 } else { 6 })
        .max(3);
    let height = (rows.max(floor) as u16 + 2).min(room);
    let tests = (step.tests.len() as u16 + 2).min(if running && area.height < 26 { 4 } else { 9 });
    let [entry, cheat, cases, rest] = Layout::vertical([
        Constraint::Length(height),
        Constraint::Length(1),
        Constraint::Length(tests),
        Constraint::Fill(1),
    ])
    .areas(area);
    let size = play
        .editor
        .text()
        .chars()
        .filter(|c| !c.is_whitespace())
        .count();
    let title = match step.limit {
        Some(limit) => format!("{}   {size} of {limit} symbols", language.name()),
        None => language.name().to_string(),
    };
    let edge = if play.solved { look().good } else { color };
    input(
        frame,
        &play.editor,
        entry,
        &title,
        edge,
        !play.solved && !play.tape.watch,
    );
    frame.render_widget(
        Line::styled(format!("  {}", language.cheat()), fg(look().dim)),
        cheat,
    );

    let inner = boxed(frame, cases, "it must do this", look().edge);
    let quote = |text: &str| match text {
        "" => "nothing".to_string(),
        text => text
            .chars()
            .map(|c| {
                if c.is_control() {
                    format!("(number {})", c as u32)
                } else {
                    c.to_string()
                }
            })
            .collect(),
    };
    let first = play
        .cases
        .iter()
        .position(|c| *c == Some(false))
        .map_or(0, |at| (at + 1).saturating_sub(inner.height.into()));
    let lines: Vec<Line> = step
        .tests
        .iter()
        .zip(&play.cases)
        .skip(first)
        .map(|(case, state)| {
            let (mark, tint) = match state {
                Some(true) => ("✓ ", look().good),
                Some(false) => ("✗ ", look().blood),
                None => ("· ", look().dim),
            };
            Line::from(vec![
                Span::styled(mark, bold(tint)),
                Span::styled(format!("{:<14}", quote(&case.input)), fg(look().text)),
                Span::styled("  →  ", fg(look().dim)),
                Span::styled(quote(&case.out), fg(look().gold)),
            ])
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), inner);
    if running {
        tape(frame, &play.tape, rest, color);
    }
}

fn wrap_marked(letters: Vec<(char, Style)>, width: u16) -> Vec<Line<'static>> {
    letters
        .chunks(usize::from(width.max(1)))
        .map(pack)
        .collect()
}

fn marker() -> Style {
    Style::new()
        .fg(look().ink)
        .bg(look().gold)
        .add_modifier(Modifier::BOLD)
}

fn tape(frame: &mut Frame, tape: &Tape, area: Rect, color: Color) {
    let Some(run) = &tape.run else { return };
    let Some(shot) = run.shots.get(tape.shot) else {
        return;
    };
    if area.height < 3 {
        return;
    }
    let last = run.shots.len() - 1;
    let end = match (&run.end, tape.shot == last) {
        (_, false) => "",
        (End::Done, _) => "   finished",
        (End::Endless, _) => "   and so on, forever",
        (End::Broken(_), _) => "   it broke here",
    };
    let title = format!(
        "{}  step {} of {}{}{end}",
        if tape.playing { "▶" } else { "‖" },
        tape.shot,
        last,
        if run.steps > last + 1 { "+" } else { "" }
    );
    let edge = if tape.watch { color } else { look().edge };
    let inner = boxed(frame, area, &title, edge);
    let words = if inner.height >= 6 { 2 } else { 0 };
    let [says, view] =
        Layout::vertical([Constraint::Length(words), Constraint::Fill(1)]).areas(inner);
    let told = match (&run.end, tape.shot == last) {
        (End::Broken(why), true) => why.clone(),
        _ => explain::narrate(run, tape.shot),
    };
    let told = rich(&told, says.width, bold(look().text), look().gold);
    frame.render_widget(Paragraph::new(told), says);
    let lines = match run.lang {
        Lang::Brainfuck => brainfuck_view(run, shot, view),
        Lang::Befunge => befunge_view(shot),
        Lang::Machine => machine_view(run, shot),
        Lang::Markov | Lang::Ski => text_view(run, tape.shot, view),
    };
    frame.render_widget(Paragraph::new(lines), view);
}

fn visible(byte: u8) -> String {
    match byte {
        10 => "\\n".into(),
        32 => "sp".into(),
        33..=126 => (byte as char).to_string(),
        _ => String::new(),
    }
}

fn brainfuck_view(run: &Run, shot: &Shot, area: Rect) -> Vec<Line<'static>> {
    let letters = run
        .program
        .chars()
        .enumerate()
        .filter(|(_, c)| *c != '\n')
        .map(|(at, c)| {
            (
                c,
                if shot.at == Some(at) {
                    marker()
                } else {
                    fg(look().dim)
                },
            )
        })
        .collect();
    let mut lines = wrap_marked(letters, area.width);
    let focus = lines
        .iter()
        .position(|l| l.spans.iter().any(|s| s.style == marker()))
        .unwrap_or(0);
    let keep = usize::from(area.height.saturating_sub(7)).max(1);
    let skip = (focus + 1).saturating_sub(keep);
    lines = lines.into_iter().skip(skip).take(keep).collect();
    let fit = (usize::from(area.width) / 6).max(3);
    let first = (shot.ptr + 2).saturating_sub(fit);
    let mut rows: [Vec<Span>; 5] = Default::default();
    for at in first..first + fit {
        let here = at == shot.ptr;
        let value = shot.cells.get(at).copied().unwrap_or(0);
        let tint = if here {
            fg(look().gold)
        } else {
            fg(look().edge)
        };
        let number = if here {
            bold(look().gold)
        } else if value > 0 {
            fg(look().text)
        } else {
            fg(look().edge)
        };
        rows[0].push(Span::styled("╭───╮ ", tint));
        rows[1].push(Span::styled("│", tint));
        rows[1].push(Span::styled(format!("{value:^3}"), number));
        rows[1].push(Span::styled("│ ", tint));
        rows[2].push(Span::styled("╰───╯ ", tint));
        rows[3].push(Span::styled(
            if here { "  ▲   " } else { "      " },
            bold(look().gold),
        ));
        rows[4].push(Span::styled(
            format!("{:^6}", visible(value)),
            fg(look().dim),
        ));
    }
    let [top, middle, bottom, finger, names] = rows;
    lines.extend([top, middle, bottom, names, finger].map(Line::from));
    lines.push(said(&shot.out));
    lines
}

fn said(out: &str) -> Line<'static> {
    let clean: String = out
        .chars()
        .map(|c| if c.is_control() { '·' } else { c })
        .collect();
    Line::from(vec![
        Span::styled("says  ", fg(look().dim)),
        Span::styled(clean, bold(look().good)),
    ])
}

fn befunge_view(shot: &Shot) -> Vec<Line<'static>> {
    let mut lines: Vec<Line> = shot
        .text
        .lines()
        .enumerate()
        .map(|(y, row)| {
            let letters: Vec<(char, Style)> = row
                .chars()
                .enumerate()
                .map(|(x, c)| {
                    if (x, y) == (shot.x, shot.y) {
                        (c, marker())
                    } else if c == ' ' {
                        ('·', fg(look().raised))
                    } else {
                        (c, fg(look().text))
                    }
                })
                .collect();
            pack(&letters)
        })
        .collect();
    lines.push(Line::raw(""));
    let mut pile = vec![Span::styled("pile  ", fg(look().dim))];
    for (at, value) in shot.stack.iter().enumerate() {
        let top = at + 1 == shot.stack.len();
        pile.push(Span::styled(
            format!(" {value} "),
            if top {
                marker()
            } else {
                Style::new().fg(look().text).bg(look().raised)
            },
        ));
        pile.push(Span::raw(" "));
    }
    lines.push(Line::from(pile));
    lines.push(said(&shot.out));
    lines
}

fn machine_view(run: &Run, shot: &Shot) -> Vec<Line<'static>> {
    let at = shot.at.unwrap_or(0);
    let mut reading = vec![Span::styled("text   ", fg(look().dim))];
    let next = run.input.chars().nth(at);
    for (n, c) in run.input.chars().enumerate() {
        let style = match n.cmp(&at) {
            std::cmp::Ordering::Less => fg(look().edge),
            std::cmp::Ordering::Equal => marker(),
            std::cmp::Ordering::Greater => fg(look().text),
        };
        reading.push(Span::styled(format!(" {c} "), style));
    }
    let mut stands = vec![Span::styled("stands ", fg(look().dim))];
    if shot.states.is_empty() {
        stands.push(Span::styled("nowhere, it is lost", fg(look().blood)));
    }
    for state in &shot.states {
        stands.push(Span::styled(
            format!(" {state} "),
            Style::new()
                .fg(look().ink)
                .bg(look().good)
                .add_modifier(Modifier::BOLD),
        ));
        stands.push(Span::raw(" "));
    }
    let mut lines = vec![Line::from(reading), Line::raw(""), Line::from(stands)];
    if !shot.out.is_empty() {
        lines.push(said(&shot.out));
    } else {
        lines.push(Line::raw(""));
    }
    lines.push(Line::raw(""));
    for body in run.program.lines().filter(|l| !l.trim().is_empty()) {
        let words: Vec<&str> = body.split_whitespace().collect();
        let used = matches!(words.as_slice(), [from, symbol, _]
            if shot.states.iter().any(|s| s == from)
                && next.is_some_and(|c| *symbol == "." || *symbol == c.to_string()));
        lines.push(Line::styled(
            format!("{} {body}", if used { "▸" } else { " " }),
            if used {
                bold(look().gold)
            } else {
                fg(look().dim)
            },
        ));
    }
    lines
}

fn text_view(run: &Run, now: usize, area: Rect) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    if run.lang == Lang::Markov {
        for (at, rule) in run.program.lines().enumerate() {
            let used = run.shots[now].at == Some(at);
            lines.push(Line::styled(
                format!("{} {rule}", if used { "▸" } else { " " }),
                if used {
                    bold(look().gold)
                } else {
                    fg(look().dim)
                },
            ));
        }
        lines.push(Line::raw(""));
    }
    let keep = usize::from(area.height).saturating_sub(lines.len()).max(1);
    let first = (now + 1).saturating_sub(keep);
    for (at, shot) in run.shots.iter().enumerate().take(now + 1).skip(first) {
        let text = &shot.text;
        let text = if text.is_empty() { "(nothing)" } else { text };
        let here = at == now;
        lines.push(Line::from(vec![
            Span::styled(format!("{at:>4}  "), fg(look().edge)),
            Span::styled(
                text.to_string(),
                if here {
                    bold(look().good)
                } else {
                    fg(look().dim)
                },
            ),
        ]));
    }
    lines
}

fn level(level: usize) -> Vec<Span<'static>> {
    let (name, tint) = match level {
        1 => ("stable", look().good),
        2 => ("serious", look().gold),
        _ => ("critical", look().blood),
    };
    vec![
        Span::styled("●".repeat(level), fg(tint)),
        Span::styled("●".repeat(3 - level), fg(look().raised)),
        Span::styled(format!("  {name}"), fg(tint)),
    ]
}

fn ward(frame: &mut Frame, app: &App, body: Rect, foot: Rect) {
    let patient = &app.patients[app.ward];
    let color = track_color(patient.world);
    let [left, right] =
        Layout::horizontal([Constraint::Length(42), Constraint::Fill(1)]).areas(body);
    let saved = (0..app.patients.len())
        .filter(|n| app.rescued(*n).is_some())
        .count();
    let title = format!("intensive care   {saved} of {}", app.patients.len());
    let inner = boxed(frame, left, &title, look().edge);
    let mut lines = Vec::new();
    let mut here_at = 0;
    for (at, other) in app.patients.iter().enumerate() {
        let tint = track_color(other.world);
        if at == 0 || app.patients[at - 1].world != other.world {
            if at > 0 {
                lines.push(Line::raw(""));
            }
            lines.push(Line::styled(
                app.tracks[other.world].name.clone(),
                bold(tint),
            ));
        }
        let here = at == app.ward;
        if here {
            here_at = lines.len();
        }
        let (mark, shade) = match app.rescued(at) {
            Some(size) if size <= app.par(at) => ("★", look().gold),
            Some(_) => ("●", look().good),
            None => ("○", look().dim),
        };
        let name = format!("{:<31}", other.title);
        let mut line = Line::from(vec![
            Span::styled(if here { "▌ " } else { "  " }, fg(tint)),
            Span::styled(format!("{mark} "), fg(shade)),
            Span::styled(
                name,
                if here {
                    bold(look().text)
                } else {
                    fg(look().text)
                },
            ),
            level(other.level).swap_remove(0),
            level(other.level).swap_remove(1),
        ]);
        if here {
            line = line.style(Style::new().bg(look().raised));
        }
        lines.push(line);
    }
    let most = lines.len().saturating_sub(inner.height.into());
    let scroll = here_at
        .saturating_sub(usize::from(inner.height) / 2)
        .min(most);
    frame.render_widget(Paragraph::new(lines).scroll((scroll as u16, 0)), inner);

    let inner = boxed(
        frame,
        right,
        &app.tracks[patient.world].name.to_lowercase(),
        color,
    );
    let width = inner.width.min(76);
    let step = &patient.step;
    let mut lines = vec![
        Line::styled(patient.title.clone(), bold(look().text)),
        Line::from(level(patient.level)),
        Line::raw(""),
    ];
    lines.extend(rich(&step.say, width, fg(look().text), color));
    lines.push(Line::raw(""));
    lines.push(Line::styled("your job", bold(look().gold)));
    lines.extend(rich(&step.task, width, fg(look().text), color));
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![
        Span::styled("the doctor needs  ", fg(look().dim)),
        Span::styled(format!("{} symbols", app.par(app.ward)), bold(look().text)),
    ]));
    lines.push(match app.rescued(app.ward) {
        Some(size) => Line::from(vec![
            Span::styled("your best         ", fg(look().dim)),
            Span::styled(
                format!("{size} symbols"),
                bold(if size <= app.par(app.ward) {
                    look().gold
                } else {
                    look().good
                }),
            ),
        ]),
        None => Line::styled("nobody has saved this one yet", fg(look().dim)),
    });
    let lessons = &app.tracks[patient.world].lessons;
    let known = (0..lessons.len())
        .filter(|l| app.best(patient.world, *l).is_some())
        .count();
    if known < lessons.len() {
        lines.push(Line::raw(""));
        let text = format!(
            "This one expects all of {}. You have done {known} of {} lessons there. Nobody will stop you.",
            app.tracks[patient.world].name,
            lessons.len()
        );
        lines.extend(rich(&text, width, fg(look().dim), color));
    }
    let used = lines.len() as u16;
    frame.render_widget(Paragraph::new(lines), inner);
    let spare = inner.height.saturating_sub(used + 1);
    if spare >= 10 {
        let height = spare.min(18);
        let hole = Rect::new(inner.x, inner.bottom() - height, inner.width, height);
        let brain = center(hole, height * 5 / 2, height);
        art::brain(frame.buffer_mut(), brain, app.tick, &rewired(app));
    }
    keys(
        frame,
        foot,
        color,
        &[
            ("enter", "operate"),
            ("↑ ↓", "patient"),
            ("← →", "world"),
            ("esc", "back"),
        ],
    );
}

fn themes(frame: &mut Frame, app: &App, body: Rect, foot: Rect) {
    let [left, right] =
        Layout::horizontal([Constraint::Length(36), Constraint::Fill(1)]).areas(body);
    let inner = boxed(frame, left, "themes", look().flesh);
    let airy = usize::from(inner.height) >= THEMES.len() * 2;
    let mut lines = Vec::new();
    for (at, theme) in THEMES.iter().enumerate() {
        let here = at == app.theme;
        let mut spans = vec![
            Span::styled(if here { "▌ " } else { "  " }, bold(look().flesh)),
            Span::styled(
                format!("{:<16}", theme.name),
                if here {
                    bold(look().text)
                } else {
                    fg(look().text)
                },
            ),
        ];
        for color in theme.tracks {
            spans.push(Span::styled("██", Style::new().fg(color).bg(theme.bg)));
        }
        let mut line = Line::from(spans);
        if here {
            line = line.style(Style::new().bg(look().raised));
        }
        lines.push(line);
        if airy {
            lines.push(Line::raw(""));
        }
    }
    frame.render_widget(Paragraph::new(lines), inner);

    let theme = look();
    let [note, text, sample, rest] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(5),
        Constraint::Length(6),
        Constraint::Fill(1),
    ])
    .areas(right);
    let inner = boxed(frame, note, &theme.name.to_lowercase(), theme.flesh);
    frame.render_widget(Line::styled(theme.note, fg(theme.text)), inner);
    let inner = boxed(frame, text, "the doctor", theme.edge);
    let said = "The pattern `c.t` needs *exactly one* character in the middle. That is why it leaves the last line alone.";
    let lines = rich(said, inner.width, fg(theme.text), theme.flesh);
    frame.render_widget(Paragraph::new(lines), inner);
    let inner = boxed(frame, sample, "the page", theme.edge);
    let words = "a cat on a cot\nwe cut it\ncoat, ct";
    let hits = [(2, 5), (11, 14), (18, 21), (25, 27)];
    let goals = [(2, 5), (11, 14), (18, 21), (25, 28)];
    let mut lines = page(words, &hits, Some(&goals));
    lines.push(Line::from(vec![
        Span::styled("✓ yes   ", bold(theme.good)),
        Span::styled("✗ look again   ", bold(theme.blood)),
        Span::styled("? hint", bold(theme.gold)),
    ]));
    frame.render_widget(Paragraph::new(lines), inner);
    if rest.height >= 6 {
        let height = rest.height.min(22);
        let brain = center(rest, (height * 5 / 2).min(rest.width), height);
        art::brain(frame.buffer_mut(), brain, app.tick, &[0.5; 6]);
    }
    keys(
        frame,
        foot,
        theme.flesh,
        &[
            ("enter", "wear it"),
            ("↑ ↓", "try on"),
            ("esc", "never mind"),
        ],
    );
}

fn done(frame: &mut Frame, app: &App, body: Rect, foot: Rect) {
    let Some(play) = &app.play else { return };
    let color = play.place.map_or(look().gold, |(t, _)| track_color(t));
    let width = 76.min(body.width - 4);
    let (cells, _) = app.last;
    let mut lines = Vec::new();
    let mut score = dots(cells, look().flesh);
    score.push(Span::styled(
        match cells {
            FULL => "   flawless",
            7.. => "   a clean cut",
            4.. => "   it hurt, it worked",
            _ => "   you are awake. barely",
        },
        fg(look().dim),
    ));
    let heading = match play.place {
        Some((t, l)) => app.tracks[t].lessons[l].title.clone(),
        None => "Shock therapy".into(),
    };
    lines.push(Line::styled(heading, bold(look().text)));
    lines.push(Line::raw(""));
    lines.push(Line::from(score));
    lines.push(Line::raw(""));
    match play.place {
        Some((t, l)) => {
            let lesson = &app.tracks[t].lessons[l];
            for step in lesson.steps.iter().filter(|s| s.kind == Kind::Define) {
                lines.push(Line::from(vec![
                    Span::styled("◆ ", fg(color)),
                    Span::styled(step.term.clone(), fg(look().text)),
                ]));
            }
            lines.push(Line::raw(""));
            lines.extend(rich(&lesson.outro, width - 6, fg(look().text), color));
        }
        None => lines.extend(rich(
            "Whatever hurt just now is what you should look at again. The codex has the words, and the rooms are still open.",
            width - 6,
            fg(look().text),
            color,
        )),
    }
    let height = lines.len() as u16 + 4;
    let tall = body.height.saturating_sub(height + 1).min(14);
    let whole = center(body, width, height + tall);
    if tall >= 8 {
        let area = center(
            Rect::new(whole.x, whole.y, whole.width, tall),
            tall * 5 / 2,
            tall,
        );
        art::brain(frame.buffer_mut(), area, app.tick, &rewired(app));
    }
    let card = Rect::new(
        whole.x,
        whole.bottom() - height.min(whole.height),
        whole.width,
        height.min(whole.height),
    );
    let block = panel("operation complete", color).padding(Padding::new(2, 2, 1, 1));
    let inner = block.inner(card);
    frame.render_widget(block, card);
    frame.render_widget(Paragraph::new(lines), inner);
    keys(frame, foot, color, &[("enter", "go on"), ("m", "map")]);
}

fn blackout(frame: &mut Frame, app: &App, body: Rect, foot: Rect) {
    let width = 66.min(body.width - 4);
    let reply = app
        .play
        .as_ref()
        .and_then(|play| play.log.last())
        .map_or("", |(_, text)| text.as_str());
    let mut lines = vec![
        Line::styled("no cells left", bold(look().blood)),
        Line::raw(""),
    ];
    lines.extend(rich(
        "That is fine. Nobody was hurt who was not going to be replaced anyway. The last thing I told you was:",
        width - 6,
        fg(look().text),
        look().blood,
    ));
    lines.push(Line::raw(""));
    lines.extend(rich(reply, width - 6, fg(look().gold), look().gold));
    lines.push(Line::raw(""));
    lines.extend(rich(
        "Start over with ten fresh ones. You know more now than you did the first time.",
        width - 6,
        fg(look().dim),
        look().blood,
    ));
    let beat = (app.tick / 2) as usize;
    let pulse: String = (0..usize::from(body.width))
        .map(|x| match (x + 400 - beat % 200) % 200 {
            0 => '╱',
            1 => '╲',
            _ => '─',
        })
        .collect();
    let area = center(body, width, lines.len() as u16 + 4);
    let above = Rect::new(body.x, area.y.saturating_sub(2), body.width, 1);
    frame.render_widget(Line::styled(pulse, fg(look().blood)), above);
    let block = panel("blackout", look().blood).padding(Padding::new(2, 2, 1, 1));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(Paragraph::new(lines), inner);
    keys(frame, foot, look().blood, &[("enter", "wake up")]);
}

fn codex(frame: &mut Frame, app: &App, body: Rect, foot: Rect) {
    let terms = app.terms();
    let [left, right] =
        Layout::horizontal([Constraint::Length(39), Constraint::Fill(1)]).areas(body);
    let known = terms.iter().filter(|t| t.2).count();
    let inner = boxed(
        frame,
        left,
        &format!("codex   {known} of {}", terms.len()),
        look().flesh,
    );
    let lines: Vec<Line> = terms
        .iter()
        .enumerate()
        .map(|(at, (track, step, known))| {
            let here = at == app.codex;
            let name = if *known {
                step.term.clone()
            } else {
                "░".repeat(step.term.chars().count().min(20))
            };
            let style = match (here, known) {
                (true, true) => bold(look().text).bg(look().raised),
                (true, false) => fg(look().dim).bg(look().raised),
                (false, true) => fg(look().text),
                (false, false) => fg(look().raised),
            };
            Line::from(vec![
                Span::styled("▎", fg(track_color(*track))),
                Span::styled(format!(" {name} "), style),
            ])
        })
        .collect();
    let half = inner.height / 2;
    let most = (lines.len() as u16).saturating_sub(inner.height);
    let scroll = (app.codex as u16).saturating_sub(half).min(most);
    frame.render_widget(Paragraph::new(lines).scroll((scroll, 0)), inner);

    let (track, step, known) = terms[app.codex];
    let color = track_color(track);
    let block =
        panel(&app.tracks[track].name.to_lowercase(), color).padding(Padding::new(2, 2, 1, 1));
    let inner = block.inner(right);
    frame.render_widget(block, right);
    let lines = if known {
        definition_lines(step, inner.width.min(80), color)
    } else {
        rich(
            "You have not earned this word yet. Names come after the thing itself.",
            inner.width.min(80),
            fg(look().dim),
            color,
        )
    };
    frame.render_widget(Paragraph::new(lines), inner);
    keys(
        frame,
        foot,
        look().flesh,
        &[("↑ ↓", "browse"), ("esc", "back")],
    );
}

fn lab(frame: &mut Frame, app: &App, body: Rect, foot: Rect) {
    let lab = &app.lab;
    let at = match lab.lang {
        None => 0,
        Some(now) => Lang::ALL.iter().position(|l| *l == now).unwrap_or(0) + 1,
    };
    let color = track_color(at);
    let [head, cheat, main] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(2),
        Constraint::Fill(1),
    ])
    .areas(body);
    let mut spans = vec![Span::raw("  ")];
    for n in 0..6 {
        let name = if n == 0 {
            "regex"
        } else {
            Lang::ALL[n - 1].name()
        };
        let style = if n == at {
            Style::new()
                .fg(look().ink)
                .bg(color)
                .add_modifier(Modifier::BOLD)
        } else {
            fg(look().dim)
        };
        spans.push(Span::styled(format!(" {name} "), style));
        spans.push(Span::raw(" "));
    }
    frame.render_widget(Line::from(spans), head);
    let help = lab.lang.map_or(
        r".  [a-z]  [^a]  \d \w \s  * + ? {2,4}  ^ $ \b  (a|b)  \1  (?=a) (?!a) (?<=a) (?<!a)",
        Lang::cheat,
    );
    frame.render_widget(Line::styled(format!("  {help}"), fg(look().dim)), cheat);
    let edge = |on: bool| if on { color } else { look().edge };
    if lab.lang.is_none() {
        let text = lab.input.text();
        let result = pattern::spans(&lab.program.text(), &text);
        let [top, write, view] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Percentage(45),
            Constraint::Fill(1),
        ])
        .areas(main);
        input(
            frame,
            &lab.program,
            top,
            "pattern",
            if result.is_err() {
                look().blood
            } else {
                edge(!lab.on_input)
            },
            !lab.on_input,
        );
        input(
            frame,
            &lab.input,
            write,
            "text",
            edge(lab.on_input),
            lab.on_input,
        );
        match result {
            Ok(got) => {
                let pattern = lab.program.text();
                let rows = explain::read_pattern(&pattern).len() as u16 + 2;
                let [view, says] = Layout::vertical([
                    Constraint::Fill(1),
                    Constraint::Length(rows.min(view.height / 2)),
                ])
                .areas(view);
                reading(frame, &pattern, says);
                let inner = boxed(frame, view, &format!("{} matches", got.len()), look().edge);
                frame.render_widget(Paragraph::new(page(&text, &got, None)), inner);
            }
            Err(why) => {
                let inner = boxed(frame, view, "not a pattern yet", look().edge);
                let lines = rich(&why, inner.width, fg(look().dim), look().blood);
                frame.render_widget(Paragraph::new(lines), inner);
            }
        }
        keys(
            frame,
            foot,
            color,
            &[
                ("tab", "pattern or text"),
                ("ctrl n", "next language"),
                ("esc", "back"),
            ],
        );
        return;
    }
    let [top, feed, view] = Layout::vertical([
        Constraint::Length((lab.program.lines.len() as u16 + 2).clamp(5, 10)),
        Constraint::Length(3),
        Constraint::Fill(1),
    ])
    .areas(main);
    let writing = !lab.tape.watch;
    input(
        frame,
        &lab.program,
        top,
        "program",
        edge(writing && !lab.on_input),
        writing && !lab.on_input,
    );
    input(
        frame,
        &lab.input,
        feed,
        "input",
        edge(writing && lab.on_input),
        writing && lab.on_input,
    );
    match &lab.tape.run {
        Some(Run {
            end: End::Broken(why),
            shots,
            ..
        }) if shots.is_empty() => {
            let inner = boxed(frame, view, "it cannot start", look().blood);
            let lines = rich(why, inner.width, fg(look().text), look().blood);
            frame.render_widget(Paragraph::new(lines), inner);
        }
        Some(_) => tape(frame, &lab.tape, view, color),
        None => {}
    }
    let mut hints = vec![("ctrl r", "run"), ("tab", "program or input")];
    if lab.tape.watch {
        hints.extend([("← →", "step"), ("space", "play"), ("esc", "edit")]);
    } else {
        if lab.tape.run.is_some() {
            hints.push(("ctrl t", "walk"));
        }
        hints.extend([("ctrl n", "next language"), ("esc", "back")]);
    }
    keys(frame, foot, color, &hints);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content;
    use crate::save::Save;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    const SIZES: [(u16, u16); 4] = [(76, 22), (100, 30), (120, 40), (200, 55)];

    fn glance(app: &mut App) {
        look_at(app, &SIZES);
    }

    fn look_at(app: &mut App, sizes: &[(u16, u16)]) {
        app.tick();
        for (w, h) in sizes.iter().copied() {
            let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
            terminal.draw(|frame| draw(frame, app)).unwrap();
        }
    }

    fn press(app: &mut App, code: KeyCode) {
        app.key(code.into());
        glance(app);
    }

    fn ctrl(app: &mut App, c: char) {
        app.key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL));
        glance(app);
    }

    #[test]
    fn the_whole_game_plays_in_a_tiny_window() {
        play_everything(SIZES[0]);
    }

    #[test]
    fn the_whole_game_plays_in_a_small_window() {
        play_everything(SIZES[1]);
    }

    #[test]
    fn the_whole_game_plays_in_a_normal_window() {
        play_everything(SIZES[2]);
    }

    #[test]
    fn the_whole_game_plays_in_a_large_window() {
        play_everything(SIZES[3]);
    }

    fn play_everything(size: (u16, u16)) {
        let glance = |app: &mut App| look_at(app, &[size]);
        let press = |app: &mut App, code: KeyCode| {
            app.key(code.into());
            look_at(app, &[size]);
        };
        let ctrl = |app: &mut App, c: char| {
            app.key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL));
            look_at(app, &[size]);
        };
        let mut app = App::new(Save::default());
        glance(&mut app);
        press(&mut app, KeyCode::Enter);
        let mut guard = 0;
        while app.finished() < app.total() || app.screen != Screen::Title {
            guard += 1;
            assert!(guard < 5000, "stuck");
            if app.screen == Screen::Done {
                press(&mut app, KeyCode::Enter);
                continue;
            }
            let play = app.play.as_ref().unwrap();
            let step = play.step().clone();
            if play.solved {
                press(&mut app, KeyCode::Enter);
                continue;
            }
            press(&mut app, KeyCode::Tab);
            if step.kind == Kind::Ask {
                let at = step.options.iter().position(|o| o.right).unwrap();
                press(&mut app, KeyCode::Char(char::from(b'1' + at as u8)));
                press(&mut app, KeyCode::Enter);
            } else {
                let many = Play::many(&step);
                let answer = if step.kind == Kind::Predict {
                    step.answers[0].clone()
                } else {
                    step.solution.clone()
                };
                app.play.as_mut().unwrap().editor = Editor::new("", many);
                app.paste(&answer);
                ctrl(&mut app, 'r');
            }
            let play = app.play.as_ref().unwrap();
            assert!(play.solved, "{:?}", play.log);
            for _ in 0..12 {
                app.tick();
            }
            glance(&mut app);
        }
        press(&mut app, KeyCode::Char('j'));
        press(&mut app, KeyCode::Enter);
        for _ in 0..7 {
            press(&mut app, KeyCode::Right);
        }
    }

    fn to_work(app: &mut App) {
        while app.play.as_ref().unwrap().solved {
            press(app, KeyCode::Enter);
        }
    }

    #[test]
    fn the_search_can_be_watched_and_tools_opened() {
        let mut app = App::new(Save::default());
        app.start(0, 0);
        assert!(app.play.as_ref().unwrap().tape.watch);
        to_work(&mut app);
        press(&mut app, KeyCode::Char('a'));
        ctrl(&mut app, 't');
        assert!(app.play.as_ref().unwrap().tape.watch);
        press(&mut app, KeyCode::Right);
        press(&mut app, KeyCode::PageDown);
        press(&mut app, KeyCode::F(1));
        assert!(app.play.as_ref().unwrap().book.is_some());
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Esc);
        assert!(app.play.as_ref().unwrap().book.is_none());
        press(&mut app, KeyCode::Esc);
        assert!(!app.play.as_ref().unwrap().tape.watch);
        assert_eq!(app.screen, Screen::Lesson);
    }

    #[test]
    fn a_trial_run_and_the_first_hint_are_free() {
        let mut app = App::new(Save::default());
        app.start(3, 1);
        while app.play.as_ref().unwrap().step().kind != Kind::Code {
            app.play.as_mut().unwrap().solved = true;
            press(&mut app, KeyCode::Enter);
        }
        press(&mut app, KeyCode::Char('.'));
        ctrl(&mut app, 't');
        press(&mut app, KeyCode::Tab);
        let play = app.play.as_ref().unwrap();
        assert!(play.tape.watch && !play.solved);
        assert_eq!(play.cells, FULL);
        press(&mut app, KeyCode::Tab);
        assert_eq!(app.play.as_ref().unwrap().cells, FULL - 1);
    }

    #[test]
    fn every_patient_can_be_operated_on() {
        let mut app = App::new(Save::default());
        for at in 0..app.patients.len() {
            app.screen = Screen::Ward;
            app.ward = at;
            glance(&mut app);
            press(&mut app, KeyCode::Enter);
            for _ in 0..3 {
                press(&mut app, KeyCode::Tab);
            }
            let step = app.play.as_ref().unwrap().step().clone();
            app.paste("!");
            ctrl(&mut app, 'r');
            assert_eq!(app.play.as_ref().unwrap().cells, FULL);
            app.play.as_mut().unwrap().editor = Editor::new("", Play::many(&step));
            app.paste(&step.solution);
            ctrl(&mut app, 'r');
            assert!(app.play.as_ref().unwrap().solved, "{}", app.patients[at].id);
            assert_eq!(app.rescued(at), Some(app.par(at)));
            glance(&mut app);
            press(&mut app, KeyCode::Char('r'));
            press(&mut app, KeyCode::Char('r'));
            assert!(!app.play.as_ref().unwrap().solved);
        }
    }

    #[test]
    fn themes_can_be_tried_and_kept() {
        let mut app = App::new(Save::default());
        press(&mut app, KeyCode::Up);
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.screen, Screen::Themes);
        for _ in 0..THEMES.len() {
            glance(&mut app);
            press(&mut app, KeyCode::Down);
        }
        press(&mut app, KeyCode::Down);
        assert_eq!(look().id, THEMES[1].id);
        press(&mut app, KeyCode::Esc);
        assert_eq!(look().id, THEMES[0].id);
        for theme in THEMES.iter().skip(1) {
            press(&mut app, KeyCode::F(2));
            assert_eq!(app.save.theme, theme.id);
        }
        let app = App::new(app.save);
        assert_eq!(app.theme, THEMES.len() - 1);
    }

    #[test]
    fn mistakes_end_in_a_blackout_and_a_fresh_start() {
        let mut app = App::new(Save::default());
        press(&mut app, KeyCode::Enter);
        to_work(&mut app);
        for _ in 0..FULL {
            assert_eq!(app.screen, Screen::Lesson);
            press(&mut app, KeyCode::Char('z'));
            press(&mut app, KeyCode::Enter);
        }
        assert_eq!(app.screen, Screen::Blackout);
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.screen, Screen::Lesson);
        assert_eq!(app.play.as_ref().unwrap().cells, FULL);
    }

    #[test]
    fn hints_never_kill() {
        let mut app = App::new(Save::default());
        app.start(0, 0);
        to_work(&mut app);
        app.play.as_mut().unwrap().cells = 1;
        for _ in 0..6 {
            press(&mut app, KeyCode::Tab);
        }
        assert_eq!(app.screen, Screen::Lesson);
        assert_eq!(app.play.as_ref().unwrap().cells, 1);
    }

    #[test]
    fn the_lab_runs_every_language() {
        let mut app = App::new(Save::default());
        app.screen = Screen::Lab;
        glance(&mut app);
        for _ in 0..6 {
            ctrl(&mut app, 'r');
            for _ in 0..30 {
                app.tick();
            }
            glance(&mut app);
            press(&mut app, KeyCode::Right);
            press(&mut app, KeyCode::Char(' '));
            press(&mut app, KeyCode::Tab);
            press(&mut app, KeyCode::Char('['));
            ctrl(&mut app, 'r');
            ctrl(&mut app, 'n');
        }
        assert_eq!(app.lab.lang, None);
    }

    #[test]
    fn prose_marks_are_closed() {
        for patient in content::patients() {
            let step = patient.step;
            for text in [
                &step.say,
                &step.task,
                &step.after,
                &step.hints[0],
                &step.hints[1],
            ] {
                for line in text.lines() {
                    assert!(line.matches('`').count().is_multiple_of(2), "{line}");
                    let outside: String = line.split('`').step_by(2).collect();
                    assert!(outside.matches('*').count().is_multiple_of(2), "{line}");
                }
            }
        }
        for track in content::load() {
            for lesson in &track.lessons {
                for step in &lesson.steps {
                    let mut all = vec![
                        &step.say,
                        &step.task,
                        &step.after,
                        &step.formal,
                        &step.plain,
                    ];
                    all.extend(lesson.tools.iter().flat_map(|t| [&t.means, &t.eg]));
                    all.extend(&step.hints);
                    all.extend(step.options.iter().flat_map(|o| [&o.text, &o.reply]));
                    all.extend(step.traps.iter().map(|t| &t.reply));
                    for text in all {
                        for line in text.lines() {
                            assert!(line.matches('`').count().is_multiple_of(2), "{line}");
                            let outside: String = line.split('`').step_by(2).collect();
                            assert!(outside.matches('*').count().is_multiple_of(2), "{line}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn definitions_fit_a_small_window() {
        for track in content::load() {
            for lesson in &track.lessons {
                for step in lesson.steps.iter().filter(|s| s.kind == Kind::Define) {
                    let size = definition_lines(step, 78, look().text).len();
                    assert!(size + 4 <= 28, "{} needs {size}", step.term);
                }
            }
        }
    }
}
