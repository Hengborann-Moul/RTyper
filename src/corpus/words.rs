use rand::{Rng, RngExt};

use super::TextSource;

const WORDS_1K: &str = include_str!("../../assets/words/english_1k.txt");
const WORDS_5K: &str = include_str!("../../assets/words/english_5k.txt");

pub struct WordSource {
    words: Vec<&'static str>,
}

impl WordSource {
    pub fn new() -> Self {
        let words = WORDS_1K.split_whitespace().collect();
        Self { words }
    }

    #[allow(dead_code)]
    pub fn extended() -> Self {
        Self {
            words: WORDS_5K.split_whitespace().collect(),
        }
    }
}

impl WordSource {
    /// Emits exactly `count` space-separated words. Callers ask for words, not
    /// bytes — the previous byte-budget loop made `--words 50` produce roughly
    /// 58, drifting with average word length.
    pub fn generate_words(&self, rng: &mut impl Rng, count: usize) -> String {
        let mut output = String::with_capacity(count * 6);
        for index in 0..count {
            if index > 0 {
                output.push(' ');
            }
            let pick = rng.random_range(0..self.words.len());
            output.push_str(self.words[pick]);
        }
        output
    }
}

impl TextSource for WordSource {
    /// `target_len` is a word count for this source.
    fn generate(&self, rng: &mut impl Rng, target_len: usize) -> anyhow::Result<String> {
        Ok(self.generate_words(rng, target_len.max(1)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_exactly_the_requested_word_count() {
        let source = WordSource::new();
        let mut rng = rand::rng();
        for count in [1, 10, 50, 400] {
            let text = source.generate_words(&mut rng, count);
            assert_eq!(text.split_whitespace().count(), count);
            assert!(!text.starts_with(' ') && !text.ends_with(' '));
        }
    }

    #[test]
    fn generates_nothing_for_zero_words() {
        let source = WordSource::new();
        assert!(source.generate_words(&mut rand::rng(), 0).is_empty());
    }
}
