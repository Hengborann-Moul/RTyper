use std::path::{Path, PathBuf};

use anyhow::Context;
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

/// Checked before the alternate screen is entered, so an unreadable or empty
/// file fails with a plain message instead of flashing an empty TUI first.
pub fn ensure_readable(path: &Path) -> anyhow::Result<()> {
    let text = read(path)?;
    if text.trim().is_empty() {
        anyhow::bail!("{} has no text to type", path.display());
    }
    Ok(())
}

fn read(path: &Path) -> anyhow::Result<String> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("could not read {}", path.display()))?;
    Ok(text.replace("\r\n", "\n").replace('\t', "    "))
}

impl TextSource for FileSource {
    fn generate(&self, _rng: &mut impl Rng, _target_len: usize) -> anyhow::Result<String> {
        read(&self.path)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    #[test]
    fn a_missing_file_names_the_path_it_could_not_read() {
        let error = ensure_readable(Path::new("no_such_file.txt")).expect_err("file is missing");
        assert!(
            format!("{error:#}").contains("no_such_file.txt"),
            "{error:#}"
        );
    }

    #[test]
    fn a_whitespace_only_file_is_rejected() {
        let mut file = tempfile::NamedTempFile::new().expect("temp file");
        write!(file, "   \n\t\n  ").expect("write");
        let error = ensure_readable(file.path()).expect_err("file has no typeable text");
        assert!(error.to_string().contains("no text to type"), "{error}");
    }

    #[test]
    fn tabs_and_crlf_are_normalized() {
        let mut file = tempfile::NamedTempFile::new().expect("temp file");
        write!(file, "a\tb\r\nc").expect("write");
        let text = FileSource::new(file.path())
            .generate(&mut rand::rng(), 0)
            .expect("readable");
        assert_eq!(text, "a    b\nc");
    }
}
