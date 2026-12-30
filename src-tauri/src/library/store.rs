use super::Library;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub struct Store {
    pub home: PathBuf,
}

impl Store {
    pub fn open(home: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(home.join("files"))?;
        Ok(Self { home })
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.home.join("files").join(name)
    }

    pub fn load(&self) -> Library {
        ["library.json", "library.previous.json"]
            .iter()
            .find_map(|name| read(&self.home.join(name)))
            .unwrap_or_default()
    }

    pub fn save(&self, library: &Library) -> io::Result<()> {
        let (current, draft) = (self.home.join("library.json"), self.home.join("library.draft.json"));
        let file = fs::File::create(&draft)?;
        serde_json::to_writer_pretty(&file, library)?;
        file.sync_all()?;
        if read(&current).is_some() {
            fs::copy(&current, self.home.join("library.previous.json"))?;
        }
        fs::rename(draft, current)
    }
}

fn read(path: &Path) -> Option<Library> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}
