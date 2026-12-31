use crate::content::{Kind, Step};
use crate::lang::{self, End, Run};
use crate::pattern::{self, Span};

#[derive(Debug, Default)]
pub struct Verdict {
    pub right: bool,
    pub free: bool,
    pub reply: String,
    pub reveal: bool,
    pub run: Option<Run>,
}

fn wrong(reply: impl Into<String>) -> Verdict {
    Verdict {
        reply: reply.into(),
        ..Verdict::default()
    }
}

fn free(reply: impl Into<String>) -> Verdict {
    Verdict {
        free: true,
        ..wrong(reply)
    }
}

fn right(step: &Step) -> Verdict {
    Verdict {
        right: true,
        reply: if step.after.is_empty() {
            "Yes. That is it.".into()
        } else {
            step.after.clone()
        },
        ..Verdict::default()
    }
}

pub fn full_text(step: &Step, revealed: bool) -> String {
    if revealed && !step.hidden.is_empty() {
        format!("{}\n{}", step.text.trim_end_matches('\n'), step.hidden)
    } else {
        step.text.trim_end_matches('\n').to_string()
    }
}

pub fn targets(step: &Step, text: &str) -> Vec<Span> {
    pattern::spans(&step.solution, text).unwrap_or_default()
}

pub fn size(step: &Step, answer: &str) -> usize {
    let whole = step.kind != Kind::Code;
    answer
        .chars()
        .filter(|c| whole || !c.is_whitespace())
        .count()
}

fn squeeze(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn trap(step: &Step, answer: &str) -> Option<String> {
    let tidy = squeeze(answer).to_lowercase();
    step.traps
        .iter()
        .find(|trap| match step.kind {
            Kind::Predict => squeeze(&trap.when).to_lowercase() == tidy,
            _ => trap.when.trim() == answer.trim(),
        })
        .map(|trap| trap.reply.clone())
}

fn house_rules(step: &Step, answer: &str) -> Option<Verdict> {
    if let Some(banned) = step.forbid.iter().find(|b| answer.contains(b.as_str())) {
        return Some(free(format!(
            "`{banned}` is locked in this room. How would you say it without that?"
        )));
    }
    let size = answer.chars().filter(|c| !c.is_whitespace()).count();
    match step.limit {
        Some(limit) if size > limit => Some(free(format!(
            "That is {size} symbols, and this room allows {limit}. What are you repeating?"
        ))),
        _ => None,
    }
}

fn compare(text: &str, got: &[Span], want: &[Span]) -> Option<String> {
    if got == want {
        return None;
    }
    if got.is_empty() {
        return Some("Nothing matched at all. Take one target and read your pattern against it, one symbol at a time. Where does it break?".into());
    }
    let cut = |span: &Span| &text[span.0..span.1];
    let near = |span: &Span| {
        let start = text[..span.0].rfind('\n').map_or(0, |at| at + 1);
        let end = text[span.1..]
            .find('\n')
            .map_or(text.len(), |at| span.1 + at);
        text[start..end].trim().replace('\n', " ")
    };
    if let Some(hit) = got.iter().find(|hit| !want.contains(hit)) {
        if hit.0 == hit.1 {
            return Some("Your pattern matched an empty spot, with no characters in it. Which part of it is happy with nothing?".into());
        }
        let Some(goal) = want.iter().find(|goal| hit.0 < goal.1 && goal.0 < hit.1) else {
            return Some(format!(
                "You also caught `{}` in the line `{}`. What do the real targets have that this one does not?",
                cut(hit),
                near(hit)
            ));
        };
        let size = |span: &Span| span.1 - span.0;
        return Some(if size(hit) > size(goal) {
            format!(
                "You took `{}`, but the target is only `{}`. Which part of your pattern was allowed to keep going?",
                cut(hit).replace('\n', " "),
                cut(goal)
            )
        } else {
            format!(
                "You took `{}`, but the target is `{}`. What made you stop early, or start late?",
                cut(hit),
                cut(goal)
            )
        });
    }
    want.iter().find(|goal| !got.contains(goal)).map(|goal| {
        format!(
            "You missed `{}`. Read your pattern against it slowly. Which symbol says no?",
            cut(goal)
        )
    })
}

fn judge_regex(step: &Step, answer: &str) -> Verdict {
    let page = full_text(step, false);
    let got = match pattern::spans(answer, &page) {
        Ok(got) => got,
        Err(why) => return free(format!("The engine cannot read that. It says: {why}")),
    };
    if let Some(verdict) = house_rules(step, answer) {
        return verdict;
    }
    if let Some(reply) = compare(&page, &got, &targets(step, &page)) {
        return wrong(trap(step, answer).unwrap_or(reply));
    }
    if !step.hidden.is_empty() {
        let page = full_text(step, true);
        let got = pattern::spans(answer, &page).unwrap_or_default();
        if let Some(reply) = compare(&page, &got, &targets(step, &page)) {
            let reply = trap(step, answer).unwrap_or(reply);
            return Verdict {
                reveal: true,
                ..wrong(format!(
                    "Perfect on the page you could see. So I added lines you had not seen. {reply}"
                ))
            };
        }
    }
    right(step)
}

fn judge_replace(step: &Step, answer: &str) -> Verdict {
    for revealed in [false, true] {
        let page = full_text(step, revealed);
        let got = match pattern::swap(answer, &page) {
            Ok(got) => got,
            Err(why) => return free(format!("I cannot run that: {why}.")),
        };
        if let Some(verdict) = house_rules(step, answer) {
            return verdict;
        }
        let want = pattern::swap(&step.solution, &page).unwrap_or_default();
        if got != want {
            let (mine, goal) = got
                .lines()
                .zip(want.lines())
                .find(|(a, b)| a != b)
                .unwrap_or(("", ""));
            let reply = trap(step, answer).unwrap_or_else(|| {
                format!("One line came out as `{mine}`, and it should be `{goal}`. Is the search wrong there, or the part you put back?")
            });
            return Verdict {
                reveal: revealed,
                ..wrong(if revealed {
                    format!("Right on the lines you saw. Here are some you did not. {reply}")
                } else {
                    reply
                })
            };
        }
    }
    right(step)
}

fn judge_code(step: &Step, answer: &str) -> Verdict {
    let Some(language) = step.lang else {
        return free("This step has no language.");
    };
    if let Some(verdict) = house_rules(step, answer) {
        return verdict;
    }
    let mut best: Option<Run> = None;
    for case in &step.tests {
        let run = lang::run(language, answer, &case.input);
        let given = if case.input.is_empty() {
            String::new()
        } else {
            format!("Given `{}`: ", case.input)
        };
        let problem = match &run.end {
            End::Broken(why) if run.steps == 0 => {
                return Verdict {
                    run: Some(run.clone()),
                    ..free(format!("It cannot even start: {why}."))
                };
            }
            End::Broken(why) => Some(format!("{given}it broke, because {why}.")),
            End::Endless => Some(format!(
                "{given}it never stops. What was supposed to change on every round, and does it?"
            )),
            End::Done if !lang::same_output(language, &run.out, &case.out) => {
                let said = if run.out.is_empty() {
                    "it said nothing".to_string()
                } else {
                    format!("it said `{}`", run.out.trim_end())
                };
                Some(if case.out.is_empty() {
                    format!("{given}{said}, but nothing should be left.")
                } else {
                    format!("{given}{said}, but I wanted `{}`.", case.out)
                })
            }
            End::Done => None,
        };
        if let Some(problem) = problem {
            let mut problem = problem;
            if let Some(first) = problem.get_mut(0..1) {
                first.make_ascii_uppercase();
            }
            let reply = trap(step, answer).unwrap_or_else(|| {
                format!(
                    "{problem} Press ctrl t and walk through it. Where does it first surprise you?"
                )
            });
            return Verdict {
                run: Some(run),
                ..wrong(reply)
            };
        }
        if best.as_ref().is_none_or(|old| run.steps > old.steps) {
            best = Some(run);
        }
    }
    Verdict {
        run: best,
        ..right(step)
    }
}

fn judge_predict(step: &Step, answer: &str) -> Verdict {
    let tidy = squeeze(answer).to_lowercase();
    if tidy.is_empty() {
        return free("Say something first. A wrong guess teaches more than no guess.");
    }
    if step
        .answers
        .iter()
        .any(|good| squeeze(good).to_lowercase() == tidy)
    {
        return Verdict {
            run: step
                .demo
                .as_ref()
                .map(|demo| lang::run(demo.lang, &demo.program, &demo.input)),
            ..right(step)
        };
    }
    wrong(trap(step, answer).unwrap_or_else(|| {
        "Not that. Go through it one small move at a time, and say each move out loud.".into()
    }))
}

pub fn judge(step: &Step, answer: &str) -> Verdict {
    if answer.trim().is_empty() && step.kind != Kind::Predict {
        return free("There is nothing here yet. Try something, even something silly.");
    }
    match step.kind {
        Kind::Regex => judge_regex(step, answer),
        Kind::Replace => judge_replace(step, answer),
        Kind::Code => judge_code(step, answer),
        Kind::Predict => judge_predict(step, answer),
        Kind::Ask | Kind::Define | Kind::Watch => right(step),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content;
    use std::collections::HashSet;

    #[test]
    fn every_step_can_be_solved_and_every_trap_is_wrong() {
        let mut trouble = Vec::new();
        for track in content::load() {
            for lesson in &track.lessons {
                for (at, step) in lesson.steps.iter().enumerate() {
                    let place = format!("{}/{}/{}", track.id, lesson.id, at + 1);
                    let mut check = |ok: bool, what: String| {
                        if !ok {
                            trouble.push(format!("{place}: {what}"));
                        }
                    };
                    match step.kind {
                        Kind::Ask => check(
                            step.options.iter().filter(|o| o.right).count() == 1
                                && step.options.len() > 1,
                            "needs exactly one right option".into(),
                        ),
                        Kind::Define => check(
                            !step.term.is_empty()
                                && !step.formal.is_empty()
                                && !step.plain.is_empty(),
                            "definition is not whole".into(),
                        ),
                        Kind::Watch => {
                            check(!step.say.is_empty(), "nothing to say".into());
                            if let Some(demo) = &step.demo {
                                let run = lang::run(demo.lang, &demo.program, &demo.input);
                                check(run.steps > 1, "nothing moves".into());
                                check(
                                    demo.loose || run.end == End::Done,
                                    format!("demo ends with {:?}", run.end),
                                );
                            } else if !step.command.is_empty() {
                                let out = pattern::swap(&step.command, &step.text);
                                check(
                                    out.as_ref().is_ok_and(|out| *out != step.text),
                                    format!("command gives {out:?}"),
                                );
                            } else {
                                let hits = pattern::spans(&step.pattern, &step.text);
                                check(
                                    hits.as_ref().is_ok_and(|hits| !hits.is_empty()),
                                    format!("pattern gives {hits:?}"),
                                );
                            }
                        }
                        Kind::Predict => {
                            check(!step.answers.is_empty(), "no answer".into());
                            if let Some(demo) = &step.demo
                                && !demo.loose
                            {
                                let run = lang::run(demo.lang, &demo.program, &demo.input);
                                check(
                                    step.answers.iter().any(|a| squeeze(a) == squeeze(&run.out)),
                                    format!("demo says {:?} {:?}", run.out, run.end),
                                );
                            }
                        }
                        _ => {
                            let verdict = judge(step, &step.solution);
                            check(verdict.right, format!("solution fails: {}", verdict.reply));
                            check(!step.hints.is_empty(), "no hints".into());
                            check(!step.task.is_empty(), "no task".into());
                        }
                    }
                    if step.kind == Kind::Regex {
                        let text = full_text(step, true);
                        check(!targets(step, &text).is_empty(), "no targets".into());
                    }
                    for trap in &step.traps {
                        let verdict = judge(step, &trap.when);
                        check(!verdict.right, format!("trap {:?} is right", trap.when));
                        check(
                            verdict.reply.contains(&trap.reply),
                            format!("trap {:?} never speaks: {}", trap.when, verdict.reply),
                        );
                    }
                }
            }
        }
        assert!(trouble.is_empty(), "\n{}", trouble.join("\n"));
    }

    #[test]
    fn every_lesson_shows_before_it_asks() {
        for track in content::load() {
            for lesson in &track.lessons {
                assert_eq!(lesson.steps[0].kind, Kind::Watch, "{}", lesson.id);
                assert!(!lesson.tools.is_empty(), "{}", lesson.id);
            }
        }
    }

    #[test]
    fn every_patient_can_be_saved() {
        let mut seen = HashSet::new();
        let mut trouble = Vec::new();
        for patient in content::patients() {
            let step = &patient.step;
            assert!(seen.insert(patient.id.clone()), "{} twice", patient.id);
            assert!((1..=3).contains(&patient.level) && patient.world < 6);
            assert_eq!(step.hints.len(), 2, "{}", patient.id);
            let verdict = judge(step, &step.solution);
            if !verdict.right {
                trouble.push(format!("{}: {}", patient.id, verdict.reply));
            }
            if step.kind == Kind::Regex {
                let seen = targets(step, &full_text(step, false));
                let all = targets(step, &full_text(step, true));
                assert!(!seen.is_empty() && all.len() > seen.len(), "{}", patient.id);
            }
        }
        assert!(trouble.is_empty(), "\n{}", trouble.join("\n"));
    }

    #[test]
    fn names_are_unique() {
        let mut ids = HashSet::new();
        let mut terms = HashSet::new();
        for track in content::load() {
            for lesson in &track.lessons {
                assert!(ids.insert(format!("{}/{}", track.id, lesson.id)));
                for step in lesson.steps.iter().filter(|s| s.kind == Kind::Define) {
                    assert!(terms.insert(step.term.clone()), "{} twice", step.term);
                }
            }
        }
    }

    #[test]
    #[ignore]
    fn print_targets() {
        for track in content::load() {
            for lesson in &track.lessons {
                for (at, step) in lesson.steps.iter().enumerate() {
                    if step.kind == Kind::Regex {
                        let text = full_text(step, true);
                        let hits: Vec<&str> = targets(step, &text)
                            .iter()
                            .map(|s| &text[s.0..s.1])
                            .collect();
                        println!("{} {} `{}` {:?}", lesson.id, at + 1, step.solution, hits);
                    }
                }
            }
        }
    }
}
