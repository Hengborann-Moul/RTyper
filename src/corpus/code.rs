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

/// Languages with at least one embedded snippet, sorted so help and error text
/// list them in a stable order.
pub fn available_languages() -> Vec<String> {
    let mut languages: Vec<String> = SNIPPETS
        .iter()
        .filter_map(|raw| toml::from_str::<Snippet>(raw).ok())
        .map(|snippet| snippet.language.to_ascii_lowercase())
        .collect();
    languages.sort();
    languages.dedup();
    languages
}

/// Checked before the alternate screen is entered, so an unknown language fails
/// with a plain message instead of flashing an empty TUI first.
pub fn ensure_available(language: &str) -> anyhow::Result<()> {
    let language = language.to_ascii_lowercase();
    let available = available_languages();
    if available.contains(&language) {
        return Ok(());
    }
    anyhow::bail!(
        "no embedded {language} snippet found (available: {})",
        available.join(", ")
    )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_embedded_snippet_parses() {
        for raw in SNIPPETS {
            toml::from_str::<Snippet>(raw).expect("embedded snippet should be valid TOML");
        }
        assert_eq!(available_languages().len(), SNIPPETS.len());
    }

    #[test]
    fn the_advertised_languages_are_all_accepted() {
        for language in available_languages() {
            ensure_available(&language).expect("advertised language should be available");
            ensure_available(&language.to_ascii_uppercase())
                .expect("language matching should ignore case");
        }
    }

    #[test]
    fn an_unknown_language_is_rejected_and_lists_the_alternatives() {
        let error = ensure_available("cobol").expect_err("cobol is not embedded");
        let message = error.to_string();
        assert!(message.contains("cobol"), "{message}");
        for language in available_languages() {
            assert!(
                message.contains(&language),
                "{message} should list {language}"
            );
        }
    }
}
