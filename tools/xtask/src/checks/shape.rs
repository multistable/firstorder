// SPDX-License-Identifier: Apache-2.0
//! The three things of the tree's shape that no other tool holds: how many files of code a folder holds, of Rust and of TypeScript and but what a program writes; that each crate takes the workspace's lints; and that each example which must not compile has a twin that does.
//!
//! From <https://github.com/multistable/kinegraph> at 8b7b565e77aff84f8a2979ea6ede027cc06967e8, by The kinegraph Authors.

use std::collections::BTreeMap;
use std::path::Path;

use toml::{Table, Value};

use crate::checks::{tree, workspace};
use crate::finding::{Failure, Finding};
use crate::registry;
use crate::tool::unreadable;

mod examples;

/// The rule that says how many files of code a folder may hold.
const FULL: &str = "STRUCT-006";

/// The files of code that [`FULL`] counts: Rust's and TypeScript's.
const CODE: [&str; 3] = ["*.rs", "*.ts", "*.tsx"];

/// The files of YAML in which a comment can turn off a rule of ours: the workflows, and those of the charts.
const YAML: [&str; 4] = [
    ".github/workflows/*.yml",
    ".github/workflows/*.yaml",
    "charts/*.yml",
    "charts/*.yaml",
];

/// The word of a comment that turns ast-grep off, written so that this file holds none.
const IGNORE: &str = concat!("ast-grep", "-ignore");

/// The first and the third line of the header that `typescript/firstorder/generate.ts` opens each file that it writes with: its licence, and the command that writes it. The second names the contract that it is written from, between [`FROM`]'s two halves.
const HEADER: [&str; 2] = [
    "// SPDX-License-Identifier: Apache-2.0",
    "//     pnpm --dir typescript/firstorder run generate",
];

/// The two halves of the header's second line, between which it names the contract.
const FROM: [&str; 2] = ["// Written from `", "`, and never by hand, by:"];

/// The language of a file, which says the forms in which ast-grep's word may stand.
#[derive(Clone, Copy)]
enum Language {
    /// Rust's, in which the word turns off one rule on the line below it.
    Rust,
    /// TypeScript's, in which the word has no form.
    TypeScript,
    /// YAML's, in which the word has the form that it has in Rust, in a comment of YAML's.
    Yaml,
}

/// Returns a finding for each comment that turns ast-grep off and does not say for what and why, for each example that must not compile and has no twin, for each folder that holds too many files of code, and for each crate that does not take the workspace's lints and nothing beside them.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let rule = registry::entry(FULL)?;
    let Some(most) = rule.most else {
        let what = format!("`tools/xtask/rules.toml` gives `{FULL}` no `most`");
        return Err(Failure::new("xtask", &what, "give it one"));
    };
    let (parted, taken) = (rule.fix, registry::fix("LINTS-001")?);
    let twin = registry::fix(examples::TWIN)?;
    let read = |file: &str| {
        std::fs::read_to_string(root.join(file)).map_err(|error| unreadable(file, &error))
    };
    let mut files = tree::files(root, &CODE)?.files;
    let mut found: Vec<Finding> = Vec::new();
    // What the generator writes is judged by the check that runs it again, and nobody parts its folder; it is read for ast-grep's word all the same.
    let mut written = Vec::new();
    for file in &files {
        let text = read(file)?;
        if generated(&text) {
            written.push(file.clone());
        }
        if !file.starts_with("tools/xtask/planted/") {
            // The planted faults are judged where the tests put them.
            let rust = Path::new(file).extension().is_some_and(|it| it == "rs");
            let language = if rust {
                Language::Rust
            } else {
                Language::TypeScript
            };
            found.extend(quieted(file, &text, language));
            // The cases of the judged rules are not read, since nothing builds them.
            if rust && !file.starts_with("tools/semantic/") {
                found.extend(examples::untwinned(file, &text, &twin));
            }
        }
    }
    for file in &tree::files(root, &YAML)?.files {
        found.extend(quieted(file, &read(file)?, Language::Yaml));
    }
    files.retain(|file| !written.contains(file));
    let mut held: BTreeMap<&str, usize> = BTreeMap::new();
    for file in &files {
        let folder = file.rsplit_once('/').map_or(".", |(folder, _)| folder);
        *held.entry(folder).or_default() += 1;
    }
    let full = held.iter().filter(|(_, files)| **files > most);
    let full = full.map(|(folder, files)| Finding {
        path: (*folder).to_owned(),
        line: 1,
        rule: FULL.to_owned(),
        message: format!("The folder holds {files} files of code, and may hold {most}."),
        fix: parted.clone(),
    });
    let mut owed = Table::new();
    owed.insert("workspace".to_owned(), Value::Boolean(true));
    let crates = workspace::crates(root)?;
    let loose = crates.iter().filter(|one| {
        let manifest: Table = one.manifest.parse().unwrap_or_default();
        manifest.get("lints") != Some(&Value::Table(owed.clone()))
    });
    let loose = loose.map(|one| Finding {
        path: format!("{}/Cargo.toml", one.folder),
        line: 1,
        rule: "LINTS-001".to_owned(),
        message: "The crate does not take the workspace's lints, or sets its own beside them."
            .to_owned(),
        fix: taken.clone(),
    });
    found.extend(full.chain(loose));
    Ok(found)
}

/// Returns whether a file opens with the generator's whole [`HEADER`]: a phrase of it, in a file that a person writes, lifts nothing.
fn generated(text: &str) -> bool {
    let mut lines = text.lines();
    let [licence, command] = HEADER;
    let [from, by] = FROM;
    let named = |line: &str| {
        let schema = line
            .strip_prefix(from)
            .and_then(|rest| rest.strip_suffix(by));
        schema.is_some_and(|schema| !schema.is_empty() && !schema.contains('`'))
    };
    lines.next() == Some(licence)
        && lines.next().is_some_and(named)
        && lines.next() == Some(command)
}

/// Returns a finding for each line of `text`, the file `file`, that holds the word of ast-grep's suppression and is not one: in Rust and in YAML, for one rule but LINTS-002, on its own line, below a line comment whose words say why, and above a line of code. In TypeScript, which has no such form, every line that holds the word.
///
/// Ast-grep honours the word in more forms than can be told from a line, among them at the end of a line of code, where it turns off every rule on that line: so in a file of Rust or of YAML it may stand in this one alone, and a mention of it in a doc comment or a string is refused too.
fn quieted(file: &str, text: &str, language: Language) -> Vec<Finding> {
    let opens = match language {
        Language::Rust | Language::TypeScript => "// ",
        Language::Yaml => "# ",
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if !line.contains(IGNORE) {
            continue;
        }
        if let Language::TypeScript = language {
            found.push(Finding {
                path: file.to_owned(),
                line: u32::try_from(at + 1).unwrap_or(u32::MAX),
                rule: "LINTS-002".to_owned(),
                message: "The line holds the word of ast-grep's suppression, which turns off the rules of ours on a line of TypeScript.".to_owned(),
                fix: "Mend the code, and take the word out: in TypeScript, no rule of ours is turned off.".to_owned(),
            });
            continue;
        }
        let said = line.trim_start().strip_prefix(opens);
        let rule = said.and_then(|said| said.strip_prefix(IGNORE)?.strip_prefix(": "));
        let next = lines
            .get(at + 1)
            .is_some_and(|next| !next.trim().is_empty());
        let above = at.checked_sub(1).and_then(|above| lines.get(above));
        let why = above.is_some_and(|above| {
            let above = above.trim_start();
            let words = above
                .strip_prefix(opens)
                .is_some_and(|said| !said.trim().is_empty());
            words && !above.contains(IGNORE)
        });
        // LINTS-002 holds every other rule's way out, and so has none itself.
        let named = rule.is_some_and(|rule| named(rule) && !rule.starts_with("LINTS-002"));
        if named && next && why {
            continue;
        }
        found.push(Finding {
            path: file.to_owned(),
            line: u32::try_from(at + 1).unwrap_or(u32::MAX),
            rule: "LINTS-002".to_owned(),
            message: "The line holds the word of ast-grep's suppression, and is not one for one rule on the next line below a comment that says why.".to_owned(),
            fix: format!("Mend the code, and take the word out. Or put `{opens}{IGNORE}: <rule>` on its own line above the one line, under a comment that says why."),
        });
    }
    found
}

/// Whether `rule` is the id of one rule, as `TEST-002` or `TEST-002.beside`.
fn named(rule: &str) -> bool {
    let mut parts = rule.split('-');
    let word = parts
        .next()
        .is_some_and(|word| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_uppercase()));
    let number = parts.next().is_some_and(|number| {
        let number = number.split_once('.').map_or(number, |(number, _)| number);
        !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
    });
    word && number && parts.next().is_none()
}
