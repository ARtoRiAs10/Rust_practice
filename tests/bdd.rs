//! BDD scenarios mirroring tests/features/text_processing.feature
use rust_practice::{dedupe_lines, frequencies, readability, tokenize};

#[test]
fn scenario_word_frequencies_ranked() {
    // Given text When frequencies Then most frequent first
    let f = frequencies("rust rust go rust go python");
    assert_eq!(f[0], ("rust".to_string(), 3));
}

#[test]
fn scenario_duplicate_lines_removed() {
    assert_eq!(dedupe_lines("x\ny\nx\n"), "x\ny\n");
}

#[test]
fn scenario_simple_text_reads_easy() {
    let r = readability("The cat sat. The dog ran.");
    assert_eq!(r.label, "very easy");
    assert_eq!(tokenize("Cat, CAT!").len(), 2);
}
