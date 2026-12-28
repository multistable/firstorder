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
/// - with the dead link, the run exits 2, since a tool failed, and still prints its finding, and says on standard error that the program's lines were not judged.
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
        said.exit == Some(2)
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

/// What `guides` could not judge is a failed tool to `verify` too, beside its findings, and a run with one does not say which entry of `known.toml` covers less than it says.
///
/// Scenario: the repository's one check is `guides`; the hub of `docs` links a file that is not there and quotes `firstorder describe`; `known.toml` lists a finding that no fault meets. A whole run is made with a reader of the program that answers, then with one that does not compile, then `--repository` with the broken one.
///
/// Expected behavior:
/// - with the reader that answers, the whole run prints the dead link and that the known entry meets no fault, and exits 1;
/// - with the broken one, each run prints the dead link, says that the reader failed in cargo's words, counts one failed tool, says nothing of the known entry, and exits 2.
#[test]
fn a_reader_that_fails_fails_the_run_of_verify() {
    let check = "[repository.check.guides]\nrun = \"xtask guides --format json\"\nreport = \"own\"\nfix = \"Mend the guide.\"\n";
    let known = "[[known]]\nrule = \"GUIDE-001\"\npath = \"docs/old.md\"\ncount = 1\nreason = \"it is old\"\n";
    let docs = format!("{DOCS}\n`firstorder describe`\n\nSee [it](gone.md).\n");
    let answers = "#!/bin/sh\nwhile read -r words; do echo yes; done\n";
    let broken = "#!/bin/sh\necho 'error: no example `takes`' >&2\nexit 101\n";
    let tree = guides(
        "quoted-verify",
        &[
            ("docs/AGENTS.md", &docs),
            ("cargo", answers),
            ("known.toml", known),
        ],
    );
    tree.write(
        "members.toml",
        &format!("[member.docs]\nholds = \"The prose.\"\n{check}"),
    );
    tree.run("chmod +x cargo");
    tree.run("git add --all");
    // The list of known findings is read against `main`, which is here this commit.
    tree.run("git -c user.name=a -c user.email=a@b commit --quiet --message one");
    tree.run("git update-ref refs/remotes/origin/main HEAD");
    let said = tree.xtask("verify");
    assert!(
        said.exit == Some(1)
            && said.out.contains("[GUIDE-001] docs/AGENTS.md:")
            && said.out.contains("[KNOWN-001] known.toml:1"),
        "{}{}",
        said.out,
        said.err
    );
    tree.write("cargo", broken);
    for run in ["verify", "verify --repository"] {
        let said = tree.xtask(run);
        assert!(
            said.exit == Some(2)
                && said.out.lines().count() == 1
                && said.out.contains("[GUIDE-001] docs/AGENTS.md:")
                && said.err.contains("no example `takes`")
                && said.err.contains("1 finding and 1 failed tool"),
            "{run}: {}{}",
            said.out,
            said.err
        );
    }
}

/// A reader that ends without reading its lines is reported by what it said and how it ended, never by the pipe that it closed.
///
/// Scenario: a stand-in for cargo says why it stops and exits at once, reading nothing; the hub of `docs` quotes more `firstorder` lines than a pipe holds, so that the writer of the lines meets the closed pipe on every machine.
///
/// Expected behavior:
/// - the run exits 2, and its failure holds the stand-in's own words, and no broken pipe.
#[test]
fn a_reader_that_stops_at_once_is_reported_by_its_own_words() {
    let many = format!(
        "Many.\n\n```sh\n{}```\n",
        "firstorder describe\n".repeat(60_000)
    );
    let stops = "#!/bin/sh\necho 'error: no example `takes`' >&2\nexit 101\n";
    let tree = guides("quoted-stops", &[("docs/many.md", &many), ("cargo", stops)]);
    tree.run("chmod +x cargo");
    let said = tree.xtask("guides");
    assert!(
        said.exit == Some(2)
            && said.err.contains("no example `takes`")
            && !said.err.contains("Broken pipe"),
        "{}",
        said.err
    );
}
