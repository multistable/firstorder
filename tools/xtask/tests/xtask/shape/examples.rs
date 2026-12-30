// SPDX-License-Identifier: Apache-2.0
//! The examples that must not compile, each held to its twin.

use crate::tree::{Said, Tree};

/// An example that must not compile, as the lines of an item's doc comment.
const FAILING: &str = "/// ```compile_fail,E0451\n/// b();\n/// ```\n";

/// Returns what the shape says of a repository of one crate, for the test `name`, that holds `files` too, and the repository.
fn shape(name: &str, files: &[(&str, String)]) -> (Tree, Said) {
    let tree = Tree::new(name, "");
    tree.run("git init --quiet");
    tree.write(
        "Cargo.toml",
        "[package]\nname = \"one\"\nedition = \"2024\"\n[lints]\nworkspace = true\n[workspace]\n[workspace.lints]\n",
    );
    tree.write("src/lib.rs", "");
    tree.run("cargo generate-lockfile --offline");
    for (file, text) in files {
        tree.write(file, text);
    }
    let said = tree.xtask("shape");
    (tree, said)
}

/// Returns the comment of an item whose first example is marked `mark`, and whose second, at its sixth line, must not compile.
fn pair(mark: &str) -> String {
    format!("/// What it is:\n/// ```{mark}\n/// a();\n/// ```\n///\n{FAILING}pub struct A;\n")
}

/// An example that must not compile is refused where its doc comment holds no example that compiles.
///
/// Scenario: a file holds such an example beside its twin. Of five others, one holds the example alone; one holds alone an example whose mark says `rust` before it says that it must not compile; and in each of three the twin is marked, as one that must not compile, as one that is passed over, and as one that is no code.
///
/// Expected behavior:
/// - the whole pair is no finding;
/// - each example that must not compile in the other five is one of TEST-030, at the line of its opening fence, the marked twin among them, and there is no other;
/// - each finding says what is wrong, and what `explain` says to do of the rule.
#[test]
fn an_example_that_must_not_compile_has_a_twin() {
    let files = [
        ("whole.rs", pair("")),
        ("alone.rs", format!("/// What it is:\n{FAILING}")),
        ("later.rs", FAILING.replace("```c", "```rust,c")),
        ("failing.rs", pair("compile_fail")),
        ("passed.rs", pair("ignore")),
        ("text.rs", pair("text")),
    ];

    let (tree, said) = shape("examples", &files);

    let places = [
        "[TEST-030] alone.rs:2",
        "[TEST-030] failing.rs:2",
        "[TEST-030] failing.rs:6",
        "[TEST-030] later.rs:1",
        "[TEST-030] passed.rs:6",
        "[TEST-030] text.rs:6",
    ];
    assert_eq!(
        (said.exit, said.placed()),
        (Some(1), places.to_vec()),
        "{}",
        said.err
    );
    let wrong = ": The example must not compile, and its doc comment holds none that compiles, so it would pass whatever stopped it. — fix: ";
    assert!(
        said.out.lines().all(|line| line.contains(wrong)),
        "{}",
        said.out
    );
    tree.says_explained(&said.out, "[TEST-030]", "TEST-030");
}

/// A twin is an example whose mark holds no word but those by which rustdoc compiles it.
///
/// Scenario: one file holds a pair for each word that the mark of a twin may hold, with the twin so marked, and for two of them parted by a comma and by a space. Another holds a pair for a word by which it passes one over, for one by which it does so on some machines alone, for one that is no code, for one that it does not know, and, twice, for a word of each kind together.
///
/// Expected behavior:
/// - each mark of the first kind makes a twin, and none of the second does.
#[test]
fn a_twin_is_marked_by_no_word_that_keeps_it_from_compiling() {
    let whole = [
        "rust",
        "no_run",
        "should_panic",
        "edition2015",
        "edition2018",
        "edition2021",
        "edition2024",
        "rust,no_run",
        "rust no_run",
    ];
    let none = [
        "ignore",
        "ignore-windows",
        "text",
        "Rust",
        "rust,ignore",
        "no_run ignore",
    ];
    let pairs = |marks: &[&str]| marks.iter().copied().map(pair).collect();
    let files = [("whole.rs", pairs(&whole)), ("none.rs", pairs(&none))];

    let (_, said) = shape("examples-marks", &files);

    // Each pair takes nine lines.
    let mut owed: Vec<String> = (0..none.len())
        .map(|above| format!("[TEST-030] none.rs:{}", 9 * above + 6))
        .collect();
    owed.sort();
    assert_eq!(said.placed(), owed, "{}", said.err);
}

/// An example and its twin stand in one unbroken doc comment, whichever kind it is and wherever it stands.
///
/// Scenario: a pair stands in the comment of a file, in a macro, between tildes, in a list, with its twin after the example, and with a twin that is set in and has no fence. Then a twin is parted from its example by an attribute, by a plain comment, by an empty line, by another item and by a comment of the other kind; one stands in a comment of four slashes, which is no doc comment; and one is set in by a space too few to be code. An example stands alone in a module's own comment, and in a file of TypeScript, a planted fault and a judged rule's case.
///
/// Expected behavior:
/// - each pair of the first kind is whole;
/// - each example whose twin is parted from it, is in no doc comment or is no code is a finding at its line, and so is the one alone in a module's comment;
/// - what stands in the last three is not read.
#[test]
fn an_example_and_its_twin_stand_in_one_unbroken_comment() {
    let twin = "/// ```\n/// a();\n/// ```\n";
    let parted = |by: &str| format!("{twin}{by}\n{FAILING}pub struct A;\n");
    let item = pair("");
    let files = [
        ("whole/file.rs", item.replace("///", "//!")),
        (
            "whole/macro.rs",
            format!(
                "macro_rules! a {{\n    () => {{\n        {}    }};\n}}\n",
                item.replace('\n', "\n        ")
            ),
        ),
        ("whole/tildes.rs", item.replace("```", "~~~~")),
        (
            "whole/list.rs",
            item.replace("/// ", "///   ")
                .replacen("///   ", "/// - ", 1),
        ),
        ("whole/after.rs", format!("{FAILING}///\n{twin}")),
        (
            "whole/set-in.rs",
            format!("/// What it is:\n///\n///     a();\n///\n{FAILING}"),
        ),
        ("parted/attribute.rs", parted("#[must_use]")),
        ("parted/plain.rs", parted("// Why.")),
        ("parted/empty.rs", parted("")),
        ("parted/item.rs", parted("pub struct B;")),
        ("parted/kind.rs", parted("//! What it is.")),
        (
            "parted/slashes.rs",
            format!("{}{FAILING}", twin.replace("///", "////")),
        ),
        (
            "parted/shallow.rs",
            format!("/// What it is:\n///\n///    a();\n///\n{FAILING}"),
        ),
        (
            "parted/within.rs",
            format!("mod a {{\n{}}}\n", FAILING.replace("///", "    //!")),
        ),
        ("unread/a.ts", FAILING.to_owned()),
        ("tools/xtask/planted/rust/a.rs", FAILING.to_owned()),
        ("tools/semantic/A-001/a.rs", FAILING.to_owned()),
    ];

    let (_, said) = shape("examples-comments", &files);

    let owed = [
        "[TEST-030] parted/attribute.rs:5",
        "[TEST-030] parted/empty.rs:5",
        "[TEST-030] parted/item.rs:5",
        "[TEST-030] parted/kind.rs:5",
        "[TEST-030] parted/plain.rs:5",
        "[TEST-030] parted/shallow.rs:5",
        "[TEST-030] parted/slashes.rs:4",
        "[TEST-030] parted/within.rs:2",
    ];
    assert_eq!(said.placed(), owed.to_vec(), "{}", said.err);
}

/// An example is passed over where every line of its comment is set in by five spaces or by a tab: one space is taken off each, and what is left is read as code with no mark.
///
/// Scenario: each of three files holds an example that must not compile, alone in its comment, whose every line is set in by four spaces, by five and by a tab.
///
/// Expected behavior:
/// - the one that is set in by four spaces is a finding at its line, and neither of the others is.
#[test]
fn an_example_set_in_by_five_spaces_or_a_tab_is_passed_over() {
    let alone = |indent: &str| FAILING.replace("/// ", &format!("///{indent}"));
    let files = [
        ("four.rs", alone("    ")),
        ("five.rs", alone("     ")),
        ("tab.rs", alone("\t")),
    ];

    let (_, said) = shape("examples-set-in", &files);

    assert_eq!(said.placed(), ["[TEST-030] four.rs:1"], "{}", said.err);
}
