use serde::Deserialize;

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Ask,
    Predict,
    Regex,
    Replace,
    Code,
    Define,
    Watch,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Machine,
    Markov,
    Brainfuck,
    Befunge,
    Ski,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub text: String,
    pub reply: String,
    #[serde(default)]
    pub right: bool,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Trap {
    pub when: String,
    pub reply: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Case {
    #[serde(rename = "in", default)]
    pub input: String,
    pub out: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Demo {
    pub lang: Lang,
    pub program: String,
    #[serde(default)]
    pub input: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub loose: bool,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    pub sign: String,
    pub means: String,
    #[serde(default)]
    pub eg: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub kind: Kind,
    #[serde(default)]
    pub task: String,
    #[serde(default)]
    pub pattern: String,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub say: String,
    #[serde(default)]
    pub show: String,
    #[serde(default)]
    pub options: Vec<Choice>,
    #[serde(default)]
    pub answers: Vec<String>,
    #[serde(default)]
    pub traps: Vec<Trap>,
    #[serde(default)]
    pub hints: Vec<String>,
    #[serde(default)]
    pub after: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub hidden: String,
    #[serde(default)]
    pub solution: String,
    #[serde(default)]
    pub starter: String,
    #[serde(default)]
    pub forbid: Vec<String>,
    pub limit: Option<usize>,
    pub lang: Option<Lang>,
    #[serde(default)]
    pub tests: Vec<Case>,
    pub demo: Option<Demo>,
    #[serde(default)]
    pub term: String,
    #[serde(default)]
    pub formal: String,
    #[serde(default)]
    pub plain: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub id: String,
    pub title: String,
    pub question: String,
    pub outro: String,
    pub tools: Vec<Tool>,
    #[serde(rename = "step")]
    pub steps: Vec<Step>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Track {
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub about: String,
    #[serde(rename = "lesson")]
    pub lessons: Vec<Lesson>,
}

const FILES: [(&str, &str); 6] = [
    ("regex", include_str!("../content/regex.toml")),
    ("machines", include_str!("../content/machines.toml")),
    ("rewriting", include_str!("../content/rewriting.toml")),
    ("brainfuck", include_str!("../content/brainfuck.toml")),
    ("befunge", include_str!("../content/befunge.toml")),
    ("combinators", include_str!("../content/combinators.toml")),
];

pub fn load() -> Vec<Track> {
    FILES
        .iter()
        .map(|(name, body)| match toml::from_str(body) {
            Ok(track) => track,
            Err(error) => panic!("content/{name}.toml: {error}"),
        })
        .collect()
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Patient {
    pub id: String,
    pub title: String,
    pub world: usize,
    pub level: usize,
    pub step: Step,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ward {
    patient: Vec<Patient>,
}

pub fn patients() -> Vec<Patient> {
    match toml::from_str::<Ward>(include_str!("../content/ward.toml")) {
        Ok(ward) => ward.patient,
        Err(error) => panic!("content/ward.toml: {error}"),
    }
}
