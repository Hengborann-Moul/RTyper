use rand::{Rng, RngExt};
use serde::Deserialize;

use super::TextSource;

#[derive(Debug, Deserialize)]
struct Snippet {
    language: String,
    label: String,
    body: String,
}

const SNIPPETS: &[&str] = &[
    include_str!("../../assets/code/rust.toml"),
    include_str!("../../assets/code/python.toml"),
    include_str!("../../assets/code/javascript.toml"),
    include_str!("../../assets/code/go.toml"),
    include_str!("../../assets/code/sql.toml"),
];

pub struct CodeSource {
    language: String,
}

impl CodeSource {
    pub fn new(language: &str) -> Self {
        Self {
            language: language.to_ascii_lowercase(),
        }
    }

    /// Picks a snippet and returns its normalized body with the snippet's own
    /// label, which is what gets recorded as the session's corpus.
    pub fn generate_labelled(&self, rng: &mut impl Rng) -> anyhow::Result<(String, String)> {
        let snippets: Vec<Snippet> = SNIPPETS
            .iter()
            .filter_map(|raw| toml::from_str(raw).ok())
            .filter(|snippet: &Snippet| snippet.language == self.language)
            .collect();
        if snippets.is_empty() {
            anyhow::bail!("no embedded {} snippet found", self.language);
        }
        let snippet = &snippets[rng.random_range(0..snippets.len())];
        Ok((normalize_code(&snippet.body), snippet.label.clone()))
    }
}

impl TextSource for CodeSource {
    fn generate(&self, rng: &mut impl Rng, _target_len: usize) -> anyhow::Result<String> {
        self.generate_labelled(rng).map(|(text, _)| text)
    }
}

fn normalize_code(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\t', "    ")
}
