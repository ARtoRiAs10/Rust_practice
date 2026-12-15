//! rust-practice: std-only text-processing toolkit.
//!
//! Modules: tokenize, frequency (top-k), readability (Flesch), dedupe, stats.

use std::collections::HashMap;

/// Split text into lowercase word tokens (Unicode alphanumeric runs).
pub fn tokenize(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            cur.extend(ch.to_lowercase());
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Word frequencies via hash map. Returns tokens sorted by count desc,
/// then alphabetically (deterministic output).
pub fn frequencies(text: &str) -> Vec<(String, usize)> {
    let mut owned: HashMap<String, usize> = HashMap::new();
    for tok in tokenize(text) {
        *owned.entry(tok).or_insert(0) += 1;
    }
    let mut v: Vec<(String, usize)> = owned.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v
}

/// Top-k most frequent words (k=0 → all).
pub fn top_k(text: &str, k: usize) -> Vec<(String, usize)> {
    let mut v = frequencies(text);
    if k > 0 {
        v.truncate(k);
    }
    v
}

/// Naive frequency count (linear search) — kept as the bench baseline.
pub fn frequencies_naive(text: &str) -> Vec<(String, usize)> {
    let mut v: Vec<(String, usize)> = Vec::new();
    for tok in tokenize(text) {
        if let Some(e) = v.iter_mut().find(|(w, _)| *w == tok) {
            e.1 += 1;
        } else {
            v.push((tok, 1));
        }
    }
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v
}

/// Count syllables in a word (vowel-group heuristic, good enough for Flesch).
pub fn syllables(word: &str) -> usize {
    let w: String = word
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect::<String>()
        .to_lowercase();
    if w.is_empty() {
        return 0;
    }
    let vowels = "aeiouy";
    let mut count = 0usize;
    let mut prev_was_vowel = false;
    for ch in w.chars() {
        let is_v = vowels.contains(ch);
        if is_v && !prev_was_vowel {
            count += 1;
        }
        prev_was_vowel = is_v;
    }
    // Silent trailing 'e' (but not -le endings like "table")
    if w.ends_with('e') && !w.ends_with("le") && count > 1 {
        count -= 1;
    }
    count.max(1)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Readability {
    pub words: usize,
    pub sentences: usize,
    pub syllables: usize,
    /// Flesch Reading Ease (higher = easier), clamped to [0, 100].
    pub flesch_ease: f64,
    pub label: String,
}

pub fn readability(text: &str) -> Readability {
    let tokens = tokenize(text);
    let words = tokens.len();
    let sentences = text
        .split(['.', '!', '?'])
        .filter(|s| !s.trim().is_empty())
        .count()
        .max(1);
    let sylls: usize = tokens.iter().map(|t| syllables(t)).sum();
    if words == 0 {
        return Readability {
            words: 0,
            sentences,
            syllables: 0,
            flesch_ease: 100.0,
            label: "empty".into(),
        };
    }
    let asl = words as f64 / sentences as f64;
    let asw = sylls as f64 / words as f64;
    let ease = (206.835 - 1.015 * asl - 84.6 * asw).clamp(0.0, 100.0);
    let label = if ease >= 90.0 {
        "very easy"
    } else if ease >= 70.0 {
        "easy"
    } else if ease >= 50.0 {
        "fairly difficult"
    } else if ease >= 30.0 {
        "difficult"
    } else {
        "very difficult"
    }
    .to_string();
    Readability {
        words,
        sentences,
        syllables: sylls,
        flesch_ease: ease,
        label,
    }
}

/// Remove duplicate lines, preserving first-occurrence order.
pub fn dedupe_lines(text: &str) -> String {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for line in text.lines() {
        if seen.insert(line.to_string()) {
            out.push(line);
        }
    }
    let mut s = out.join("\n");
    if text.ends_with('\n') && !s.is_empty() {
        s.push('\n');
    }
    s
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    pub chars: usize,
    pub words: usize,
    pub lines: usize,
    pub unique_words: usize,
    pub avg_word_len: f64,
}

pub fn stats(text: &str) -> Stats {
    let tokens = tokenize(text);
    let unique = tokens
        .iter()
        .collect::<std::collections::HashSet<_>>()
        .len();
    let avg = if tokens.is_empty() {
        0.0
    } else {
        tokens.iter().map(|t| t.chars().count()).sum::<usize>() as f64 / tokens.len() as f64
    };
    Stats {
        chars: text.chars().count(),
        words: tokens.len(),
        lines: if text.is_empty() {
            0
        } else {
            text.lines().count()
        },
        unique_words: unique,
        avg_word_len: avg,
    }
}
