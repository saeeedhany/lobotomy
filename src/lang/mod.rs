mod befunge;
mod brainfuck;
mod machine;
mod markov;
mod ski;

use crate::content::Lang;

pub const MAX_FRAMES: usize = 3000;
pub const MAX_STEPS: usize = 2_000_000;

#[derive(Clone, Debug, Default)]
pub struct Shot {
    pub at: Option<usize>,
    pub x: usize,
    pub y: usize,
    pub ptr: usize,
    pub cells: Vec<u8>,
    pub stack: Vec<i64>,
    pub states: Vec<String>,
    pub text: String,
    pub out: String,
    pub quoting: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    Done,
    Endless,
    Broken(String),
}

#[derive(Clone, Debug)]
pub struct Run {
    pub lang: Lang,
    pub program: String,
    pub input: String,
    pub shots: Vec<Shot>,
    pub out: String,
    pub end: End,
    pub steps: usize,
}

pub fn ski_actor(text: &str) -> Option<char> {
    ski::actor(text)
}

pub fn run(lang: Lang, program: &str, input: &str) -> Run {
    let mut run = Run {
        lang,
        program: program.to_string(),
        input: input.to_string(),
        shots: Vec::new(),
        out: String::new(),
        end: End::Done,
        steps: 0,
    };
    match lang {
        Lang::Machine => machine::run(&mut run),
        Lang::Markov => markov::run(&mut run),
        Lang::Brainfuck => brainfuck::run(&mut run),
        Lang::Befunge => befunge::run(&mut run),
        Lang::Ski => ski::run(&mut run),
    }
    run
}

pub fn same_output(lang: Lang, got: &str, want: &str) -> bool {
    if lang == Lang::Ski {
        return ski::tidy(got) == ski::tidy(want);
    }
    got.trim_end() == want.trim_end()
}

impl Run {
    fn shoot(&mut self, make: impl FnOnce() -> Shot) {
        if self.shots.len() < MAX_FRAMES {
            self.shots.push(make());
        }
    }
}

impl Lang {
    pub const ALL: [Lang; 5] = [
        Lang::Machine,
        Lang::Markov,
        Lang::Brainfuck,
        Lang::Befunge,
        Lang::Ski,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Lang::Machine => "state machine",
            Lang::Markov => "rewriting",
            Lang::Brainfuck => "brainfuck",
            Lang::Befunge => "befunge",
            Lang::Ski => "combinators",
        }
    }

    pub fn cheat(self) -> &'static str {
        match self {
            Lang::Machine => "start S   accept S T   from symbol to   (. is any symbol)",
            Lang::Markov => {
                "a -> b  replace   a => b  replace and stop   first rule that fits wins"
            }
            Lang::Brainfuck => "> <  move   + -  change   . out   , in   [ ]  loop while not zero",
            Lang::Befunge => {
                "> < ^ v  turn   _ |  branch   : copy   \\ swap   $ drop   . number   , letter   @ end"
            }
            Lang::Ski => "I x = x   K x y = x   S x y z = x z (y z)",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out(lang: Lang, program: &str, input: &str) -> String {
        run(lang, program, input).out
    }

    #[test]
    fn brainfuck_multiplies_and_echoes() {
        assert_eq!(out(Lang::Brainfuck, "++++++++[>++++++++<-]>+.", ""), "A");
        assert_eq!(out(Lang::Brainfuck, ",[.,]", "hey"), "hey");
    }

    #[test]
    fn brainfuck_reports_trouble() {
        assert!(matches!(run(Lang::Brainfuck, "[", "").end, End::Broken(_)));
        assert!(matches!(run(Lang::Brainfuck, "]", "").end, End::Broken(_)));
        assert!(matches!(run(Lang::Brainfuck, "<", "").end, End::Broken(_)));
        assert_eq!(run(Lang::Brainfuck, "+[]", "").end, End::Endless);
    }

    #[test]
    fn markov_turns_binary_into_bars() {
        let rules = "|0 -> 0||\n1 -> 0|\n0 -> ";
        assert_eq!(out(Lang::Markov, rules, "101"), "|||||");
    }

    #[test]
    fn markov_stops_on_final_rule() {
        assert_eq!(out(Lang::Markov, "a => b", "aa"), "ba");
        assert_eq!(run(Lang::Markov, "a -> aa", "a").end, End::Endless);
    }

    #[test]
    fn machine_follows_many_states() {
        let ends_in_ab = "start s\naccept t\ns . s\ns a m\nm b t";
        assert_eq!(out(Lang::Machine, ends_in_ab, "aab"), "yes");
        assert_eq!(out(Lang::Machine, ends_in_ab, "aba"), "no");
    }

    #[test]
    fn befunge_walks_and_wraps() {
        assert_eq!(out(Lang::Befunge, "34+.@", ""), "7 ");
        assert_eq!(out(Lang::Befunge, "<@.5", ""), "5 ");
        assert_eq!(out(Lang::Befunge, "\"ih\",,@", ""), "hi");
    }

    #[test]
    fn ski_reduces() {
        assert_eq!(out(Lang::Ski, "S K K", "x"), "x");
        assert_eq!(out(Lang::Ski, "S (K (S I)) K", "x y"), "y x");
        assert_eq!(run(Lang::Ski, "S I I (S I I)", "").end, End::Endless);
        assert!(matches!(run(Lang::Ski, "(S", "").end, End::Broken(_)));
    }
}
