use std::collections::HashMap;

/// Summary of comparing target words against known vocabulary.
///
/// # Examples
///
/// ```
/// use spelunkrs::comparison::ComparisonSummary;
/// use std::collections::HashMap;
///
/// let known = HashMap::from([("你好".to_string(), 10)]);
/// let target = HashMap::from([("你好".to_string(), 2), ("世界".to_string(), 3)]);
/// let summary = ComparisonSummary::new(&known, &target);
///
/// assert_eq!(summary.coverage(), 0.5);
/// assert_eq!(summary.unknown_words(), &[("世界".to_string(), 3)]);
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct ComparisonSummary {
    known_unique_count: usize,
    target_unique_count: usize,
    unknown_words: Vec<(String, usize)>,
}

impl ComparisonSummary {
    /// Compares `target` against `known` and builds a summary.
    pub fn new(known: &HashMap<String, usize>, target: &HashMap<String, usize>) -> Self {
        Self {
            known_unique_count: known.len(),
            target_unique_count: target.len(),
            unknown_words: target_specific_words(known, target),
        }
    }

    /// Unique word count in the known vocabulary.
    pub fn known_unique_count(&self) -> usize {
        self.known_unique_count
    }

    /// Unique word count in the target.
    pub fn target_unique_count(&self) -> usize {
        self.target_unique_count
    }

    /// Unknown words from `target`, sorted by descending count then word.
    pub fn unknown_words(&self) -> &[(String, usize)] {
        &self.unknown_words
    }

    /// Fraction of unique target words already known (`0.0..=1.0`, or `0.0` if target is empty).
    pub fn coverage(&self) -> f64 {
        if self.target_unique_count == 0 {
            return 0.0;
        }

        let known_in_target = self.target_unique_count - self.unknown_words.len();
        known_in_target as f64 / self.target_unique_count as f64
    }
}

/// Returns words from `target` that are absent from the selected `known` corpus.
///
/// Each result contains an owned word and its occurrence count from `target`.
/// Results are ordered by descending target count, with ascending word order
/// used to break ties.
///
/// # Examples
///
/// ```
/// use spelunkrs::comparison::target_specific_words;
/// use std::collections::HashMap;
///
/// let known = HashMap::from([
///     ("你好".to_string(), 10),
/// ]);
/// let target = HashMap::from([
///     ("你好".to_string(), 2),
///     ("世界".to_string(), 3),
/// ]);
///
/// let result = target_specific_words(&known, &target);
///
/// assert_eq!(result, vec![("世界".to_string(), 3)]);
/// ```
pub fn target_specific_words(
    known: &HashMap<String, usize>,
    target: &HashMap<String, usize>,
) -> Vec<(String, usize)> {
    let mut words: Vec<(String, usize)> = target
        .iter()
        .filter(|&(word, _count)| !known.contains_key(word))
        .map(|(word, count)| (word.clone(), *count))
        .collect();

    words.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_specific_words_returns_empty_when_both_maps_are_empty() {
        let known: HashMap<String, usize> = HashMap::new();
        let target: HashMap<String, usize> = HashMap::new();

        let result = target_specific_words(&known, &target);

        assert!(result.is_empty());
    }

    #[test]
    fn target_specific_words_returns_empty_when_target_is_empty() {
        let known: HashMap<String, usize> =
            HashMap::from([("你好".to_string(), 3), ("世界".to_string(), 1)]);
        let target: HashMap<String, usize> = HashMap::new();

        let result = target_specific_words(&known, &target);

        assert!(result.is_empty());
    }

    #[test]
    fn target_specific_words_returns_target_word_with_its_count_when_known_is_empty() {
        let known: HashMap<String, usize> = HashMap::new();
        let target: HashMap<String, usize> = HashMap::from([("你好".to_string(), 3)]);

        let expected = vec![("你好".to_string(), 3)];
        let result = target_specific_words(&known, &target);

        assert_eq!(result, expected);
    }

    #[test]
    fn target_specific_words_returns_empty_when_all_target_words_are_known() {
        let known: HashMap<String, usize> = HashMap::from([("你好".to_string(), 99)]);
        let target: HashMap<String, usize> = HashMap::from([("你好".to_string(), 3)]);

        let result = target_specific_words(&known, &target);

        assert!(result.is_empty());
    }

    #[test]
    fn target_specific_words_returns_unknown_words_with_target_counts_when_some_words_are_known() {
        let known: HashMap<String, usize> = HashMap::from([("你好".to_string(), 99)]);
        let target: HashMap<String, usize> =
            HashMap::from([("你好".to_string(), 3), ("世界".to_string(), 1)]);

        let expected = vec![("世界".to_string(), 1)];
        let result = target_specific_words(&known, &target);

        assert_eq!(result, expected);
    }

    #[test]
    fn target_specific_words_sorts_by_descending_count() {
        let known: HashMap<String, usize> = HashMap::new();
        let target: HashMap<String, usize> =
            HashMap::from([("你好".to_string(), 3), ("世界".to_string(), 1)]);

        let expected = vec![("你好".to_string(), 3), ("世界".to_string(), 1)];
        let result = target_specific_words(&known, &target);

        assert_eq!(result, expected);
    }

    #[test]
    fn target_specific_words_sorts_by_word_when_counts_are_equal() {
        let known: HashMap<String, usize> = HashMap::new();
        let target: HashMap<String, usize> =
            HashMap::from([("你好".to_string(), 3), ("世界".to_string(), 3)]);

        let expected = vec![("世界".to_string(), 3), ("你好".to_string(), 3)];
        let result = target_specific_words(&known, &target);

        assert_eq!(result, expected);
    }

    #[test]
    fn target_specific_words_filters_known_words_and_sorts_by_count_then_word() {
        let known: HashMap<String, usize> = HashMap::from([("五".to_string(), 10)]);
        let target: HashMap<String, usize> = HashMap::from([
            ("一".to_string(), 5),
            ("二".to_string(), 5),
            ("三".to_string(), 3),
            ("四".to_string(), 1),
            ("五".to_string(), 99),
        ]);

        let expected = vec![
            ("一".to_string(), 5),
            ("二".to_string(), 5),
            ("三".to_string(), 3),
            ("四".to_string(), 1),
        ];
        let result = target_specific_words(&known, &target);

        assert_eq!(result, expected);
    }

    #[test]
    fn comparison_summary_reports_counts_unknown_words_and_coverage_with_extra_known_words() {
        let known = HashMap::from([
            ("一".to_string(), 10),
            ("二".to_string(), 5),
            ("三".to_string(), 2),
            ("多余".to_string(), 8),
            ("其他".to_string(), 4),
        ]);
        let target = HashMap::from([
            ("一".to_string(), 1),
            ("二".to_string(), 1),
            ("三".to_string(), 1),
            ("新词".to_string(), 6),
        ]);

        let summary = ComparisonSummary::new(&known, &target);

        assert_eq!(summary.known_unique_count(), 5);
        assert_eq!(summary.target_unique_count(), 4);
        assert_eq!(summary.unknown_words(), &[("新词".to_string(), 6)]);
        assert_eq!(summary.coverage(), 0.75);
    }

    #[test]
    fn comparison_summary_returns_zero_coverage_when_target_is_empty() {
        let known = HashMap::from([("你好".to_string(), 3), ("世界".to_string(), 1)]);
        let target = HashMap::new();

        let summary = ComparisonSummary::new(&known, &target);

        assert_eq!(summary.known_unique_count(), 2);
        assert_eq!(summary.target_unique_count(), 0);
        assert!(summary.unknown_words().is_empty());
        assert_eq!(summary.coverage(), 0.0);
    }

    #[test]
    fn comparison_summary_returns_full_coverage_when_all_target_words_are_known() {
        let known = HashMap::from([("你好".to_string(), 10), ("世界".to_string(), 5)]);
        let target = HashMap::from([("你好".to_string(), 2), ("世界".to_string(), 1)]);

        let summary = ComparisonSummary::new(&known, &target);

        assert_eq!(summary.known_unique_count(), 2);
        assert_eq!(summary.target_unique_count(), 2);
        assert!(summary.unknown_words().is_empty());
        assert_eq!(summary.coverage(), 1.0);
    }

    #[test]
    fn comparison_summary_returns_zero_coverage_when_no_target_words_are_known() {
        let known = HashMap::from([("已知".to_string(), 4)]);
        let target = HashMap::from([("世界".to_string(), 1), ("你好".to_string(), 3)]);

        let summary = ComparisonSummary::new(&known, &target);

        assert_eq!(summary.known_unique_count(), 1);
        assert_eq!(summary.target_unique_count(), 2);
        assert_eq!(
            summary.unknown_words(),
            &[("你好".to_string(), 3), ("世界".to_string(), 1)]
        );
        assert_eq!(summary.coverage(), 0.0);
    }

    #[test]
    fn comparison_summary_handles_both_maps_empty() {
        let known = HashMap::new();
        let target = HashMap::new();

        let summary = ComparisonSummary::new(&known, &target);

        assert_eq!(summary.known_unique_count(), 0);
        assert_eq!(summary.target_unique_count(), 0);
        assert!(summary.unknown_words().is_empty());
        assert_eq!(summary.coverage(), 0.0);
    }
}
