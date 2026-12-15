use std::io::Read;
use std::process::exit;

fn read_input(path: Option<&str>) -> String {
    match path {
        Some(p) => std::fs::read_to_string(p).unwrap_or_else(|e| {
            eprintln!("error: cannot read {p}: {e}");
            exit(2);
        }),
        None => {
            let mut buf = String::new();
            if std::io::stdin().read_to_string(&mut buf).is_err() {
                eprintln!("error: failed to read stdin");
                exit(2);
            }
            buf
        }
    }
}

fn usage() {
    eprintln!("Usage: rust-practice <freq|readability|dedupe|stats> [--top-k N] [--json] [FILE]\nReads stdin when FILE omitted.");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        usage();
        exit(2);
    }
    let cmd = args[1].as_str();
    let mut file: Option<String> = None;
    let mut topk = 10usize;
    let mut json = false;
    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--top-k" => {
                i += 1;
                topk = args.get(i).and_then(|v| v.parse().ok()).unwrap_or(10);
            }
            "--json" => json = true,
            other if !other.starts_with("--") => file = Some(other.to_string()),
            _ => {
                usage();
                exit(2);
            }
        }
        i += 1;
    }
    let text = read_input(file.as_deref());
    match cmd {
        "freq" => {
            let rows = rust_practice::top_k(&text, topk);
            if json {
                let items: Vec<String> = rows
                    .iter()
                    .map(|(w, c)| {
                        format!(
                            "{{\"word\":\"{}\",\"count\":{}}}",
                            w.replace('\\', "\\\\").replace('"', "\\\""),
                            c
                        )
                    })
                    .collect();
                println!("{{\"freq\":[{}]}}", items.join(","));
            } else {
                for (w, c) in rows {
                    println!("{c}\t{w}");
                }
            }
        }
        "readability" => {
            let r = rust_practice::readability(&text);
            if json {
                println!("{{\"words\":{},\"sentences\":{},\"syllables\":{},\"flesch_ease\":{:.2},\"label\":\"{}\"}}", r.words, r.sentences, r.syllables, r.flesch_ease, r.label);
            } else {
                println!(
                    "words={} sentences={} syllables={} flesch_ease={:.1} ({})",
                    r.words, r.sentences, r.syllables, r.flesch_ease, r.label
                );
            }
        }
        "dedupe" => print!("{}", rust_practice::dedupe_lines(&text)),
        "stats" => {
            let s = rust_practice::stats(&text);
            if json {
                println!("{{\"chars\":{},\"words\":{},\"lines\":{},\"unique_words\":{},\"avg_word_len\":{:.2}}}", s.chars, s.words, s.lines, s.unique_words, s.avg_word_len);
            } else {
                println!(
                    "chars={} words={} lines={} unique_words={} avg_word_len={:.2}",
                    s.chars, s.words, s.lines, s.unique_words, s.avg_word_len
                );
            }
        }
        _ => {
            usage();
            exit(2);
        }
    }
}
