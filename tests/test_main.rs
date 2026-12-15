// Integration + unit tests for rust-practice (replaces the template placeholder).
use rust_practice::{
    dedupe_lines, frequencies, frequencies_naive, readability, stats, syllables, tokenize, top_k,
};

#[test]
fn tokenize_lowercases_and_splits() {
    assert_eq!(
        tokenize("Hello, WORLD! foo-bar 42"),
        vec!["hello", "world", "foo", "bar", "42"]
    );
    assert!(tokenize("").is_empty());
    assert!(tokenize("!!! ???").is_empty());
}

#[test]
fn frequencies_sorted_deterministic() {
    let f = frequencies("b a b c a b");
    assert_eq!(
        f,
        vec![
            ("b".to_string(), 3),
            ("a".to_string(), 2),
            ("c".to_string(), 1)
        ]
    );
    assert_eq!(frequencies("x y"), frequencies("y x")); // tie-break alphabetical
}

#[test]
fn frequencies_match_naive() {
    let text = "the quick brown fox jumps over the lazy dog the fox runs";
    assert_eq!(frequencies(text), frequencies_naive(text));
}

#[test]
fn top_k_limits() {
    assert_eq!(top_k("a a b c", 1).len(), 1);
    assert_eq!(top_k("a a b c", 0).len(), 3);
}

#[test]
fn syllables_heuristic() {
    assert_eq!(syllables("cat"), 1);
    assert_eq!(syllables("hello"), 2);
    assert_eq!(syllables("table"), 2);
    assert_eq!(syllables("beautiful"), 3);
    assert_eq!(syllables(""), 0);
}

#[test]
fn readability_simple_text_is_easy() {
    let r = readability("The cat sat on the mat. The dog ran fast.");
    assert_eq!(r.words, 10);
    assert!(r.flesch_ease >= 70.0, "ease={}", r.flesch_ease);
}

#[test]
fn readability_empty_is_safe() {
    let r = readability("");
    assert_eq!(r.words, 0);
    assert_eq!(r.flesch_ease, 100.0);
}

#[test]
fn dedupe_preserves_first_occurrence_order() {
    assert_eq!(dedupe_lines("a\nb\na\nc\nb\n"), "a\nb\nc\n");
    assert_eq!(dedupe_lines(""), "");
}

#[test]
fn stats_counts() {
    let s = stats("hello world\nhello rust");
    assert_eq!(s.words, 4);
    assert_eq!(s.unique_words, 3);
    assert_eq!(s.lines, 2);
    assert!(s.avg_word_len > 4.0);
}

#[test]
fn cli_binary_freq_via_stdin() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_rust-practice"))
        .arg("freq")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"hello world hello")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.starts_with("2\thello"), "stdout={text}");
}
