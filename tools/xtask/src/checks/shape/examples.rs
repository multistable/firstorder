// SPDX-License-Identifier: Apache-2.0
//! Each example of a doc comment that must not compile, held to its twin: one in the same comment that compiles. The toolchain passes the first whatever stops it, so the twin is what fails where a name that both use is changed elsewhere.

use pulldown_cmark::{CodeBlockKind, Parser};

use crate::finding::Finding;

/// The rule that this holds.
pub(super) const TWIN: &str = "TEST-030";

/// The word of an example's mark that says that it must not compile.
const FAILS: &str = "compile_fail";

/// The words that the mark of a twin may hold: rustdoc compiles an example of each. Any other makes the example no twin, as `ignore` and `text` do, so a word that rustdoc gains makes none until it is listed here. Rustdoc compiles one of `standalone_crate` and of `test_harness` too, which say how an example runs, and which no twin needs.
const COMPILES: [&str; 7] = [
    "rust",
    "no_run",
    "should_panic",
    "edition2015",
    "edition2018",
    "edition2021",
    "edition2024",
];

/// The marks that open a line of a doc comment: an item's, and a file's or a module's.
const OPENS: [&str; 2] = ["///", "//!"];

/// Returns a finding, which says `fix`, for each example of `text`, the file `file`, that must not compile and whose doc comment holds none that compiles, at the line of its opening fence.
pub(super) fn untwinned(file: &str, text: &str, fix: &str) -> Vec<Finding> {
    let mut found = Vec::new();
    for (above, said) in comments(text) {
        let examples = examples(&said);
        if examples.iter().any(|(_, mark)| compiles(mark)) {
            continue;
        }
        let fails = |mark: &[String]| mark.iter().any(|word| word == FAILS);
        let failing = examples.iter().filter(|(_, mark)| fails(mark));
        found.extend(failing.map(|(line, _)| Finding {
            path: file.to_owned(),
            line: u32::try_from(above + line + 1).unwrap_or(u32::MAX),
            rule: TWIN.to_owned(),
            message: "The example must not compile, and its doc comment holds none that compiles, so it would pass whatever stopped it.".to_owned(),
            fix: fix.to_owned(),
        }));
    }
    found
}

/// Returns each doc comment of `text`: how many lines stand above it, and its words without the marks. A comment is a run of lines, one below the other, that open with the same mark: rustdoc joins two that an attribute or a comment of another kind parts, and this does not, so that a reader sees an example and its twin together.
fn comments(text: &str) -> Vec<(usize, String)> {
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut last = None;
    for (above, line) in text.lines().enumerate() {
        let line = line.trim_start();
        // Four slashes open a plain comment, which holds no example here either: its words begin with a slash, and so open no block.
        let mark = OPENS.into_iter().find(|mark| line.starts_with(mark));
        if let Some(said) = mark.and_then(|mark| line.strip_prefix(mark)) {
            if mark != last {
                found.push((above, String::new()));
            }
            if let Some((_, whole)) = found.last_mut() {
                whole.push_str(said.strip_prefix(' ').unwrap_or(said));
                whole.push('\n');
            }
        }
        last = mark;
    }
    found
}

/// Returns each block of code of `said`, the words of a comment: how many of its lines stand above the block, and the words of its mark, which commas and white space part. A block that is set in, with no fence, has no mark.
fn examples(said: &str) -> Vec<(usize, Vec<String>)> {
    let mut found = Vec::new();
    for (event, range) in Parser::new(said).into_offset_iter() {
        if let pulldown_cmark::Event::Start(pulldown_cmark::Tag::CodeBlock(kind)) = event {
            let above = said.get(..range.start).unwrap_or_default();
            let mark = match kind {
                CodeBlockKind::Indented => String::new(),
                CodeBlockKind::Fenced(mark) => mark.into_string(),
            };
            let words = mark.split(|letter: char| letter == ',' || letter.is_whitespace());
            let words = words.filter(|word| !word.is_empty()).map(str::to_owned);
            found.push((above.matches('\n').count(), words.collect()));
        }
    }
    found
}

/// Whether rustdoc compiles an example of this mark, and holds it to compile.
fn compiles(mark: &[String]) -> bool {
    mark.iter().all(|word| COMPILES.contains(&word.as_str()))
}
