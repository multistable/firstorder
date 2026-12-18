// SPDX-License-Identifier: Apache-2.0
//! `GUIDE-008`: a command that a guide quotes is one that its program takes. A `cargo xtask …` line is read by this tool's own reader of words; a `firstorder …` line by the program's own, through the example `takes` of the crate that owns the commands, run once for every line, as `gen` runs the generators. A quoted line is a code span, or a line of a code block, that opens with the program's name and words after it (`cargo xtask` may stand alone), after a `$ ` where there is one, up to a `#`, `|`, `;` or `&&`.

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use super::{Tree, finding, markdown};
use crate::asked;
use crate::finding::{Failure, Finding};
use crate::tool::inside;

/// The rule.
const RULE: &str = "GUIDE-008";

/// The words after `cargo` that run the program's own reader of its words.
const TAKES: &str = "run --locked --quiet --package firstorder-cli --example takes";

/// Returns a finding for each quoted command that its program does not take, and why the program's own lines were not judged where its reader failed.
pub(super) fn check(root: &Path, tree: &Tree) -> (Vec<Finding>, Option<Failure>) {
    let mut found = Vec::new();
    let mut asked: Vec<(String, String, u32)> = Vec::new();
    for guide in &tree.guides {
        let read = markdown::read(&guide.text);
        let spans = read
            .code
            .iter()
            .flat_map(|(text, line)| text.lines().zip(*line..));
        for (text, line) in spans {
            let Some(quoted) = quoted(text) else { continue };
            if let Some(words) = quoted.strip_prefix("cargo xtask") {
                if let Err(why) = xtask(words) {
                    let what = format!("`{quoted}` is no command of the tool: {why}.");
                    found.push(finding(
                        RULE,
                        &guide.path,
                        line,
                        &what,
                        "Quote it as `cargo xtask` lists it, with the words that it takes.",
                    ));
                }
            } else if let Some(words) = quoted.strip_prefix("firstorder") {
                asked.push((guide.path.clone(), words.trim().to_owned(), line));
            }
        }
    }
    if asked.is_empty() {
        return (found, None);
    }
    let lines = asked
        .iter()
        .map(|(_, words, _)| format!("{words}\n"))
        .collect::<Vec<_>>()
        .concat();
    let answers = match takes(root, &lines) {
        Ok(answers) => answers,
        Err(failure) => return (found, Some(failure)),
    };
    for ((path, words, line), answer) in asked.iter().zip(answers.lines()) {
        if let Some(why) = answer.strip_prefix("no ") {
            let what = format!("`firstorder {words}` is not taken by the program: {why}.");
            found.push(finding(
                RULE,
                path,
                *line,
                &what,
                "Quote a command that `firstorder` takes, as its crate's `COMMANDS` lists it.",
            ));
        }
    }
    (found, None)
}

/// Returns the command that `text` quotes, where it opens with `cargo xtask` or `firstorder` as whole words: up to a `#`, `;` or `&&`, or a `|` between spaces outside brackets, which a shell reads as the end of a command.
fn quoted(text: &str) -> Option<&str> {
    let text = text.trim();
    let text = text.strip_prefix("$ ").unwrap_or(text);
    let mut depth = 0_i32;
    let mut end = text.len();
    for (at, letter) in text.char_indices() {
        let rest = text.get(at..).unwrap_or_default();
        match letter {
            '[' => depth += 1,
            ']' => depth -= 1,
            '#' | ';' => {}
            '&' if rest.starts_with("&&") => {}
            '|' if depth == 0
                && rest.starts_with("| ")
                && text.get(..at).is_some_and(|before| before.ends_with(' ')) => {}
            _ => continue,
        }
        if letter != '[' && letter != ']' {
            end = at;
            break;
        }
    }
    let text = text.get(..end)?.trim();
    // The program's name alone names it, and quotes no command.
    let opens =
        |name: &str, alone: bool| (alone && text == name) || text.starts_with(&format!("{name} "));
    (opens("cargo xtask", true) || opens("firstorder", false)).then_some(text)
}

/// Returns why the words after `cargo xtask` are none that the tool takes. Words with no placeholder are read by the tool's own reader, or are a command's name alone where its help gives a value after it; a line in the form of its help, where a word in `<>` stands for a value, a part in `[]` may be left out and `a|b` is one of them, is held to its help: the command's name, then each flag that the command takes.
fn xtask(words: &str) -> Result<(), String> {
    let formed = ['<', '[', ']', '|']
        .iter()
        .any(|mark| words.contains(*mark))
        || words.contains("...");
    if !formed {
        let said: Vec<String> = words.split_whitespace().map(str::to_owned).collect();
        // A command's name alone names the command, as a sentence does, even where a run of it takes more.
        let named = || {
            asked::COMMANDS
                .lines()
                .filter_map(|line| line.strip_prefix("cargo xtask "))
                .any(|usage| {
                    tokens(usage).iter().take(said.len()).eq(said.iter())
                        && tokens(usage)
                            .get(said.len())
                            .is_some_and(|next| next.starts_with('<'))
                })
        };
        return match asked::read(&said) {
            Err(_) if named() => Ok(()),
            read => read.map(|_| ()),
        };
    }
    let quoted = tokens(words);
    if quoted.first().is_some_and(|word| word.starts_with('<')) {
        return Err("a placeholder stands where a command's name belongs".to_owned());
    }
    if let Some(choice) = quoted.first().filter(|word| word.contains('|')) {
        return Err(format!(
            "`{choice}` is a choice where one command's name belongs"
        ));
    }
    let name = |tokens: &[String]| -> Vec<String> {
        tokens
            .iter()
            .take_while(|word| !word.starts_with('-') && !word.contains('<'))
            .cloned()
            .collect()
    };
    let asked = name(&quoted);
    let usages: Vec<Vec<String>> = asked::COMMANDS
        .lines()
        .filter_map(|line| line.strip_prefix("cargo xtask "))
        .map(tokens)
        .filter(|usage| {
            let named = name(usage);
            named.len() == asked.len()
                && named
                    .iter()
                    .zip(&asked)
                    .all(|(one, word)| one == word || one.split('|').any(|choice| choice == word))
        })
        .collect();
    if usages.is_empty() {
        return Err(format!(
            "`{}` names no command of its help",
            asked.join(" ")
        ));
    }
    let flags: Vec<&String> = usages
        .iter()
        .flatten()
        .filter(|word| word.starts_with("--"))
        .collect();
    match quoted
        .iter()
        .find(|word| word.starts_with("--") && !flags.contains(word))
    {
        Some(flag) => Err(format!("`{}` takes no `{flag}`", asked.join(" "))),
        None => Ok(()),
    }
}

/// Returns the words of a line in the form of a help: brackets and a lone `|` dropped, and a `...` after a word.
fn tokens(line: &str) -> Vec<String> {
    line.replace(['[', ']'], " ")
        .split_whitespace()
        .filter(|word| *word != "|")
        .map(|word| word.trim_end_matches("...").to_owned())
        .filter(|word| !word.is_empty())
        .collect()
}

/// Returns the program's answer for each line of `lines`, one line each.
fn takes(root: &Path, lines: &str) -> Result<String, Failure> {
    let fails = |why: &str| {
        Failure::new(
            "cargo",
            &format!(
                "the program's reader of its words failed, so no `firstorder` line that a guide quotes was judged: {why}"
            ),
            &format!("run `cargo {TAKES}`, and correct what it says"),
        )
    };
    let mut cargo = Command::new("cargo");
    inside(&mut cargo, root);
    let mut child = cargo
        .args(TAKES.split(' '))
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| fails(&error.to_string()))?;
    // The lines are written beside the reading of the answers, so that neither pipe fills while the other waits.
    let input = child.stdin.take();
    let said = std::thread::scope(|scope| {
        // A reader that ends early closes its pipe: what failed is then said by its exit, its words and the count of its answers, never by the pipe.
        let writer = scope.spawn(move || {
            let wrote = input.map_or(Ok(()), |mut input| input.write_all(lines.as_bytes()));
            wrote.or_else(|error| {
                if error.kind() == std::io::ErrorKind::BrokenPipe {
                    Ok(())
                } else {
                    Err(error)
                }
            })
        });
        let said = child.wait_with_output();
        let wrote = writer
            .join()
            .unwrap_or_else(|_| Err(std::io::Error::other("the writer of the lines stopped")));
        said.and_then(|said| wrote.map(|()| said))
    })
    .map_err(|error| fails(&error.to_string()))?;
    let answers = String::from_utf8_lossy(&said.stdout).into_owned();
    if !said.status.success() || answers.lines().count() != lines.lines().count() {
        return Err(fails(String::from_utf8_lossy(&said.stderr).trim()));
    }
    Ok(answers)
}
