use clap::Parser;
use spelunkrs::{InputError, Tokenizer, comparison::ComparisonSummary, tokenize_path};
use std::fmt::Write;
use std::path::PathBuf;
use std::process::ExitCode;

/// Compare Chinese vocabulary in a target path against your known vocabulary.
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// Path to your known vocabulary source.
    #[arg(short, long)]
    known: PathBuf,

    /// Path to your target source
    #[arg(short, long)]
    target: PathBuf,

    /// Maximum number of words displayed.
    #[arg(short, long)]
    limit: Option<usize>,
}

/// Formats a comparison summary for terminal output.
fn format_summary(summary: &ComparisonSummary, limit: Option<usize>) -> String {
    let mut output = String::new();
    let unknown_words = summary.unknown_words();

    let _ = writeln!(
        output,
        "{:<24}{}",
        "Known unique words:",
        summary.known_unique_count()
    );
    let _ = writeln!(
        output,
        "{:<24}{}",
        "Target unique words:",
        summary.target_unique_count()
    );
    let _ = writeln!(
        output,
        "{:<24}{}",
        "Unknown unique words:",
        unknown_words.len()
    );
    let _ = writeln!(
        output,
        "{:<24}{:.0}%",
        "Coverage:",
        summary.coverage() * 100.0
    );

    let shown_count = limit
        .unwrap_or(unknown_words.len())
        .min(unknown_words.len());
    let shown = &unknown_words[..shown_count];

    if !shown.is_empty() {
        let _ = writeln!(output);
        if limit.is_some() {
            let _ = writeln!(output, "Top {} unknown words:", shown.len());
        } else {
            let _ = writeln!(output, "Unknown words:");
        }

        for (word, count) in shown {
            let _ = writeln!(output, "{count:>5}  {word}");
        }
    }

    output
}

/// Runs tokenization, comparison, and report formatting for the given CLI arguments.
fn run(args: &Args) -> Result<String, InputError> {
    let tokenizer = Tokenizer::new();
    let known = tokenize_path(&tokenizer, &args.known)?;
    let target = tokenize_path(&tokenizer, &args.target)?;
    let summary = ComparisonSummary::new(&known, &target);
    Ok(format_summary(&summary, args.limit))
}

fn main() -> ExitCode {
    let args = Args::parse();

    match run(&args) {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn args_parses_long_and_short_flags_with_optional_limit() {
        let long_args = Args::try_parse_from([
            "spelunkrs",
            "--known",
            "known_dir",
            "--target",
            "target.md",
            "--limit",
            "10",
        ])
        .unwrap();
        assert_eq!(long_args.known, PathBuf::from("known_dir"));
        assert_eq!(long_args.target, PathBuf::from("target.md"));
        assert_eq!(long_args.limit, Some(10));

        let short_args =
            Args::try_parse_from(["spelunkrs", "-k", "known.txt", "-t", "target_dir"]).unwrap();
        assert_eq!(short_args.known, PathBuf::from("known.txt"));
        assert_eq!(short_args.target, PathBuf::from("target_dir"));
        assert_eq!(short_args.limit, None);
    }

    #[test]
    fn args_rejects_missing_required_flags_and_invalid_limit() {
        assert!(Args::try_parse_from(["spelunkrs", "--known", "known_dir"]).is_err());
        assert!(Args::try_parse_from(["spelunkrs", "--target", "target.md"]).is_err());
        assert!(
            Args::try_parse_from([
                "spelunkrs",
                "-k",
                "known_dir",
                "-t",
                "target.md",
                "-l",
                "abc",
            ])
            .is_err()
        );
    }

    #[test]
    fn format_summary_lists_all_unknown_words_without_limit() {
        let known = HashMap::from([("你好".to_string(), 10)]);
        let target = HashMap::from([
            ("你好".to_string(), 2),
            ("测试".to_string(), 12),
            ("世界".to_string(), 3),
        ]);
        let summary = ComparisonSummary::new(&known, &target);

        let output = format_summary(&summary, None);

        let expected = "\
Known unique words:     1
Target unique words:    3
Unknown unique words:   2
Coverage:               33%

Unknown words:
   12  测试
    3  世界
";
        assert_eq!(output, expected);
    }

    #[test]
    fn format_summary_caps_word_list_while_preserving_full_summary_counts() {
        let known = HashMap::from([("你好".to_string(), 10)]);
        let target = HashMap::from([
            ("你好".to_string(), 1),
            ("一".to_string(), 9),
            ("二".to_string(), 5),
            ("三".to_string(), 2),
        ]);
        let summary = ComparisonSummary::new(&known, &target);

        let output = format_summary(&summary, Some(2));

        let expected = "\
Known unique words:     1
Target unique words:    4
Unknown unique words:   3
Coverage:               25%

Top 2 unknown words:
    9  一
    5  二
";
        assert_eq!(output, expected);
    }

    #[test]
    fn format_summary_clamps_header_count_when_limit_exceeds_unknown_words() {
        let known = HashMap::new();
        let target = HashMap::from([("测试".to_string(), 5), ("世界".to_string(), 2)]);
        let summary = ComparisonSummary::new(&known, &target);

        let output = format_summary(&summary, Some(50));

        let expected = "\
Known unique words:     0
Target unique words:    2
Unknown unique words:   2
Coverage:               0%

Top 2 unknown words:
    5  测试
    2  世界
";
        assert_eq!(output, expected);
    }

    #[test]
    fn format_summary_omits_word_list_when_limit_is_zero_or_no_unknown_words() {
        let known = HashMap::from([("你好".to_string(), 3)]);
        let target_with_unknown = HashMap::from([("你好".to_string(), 1), ("世界".to_string(), 4)]);
        let summary_with_unknown = ComparisonSummary::new(&known, &target_with_unknown);

        let expected_zero_limit = "\
Known unique words:     1
Target unique words:    2
Unknown unique words:   1
Coverage:               50%
";
        assert_eq!(
            format_summary(&summary_with_unknown, Some(0)),
            expected_zero_limit
        );

        let target_all_known = HashMap::from([("你好".to_string(), 2)]);
        let summary_all_known = ComparisonSummary::new(&known, &target_all_known);
        let expected_all_known = "\
Known unique words:     1
Target unique words:    1
Unknown unique words:   0
Coverage:               100%
";
        assert_eq!(format_summary(&summary_all_known, None), expected_all_known);
    }

    #[test]
    fn format_summary_shows_zero_percent_coverage_for_empty_target() {
        let known = HashMap::from([("你好".to_string(), 3)]);
        let target = HashMap::new();
        let summary = ComparisonSummary::new(&known, &target);

        let expected = "\
Known unique words:     1
Target unique words:    0
Unknown unique words:   0
Coverage:               0%
";
        assert_eq!(format_summary(&summary, None), expected);
    }

    #[test]
    fn run_compares_known_directory_against_target_file_with_limit() {
        let dir =
            std::env::temp_dir().join(format!("spelunkrs_cli_run_test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let known_dir = dir.join("known");
        std::fs::create_dir_all(&known_dir).unwrap();
        std::fs::write(known_dir.join("vocab.md"), "你好").unwrap();
        let target_file = dir.join("target.txt");
        std::fs::write(&target_file, "你好，测试，测试，世界").unwrap();

        let args = Args {
            known: known_dir,
            target: target_file,
            limit: Some(1),
        };
        let result = run(&args);
        let _ = std::fs::remove_dir_all(&dir);

        let expected = "\
Known unique words:     1
Target unique words:    3
Unknown unique words:   2
Coverage:               33%

Top 1 unknown words:
    2  测试
";
        assert_eq!(result.unwrap(), expected);
    }

    #[test]
    fn run_returns_not_found_when_path_is_missing() {
        let missing =
            std::env::temp_dir().join(format!("spelunkrs_cli_missing-{}", std::process::id()));
        let args = Args {
            known: missing.clone(),
            target: missing,
            limit: None,
        };

        let result = run(&args);

        match result {
            Err(InputError::Io(io_error)) => {
                assert_eq!(io_error.kind(), std::io::ErrorKind::NotFound);
            }
            _ => panic!("Expected InputError::Io(NotFound), got {:?}", result),
        }
    }
}
