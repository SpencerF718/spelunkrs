use jieba_rs::Jieba;
use std::collections::HashMap;

/// A Chinese word tokenizer backed by `jieba-rs`.
///
/// Strips whitespace, punctuation, and non-Chinese text, returning only valid Chinese words
/// along with a select few loanwords.
///
/// # Examples
///
/// ```
/// use spelunkrs::Tokenizer;
/// use std::collections::HashMap;
///
/// let tokenizer = Tokenizer::new();
/// let words = tokenizer.tokenize("我们来测试一下");
/// let expected = HashMap::from([
///     ("我们".to_string(), 1),
///     ("来".to_string(), 1),
///     ("测试".to_string(), 1),
///     ("一下".to_string(), 1),
/// ]);
/// assert_eq!(words, expected);
/// ```
pub struct Tokenizer {
    jieba: Jieba,
}

impl Tokenizer {
    /// Creates a new 'Tokenizer' and initializes the jieba dictionary.
    pub fn new() -> Self {
        Self {
            jieba: Jieba::new(),
        }
    }

    /// Tokenizes Chinese text and returns a map of unique Chinese words
    /// and their occurrence counts.
    ///
    /// Non-Chinese characters, punctuation, and whitespace are excluded.
    ///
    /// # Examples
    ///
    /// ```
    /// use spelunkrs::Tokenizer;
    /// use std::collections::HashMap;
    ///
    /// let tokenizer = Tokenizer::new();
    /// let words = tokenizer.tokenize("我们来测试一下");
    /// let expected = HashMap::from([
    ///     ("我们".to_string(), 1),
    ///     ("来".to_string(), 1),
    ///     ("测试".to_string(), 1),
    ///     ("一下".to_string(), 1),
    /// ]);
    /// assert_eq!(words, expected);
    /// ```
    pub fn tokenize(&self, sentence: &str) -> HashMap<String, usize> {
        if !sentence.chars().any(is_chinese) {
            return HashMap::new();
        }

        self.jieba
            .cut(sentence, false)
            .into_iter()
            .map(|token| token.word)
            .filter(|word| word.chars().any(is_chinese))
            .fold(HashMap::new(), |mut map, word| {
                match map.get_mut(word) {
                    Some(count) => {
                        *count += 1;
                    }
                    None => {
                        map.insert(word.to_string(), 1);
                    }
                }
                map
            })
    }
}

impl Default for Tokenizer {
    fn default() -> Self {
        Self::new()
    }
}

/// Returns `true` if the char is a supported Chinese character.
///
/// Supports ideographic zero and all Unicode CJK Unified Ideographs
/// blocks (the primary block and Extensions A through J), excluding CJK
/// Compatibility Ideographs. All whitespace, punctuation, and non-CJK
/// characters return `false`.
fn is_chinese(character: char) -> bool {
    if character < '\u{3007}' {
        return false;
    }

    // CJK Unified Ideographs
    if matches!(character, '\u{4E00}'..='\u{9FFF}') {
        return true;
    }

    matches!(
        character,
        '\u{3007}'                      // Ideographic Number Zero
            | '\u{3400}'..='\u{4DBF}'   // CJK Unified Ideographs Extension A
            | '\u{20000}'..='\u{2A6DF}' //                                  B
            | '\u{2A700}'..='\u{2B73F}' //                                  C
            | '\u{2B740}'..='\u{2B81F}' //                                  D
            | '\u{2B820}'..='\u{2CEAF}' //                                  E
            | '\u{2CEB0}'..='\u{2EBEF}' //                                  F
            | '\u{2EBF0}'..='\u{2EE5F}' //                                  I
            | '\u{30000}'..='\u{3134F}' //                                  G
            | '\u{31350}'..='\u{323AF}' //                                  H
            | '\u{323B0}'..='\u{3347F}' //                                  J
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_chinese_accepts_supported_cjk_ranges_and_ideographic_zero() {
        assert!(is_chinese('我'));
        assert!(is_chinese('\u{3007}'));
        assert!(is_chinese('\u{3400}'));
        assert!(is_chinese('\u{4DBF}'));
        assert!(is_chinese('\u{4E00}'));
        assert!(is_chinese('\u{9FFF}'));
        assert!(is_chinese('\u{20000}'));
        assert!(is_chinese('\u{2A6DF}'));
        assert!(is_chinese('\u{2A700}'));
        assert!(is_chinese('\u{2B73F}'));
        assert!(is_chinese('\u{2B740}'));
        assert!(is_chinese('\u{2B81F}'));
        assert!(is_chinese('\u{2B820}'));
        assert!(is_chinese('\u{2CEAF}'));
        assert!(is_chinese('\u{2CEB0}'));
        assert!(is_chinese('\u{2EBEF}'));
        assert!(is_chinese('\u{2EBF0}'));
        assert!(is_chinese('\u{2EE5F}'));
        assert!(is_chinese('\u{30000}'));
        assert!(is_chinese('\u{3134F}'));
        assert!(is_chinese('\u{31350}'));
        assert!(is_chinese('\u{323AF}'));
        assert!(is_chinese('\u{323B0}'));
        assert!(is_chinese('\u{3347F}'));
    }

    #[test]
    fn is_chinese_rejects_gaps_compatibility_blocks_and_non_cjk() {
        assert!(!is_chinese('0'));
        assert!(!is_chinese('A'));
        assert!(!is_chinese('.'));
        assert!(!is_chinese('\n'));
        assert!(!is_chinese('\u{3006}'));
        assert!(!is_chinese('\u{3008}'));
        assert!(!is_chinese('\u{33FF}'));
        assert!(!is_chinese('\u{4DC0}'));
        assert!(!is_chinese('\u{4DFF}'));
        assert!(!is_chinese('\u{A000}'));
        assert!(!is_chinese('\u{F900}'));
        assert!(!is_chinese('\u{FAFF}'));
        assert!(!is_chinese('\u{1FFFF}'));
        assert!(!is_chinese('\u{2A6E0}'));
        assert!(!is_chinese('\u{2A6FF}'));
        assert!(!is_chinese('\u{2EE60}'));
        assert!(!is_chinese('\u{2F800}'));
        assert!(!is_chinese('\u{2FA1F}'));
        assert!(!is_chinese('\u{2FFFF}'));
        assert!(!is_chinese('\u{33480}'));
    }

    #[test]
    fn tokenize_preserves_extended_cjk_ideographs() {
        let tokenizer = crate::test_tokenizer();

        let ext_b = tokenizer.tokenize("\u{20000}");
        let expected_ext_b = HashMap::from([("\u{20000}".to_string(), 1)]);
        assert_eq!(ext_b, expected_ext_b);

        let ext_j = tokenizer.tokenize("\u{323B0}");
        let expected_ext_j = HashMap::from([("\u{323B0}".to_string(), 1)]);
        assert_eq!(ext_j, expected_ext_j);
    }

    #[test]
    fn tokenize_ignores_cjk_compatibility_ideographs() {
        let tokenizer = crate::test_tokenizer();
        let result = tokenizer.tokenize("\u{F900}\u{2F800}");
        assert!(result.is_empty());
    }

    #[test]
    fn default_creates_tokenizer_that_segments_chinese_words() {
        let tokenizer = Tokenizer::default();
        let result = tokenizer.tokenize("测试");

        assert_eq!(result, HashMap::from([("测试".to_string(), 1)]));
    }

    #[test]
    fn tokenize_segments_chinese_words() {
        let sentence = "我们来测试一下这个系统";
        let expected: HashMap<String, usize> = HashMap::from([
            ("我们".to_string(), 1),
            ("来".to_string(), 1),
            ("测试".to_string(), 1),
            ("一下".to_string(), 1),
            ("这个".to_string(), 1),
            ("系统".to_string(), 1),
        ]);
        let tokenizer = crate::test_tokenizer();
        let result = tokenizer.tokenize(sentence);
        assert_eq!(result, expected);
    }

    #[test]
    fn tokenize_ignores_punctuation() {
        let sentence = "我们来测试一下这个系统，好吗？";
        let expected: HashMap<String, usize> = HashMap::from([
            ("我们".to_string(), 1),
            ("来".to_string(), 1),
            ("测试".to_string(), 1),
            ("一下".to_string(), 1),
            ("这个".to_string(), 1),
            ("系统".to_string(), 1),
            ("好".to_string(), 1),
            ("吗".to_string(), 1),
        ]);
        let tokenizer = crate::test_tokenizer();
        let result = tokenizer.tokenize(sentence);
        assert_eq!(result, expected);
    }

    #[test]
    fn tokenize_ignores_markdown_markers() {
        let sentence = "# 汉字 \n **第一**";
        let expected: HashMap<String, usize> =
            HashMap::from([("汉字".to_string(), 1), ("第一".to_string(), 1)]);
        let tokenizer = crate::test_tokenizer();
        let result = tokenizer.tokenize(sentence);
        assert_eq!(result, expected);
    }

    #[test]
    fn tokenize_returns_no_words_when_input_is_empty() {
        let sentence = "";
        let tokenizer = crate::test_tokenizer();
        let result = tokenizer.tokenize(sentence);
        assert!(result.is_empty());
    }

    #[test]
    fn tokenize_ignores_english_words_when_mixed_with_chinese() {
        let sentence = "你好，我叫 Tim";
        let expected: HashMap<String, usize> = HashMap::from([
            ("你好".to_string(), 1),
            ("我".to_string(), 1),
            ("叫".to_string(), 1),
        ]);
        let tokenizer = crate::test_tokenizer();
        let result = tokenizer.tokenize(sentence);
        assert_eq!(result, expected);
    }

    #[test]
    fn tokenize_returns_no_words_when_input_is_whitespace() {
        let sentence = "   \n\t   ";
        let tokenizer = crate::test_tokenizer();
        let result = tokenizer.tokenize(sentence);
        assert!(result.is_empty());
    }

    #[test]
    fn tokenize_counts_repeated_words() {
        let sentence = "你好你好你好";
        let expected: HashMap<String, usize> = HashMap::from([("你好".to_string(), 3)]);
        let tokenizer = crate::test_tokenizer();
        let result = tokenizer.tokenize(sentence);
        assert_eq!(result, expected);
    }

    #[test]
    fn tokenize_preserves_loanwords_containing_latin_letters() {
        let sentence = "我们穿T恤去唱歌，这次AA制";
        let expected: HashMap<String, usize> = HashMap::from([
            ("我们".to_string(), 1),
            ("穿".to_string(), 1),
            ("T恤".to_string(), 1),
            ("去".to_string(), 1),
            ("唱歌".to_string(), 1),
            ("这次".to_string(), 1),
            ("AA制".to_string(), 1),
        ]);
        let tokenizer = crate::test_tokenizer();
        let result = tokenizer.tokenize(sentence);
        assert_eq!(result, expected);
    }

    #[test]
    fn tokenize_ignores_arabic_numerals() {
        let sentence = "2026年";
        let expected: HashMap<String, usize> = HashMap::from([("年".to_string(), 1)]);
        let tokenizer = crate::test_tokenizer();
        let result = tokenizer.tokenize(sentence);
        assert_eq!(result, expected);
    }

    #[test]
    fn tokenize_returns_one_word_when_input_is_a_single_chinese_character() {
        let sentence = "王";
        let expected: HashMap<String, usize> = HashMap::from([("王".to_string(), 1)]);
        let tokenizer = crate::test_tokenizer();
        let result = tokenizer.tokenize(sentence);
        assert_eq!(result, expected);
    }
}
