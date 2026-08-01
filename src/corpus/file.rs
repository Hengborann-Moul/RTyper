use std::path::{Path, PathBuf};

use rand::Rng;

use super::TextSource;

pub struct FileSource {
    path: PathBuf,
}

impl FileSource {
    pub fn new(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
        }
    }
}

impl TextSource for FileSource {
    fn generate(&self, _rng: &mut impl Rng, _target_len: usize) -> anyhow::Result<String> {
        let text = std::fs::read_to_string(&self.path)?;
        Ok(text.replace("\r\n", "\n").replace('\t', "    "))
    }
}
