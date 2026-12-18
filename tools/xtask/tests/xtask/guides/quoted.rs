// SPDX-License-Identifier: Apache-2.0
//! The judgements of GUIDE-008 that its first cases do not reach alone: how a quoted line is read, what is refused in it and why, and how the program's reader is run.

use super::{DOCS, guides};

/// Returns the exit of `cargo xtask guides` over a hub of `docs` that quotes `lines` in a code block, and what it printed.
fn quoting(name: &str, lines: &str) -> (Option<i32>, String) {
    let docs = format!("{DOCS}\n```sh\n{lines}\n```\n");
    let said = guides(name, &[("docs/AGENTS.md", &docs)]).xtask("guides");
    (said.exit, said.out)
}

/// A quoted line of the tool is read after its prompt and up to the shell's end of a command, and each of its refusals says what is wrong.
///
/// Scenario: in turn, a code block quotes `$ cargo xtask nosuch`; `cargo xtask verify [--member <name> | --nosuch]`; `cargo xtask ci`, a name whose help gives a word and no value after it; `cargo xtask <command>`; `cargo xtask map|shape`; `cargo xtask nosuch ...`.
///
/// Expected behavior:
/// - each is one finding of `GUIDE-008`, which says, in turn: no command; no `--nosuch`; no command; a placeholder where a command's name belongs; a choice where one name belongs; and `nosuch`, with no space after it.
#[test]
fn a_quoted_line_is_read_whole_and_refused_in_its_own_words() {
    for (name, line, says) in [
        (
            "quoted-prompt",
            "$ cargo xtask nosuch",
            "`nosuch` is no command",
        ),
        (
            "quoted-bracket",
            "cargo xtask verify [--member <name> | --nosuch]",
            "takes no `--nosuch`",
        ),
        ("quoted-word", "cargo xtask ci", "is no command of the tool"),
        (
            "quoted-placeholder",
            "cargo xtask <command>",
            "a placeholder stands where a command's name belongs",
        ),
        (
            "quoted-choice",
            "cargo xtask map|shape",
            "`map|shape` is a choice where one command's name belongs",
        ),
        (
            "quoted-dots",
            "cargo xtask nosuch ...",
            "`nosuch` names no command of its help",
        ),
    ] {
        let (exit, out) = quoting(name, line);
        assert!(
            exit == Some(1)
                && out.lines().count() == 1
                && out.starts_with("[GUIDE-008] docs/AGENTS.md:8")
                && out.contains(says),
            "{name}: {out}"
        );
    }
}

/// The program's reader is run once, fed beside the reading of its answers, and its failure leaves what was read without it.
///
/// Scenario: a stand-in for cargo answers each line as it reads it; in turn, a page quotes `firstorder` alone and twenty thousand `firstorder describe` lines; the stand-in answers every line and ends with a failure; it fails while the hub of `docs` also links a file that is not there.
///
/// Expected behavior:
/// - `firstorder` alone is no quoted command, and the twenty thousand lines are judged and pass, with no wait on a full pipe;
/// - a reader that ends with a failure fails the run with exit 2;
/// - with the dead link, the run exits 1 and prints its finding, and says on standard error that the program's lines were not judged.
#[test]
fn the_program_is_asked_beside_its_answers() {
    let answers = "#!/bin/sh\nwhile read -r words; do echo yes; done\n";
    let many = format!(
        "Many.\n\n`firstorder`\n\n```sh\n{}```\n",
        "firstorder describe\n".repeat(20_000)
    );
    let tree = guides(
        "quoted-many",
        &[("docs/many.md", &many), ("cargo", answers)],
    );
    tree.run("chmod +x cargo");
    let said = tree.xtask("guides");
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
    let docs = format!("{DOCS}\n`firstorder describe`\n");
    let failing = "#!/bin/sh\nwhile read -r words; do echo yes; done\nexit 1\n";
    let tree = guides(
        "quoted-failing",
        &[("docs/AGENTS.md", &docs), ("cargo", failing)],
    );
    tree.run("chmod +x cargo");
    assert_eq!(tree.xtask("guides").exit, Some(2));
    let dead = format!("{docs}\nSee [it](gone.md).\n");
    let broken = "#!/bin/sh\necho 'error: no example `takes`' >&2\nexit 101\n";
    let tree = guides(
        "quoted-kept",
        &[("docs/AGENTS.md", &dead), ("cargo", broken)],
    );
    tree.run("chmod +x cargo");
    let said = tree.xtask("guides");
    assert!(
        said.exit == Some(1)
            && said.out.starts_with("[GUIDE-001] docs/AGENTS.md:9")
            && said
                .err
                .contains("no `firstorder` line that a guide quotes was judged")
            && said.err.contains("no example `takes`"),
        "{}{}",
        said.out,
        said.err
    );
}
