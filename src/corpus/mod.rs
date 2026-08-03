mod code;
mod file;
mod words;

use std::path::Path;

use anyhow::Result;
use rand::Rng;

pub trait TextSource {
    fn generate(&self, rng: &mut impl Rng, target_len: usize) -> Result<String>;
}

pub fn words(rng: &mut impl Rng, count: usize) -> String {
    words::WordSource::new().generate_words(rng, count)
}

/// Returns the snippet text alongside its label, so the session is recorded
/// against the snippet it actually used rather than just the language.
pub fn code(rng: &mut impl Rng, language: &str) -> Result<(String, String)> {
    code::CodeSource::new(language).generate_labelled(rng)
}

/// Fails fast on an unknown `--code` language, before the terminal is taken over.
pub fn ensure_code_language(language: &str) -> Result<()> {
    code::ensure_available(language)
}

/// Fails fast on an unreadable or empty `--file`, before the terminal is taken over.
pub fn ensure_file_readable(path: &Path) -> Result<()> {
    file::ensure_readable(path)
}

pub fn file(path: &Path) -> Result<String> {
    file::FileSource::new(path).generate(&mut rand::rng(), 0)
}

pub fn zen(rng: &mut impl Rng) -> String {
    words::WordSource::new().generate_words(rng, 450)
}
