//! Copied functions, as a gate: two functions in different files whose
//! bodies are the same but for the names in them. Unlike the reports, this
//! is exact enough to refuse: `known-copies.txt` lists the groups that
//! stand today, and a test fails on a new one (and on a listed one that is
//! gone, so the list only shrinks).

use crate::extract::Func;
use crate::lex::Kind;
use std::collections::BTreeMap;

/// Bodies shorter than this (in tokens) are too plain to call a copy.
pub const MIN_TOKENS: usize = 40;

/// The body with every lower-case name (locals, parameters, fields,
/// functions) replaced by the order it first appears in, so renaming a
/// parameter or a local hides nothing. Types, variants and constants
/// (capitalised names), numbers, keywords and punctuation stay as written:
/// a copy about another type or with another number is another function,
/// and two tables over different enums are not copies. (The text of a
/// string is not compared: the lexer keeps only that there is one.)
fn canon(f: &Func) -> String {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    let mut out = String::new();
    for t in &f.body {
        if t.kind == Kind::Id && !t.v.starts_with(char::is_uppercase) {
            let n = seen.len();
            let k = *seen.entry(t.v.as_str()).or_insert(n);
            out.push_str(&format!("#{k} "));
        } else {
            out.push_str(&t.v);
            out.push(' ');
        }
    }
    out
}

/// One function, as the list names it: its file and its qualified name.
fn key(f: &Func) -> String {
    format!("{}::{}", f.file, f.qualified())
}

/// Every group of copies across files, each as one line: its functions,
/// sorted, joined by ` = `. Sorted, so the same code gives the same list.
pub fn groups(funcs: &[Func]) -> Vec<String> {
    let mut by_body: BTreeMap<String, Vec<&Func>> = BTreeMap::new();
    for f in funcs.iter().filter(|f| f.body.len() >= MIN_TOKENS) {
        by_body.entry(canon(f)).or_default().push(f);
    }
    let mut out: Vec<String> = by_body
        .values()
        .filter(|g| g.iter().any(|f| f.file != g[0].file))
        .map(|g| {
            let mut names: Vec<String> = g.iter().map(|f| key(f)).collect();
            names.sort();
            names.dedup();
            names.join(" = ")
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The groups a list file names (`#` starts a comment, blank lines are skipped).
pub fn listed(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// What is wrong, in words: copies that are not on the list, and listed
/// ones that are gone. Empty when the list and the code agree.
pub fn verdict(found: &[String], known: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for g in found.iter().filter(|g| !known.contains(g)) {
        out.push(format!(
            "copied function: {g}\n  keep one (in the crate both can use) and call it from the other"
        ));
    }
    for g in known.iter().filter(|g| !found.contains(g)) {
        out.push(format!(
            "no longer a copy, take it off tools/dupcheck/known-copies.txt: {g}"
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::extract_functions;
    use crate::lex::{code_tokens, tokenize};

    fn funcs(file: &str, src: &str) -> Vec<Func> {
        extract_functions(&code_tokens(tokenize(src), false), file)
    }

    const BODY: &str = "let mut sum = 0.0; for p in pts { let d = p.x * p.x + p.y * p.y; if d > 4.0 { sum += d.sqrt() * 0.5; } else { sum += d; } } sum / pts.len() as f64";

    #[test]
    fn a_copy_under_other_names_is_found_and_another_constant_is_not() {
        let mut all = funcs("a.rs", &format!("fn spread(pts: &[P]) -> f64 {{ {BODY} }}"));
        let renamed = BODY.replace("pts", "points").replace("sum", "total");
        all.extend(funcs(
            "b.rs",
            &format!("fn scatter(points: &[P]) -> f64 {{ {renamed} }}"),
        ));
        let other = BODY.replace("4.0", "9.0");
        all.extend(funcs(
            "c.rs",
            &format!("fn wide(pts: &[P]) -> f64 {{ {other} }}"),
        ));
        assert_eq!(
            groups(&all),
            vec!["a.rs::spread = b.rs::scatter".to_string()]
        );
    }

    #[test]
    fn the_list_must_match_the_code_both_ways() {
        let found = vec!["a = b".to_string()];
        assert!(verdict(&found, &found).is_empty());
        assert!(verdict(&found, &[])[0].starts_with("copied function: a = b"));
        assert!(verdict(&[], &found)[0].starts_with("no longer a copy"));
    }
}
