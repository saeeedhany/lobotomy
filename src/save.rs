use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::{env, fs, io};

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Save {
    pub done: BTreeMap<String, u8>,
    #[serde(default)]
    pub saved: BTreeMap<String, usize>,
    #[serde(default)]
    pub theme: String,
    #[serde(skip)]
    path: Option<PathBuf>,
}

fn place() -> Option<PathBuf> {
    let base = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))?;
    Some(base.join("lobotomy/progress.json"))
}

impl Save {
    pub fn load() -> io::Result<Self> {
        let path = place();
        let mut save = match path.as_ref().map(fs::read_to_string) {
            Some(Ok(body)) => serde_json::from_str(&body).map_err(io::Error::other)?,
            Some(Err(error)) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => Save::default(),
        };
        save.path = path;
        Ok(save)
    }

    pub fn finish(&mut self, key: String, cells: u8) -> io::Result<()> {
        let best = self.done.entry(key).or_insert(0);
        *best = cells.max(*best);
        self.write()
    }

    pub fn rescue(&mut self, id: &str, size: usize) -> io::Result<()> {
        let best = self.saved.entry(id.to_string()).or_insert(size);
        *best = size.min(*best);
        self.write()
    }

    pub fn write(&self) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let draft = path.with_extension("tmp");
        fs::write(&draft, serde_json::to_string_pretty(self)?)?;
        fs::rename(draft, path)
    }
}
