// SPDX-License-Identifier: Apache-2.0
//! The tests of the words of `## Language` (`WORD-002`, `WORD-003`) and of the commands that a guide quotes (`GUIDE-008`).

use super::{guides, planted};

/// A hub of `docs` whose `## Language` owns what `owns` lists, and says `more` after.
fn speaking(owns: &str, more: &str) -> String {
    format!("The prose.\n\n## Language\n\nOwns:\n\n{owns}\n{more}")
}

/// The root's hub, with its map, whose `## Language` owns what `owns` lists.
fn root(owns: &str) -> String {
    format!(
        "The repository.\n\n## Map\n\n<!-- begin generated map -->\n- [`docs/`](docs/AGENTS.md): the prose.\n<!-- end generated map -->\n\n## Language\n\nOwns:\n\n{owns}\n"
    )
}

/// A word has one owner, a qualifier is part of it, a command's name in code is a word, and a section that is not in the form is refused.
///
/// Scenario: the hubs of `docs` and of the root both own `page`; then they own `role (of a column)` and `role (of a person)`, and `docs` owns `` `describe` `` in bold; then, in turn, an item opens with no bold word, an `Owns:` has no list, and a section has no statement.
///
/// Expected behavior:
/// - `page` is a finding of `WORD-003` at each owner;
/// - the qualified words and the command are none;
/// - each form that is not read is one finding of `WORD-003` at its line.
#[test]
fn a_word_has_one_owner() {
    let (root_page, docs_page) = (
        root("- **page**: a page."),
        speaking("- **Page**: a page.", ""),
    );
    let twice = [
        ("AGENTS.md", root_page.as_str()),
        ("docs/AGENTS.md", docs_page.as_str()),
    ];
    assert_eq!(
        planted("words-twice", &twice),
        ["[WORD-003] AGENTS.md:13", "[WORD-003] docs/AGENTS.md:7"]
    );
    let docs = speaking(
        "- **role (of a person)**: who.\n- **`describe`**: the command.",
        "",
    );
    let column = root("- **role (of a column)**: what.");
    let qualified = [
        ("AGENTS.md", column.as_str()),
        ("docs/AGENTS.md", docs.as_str()),
    ];
    let said = guides("words-qualified", &qualified).xtask("guides");
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
    let site = root("- **site**: the site.");
    for (name, docs, place) in [
        (
            "words-plain",
            speaking("- page: a page.", ""),
            "docs/AGENTS.md:7",
        ),
        (
            "words-unlisted",
            "The prose.\n\n## Language\n\nOwns:\n\nNever says: lane.\n".to_owned(),
            "docs/AGENTS.md:5",
        ),
        (
            "words-unstated",
            "The prose.\n\n## Language\n\nNever says: lane.\n".to_owned(),
            "docs/AGENTS.md:3",
        ),
    ] {
        let more = [
            ("AGENTS.md", site.as_str()),
            ("docs/AGENTS.md", docs.as_str()),
        ];
        assert_eq!(
            planted(name, &more),
            [format!("[WORD-003] {place}")],
            "{name}"
        );
    }
}

/// A code name under `## Language` is the code's: the part's own for what it owns, any source's for what it reads, and none for what it keeps out.
///
/// Scenario: the hub of `docs` owns `GENERATORS`, which a source of `docs/` holds, `Missing_Name`, which only a comment holds, and `Far_Name`, which only a source of `crates/` holds; it reads `Lost_Name`, which only a test holds, and `Far_Name`; and it never says `Kept_Out`.
///
/// Expected behavior:
/// - `Missing_Name`, `Far_Name` where it is owned, and `Lost_Name` are findings of `WORD-002`; `Far_Name` where it is read, from the whole repository, and the others are none.
#[test]
fn a_code_name_is_the_codes() {
    let docs = speaking(
        "- **generators**: `GENERATORS`, the list.\n- **missing**: `Missing_Name`.\n- **far**: `Far_Name`.",
        "\nReads from: `Lost_Name` and `Far_Name`.\n\nNever says: `Kept_Out`.\n",
    );
    let found = planted(
        "words-names",
        &[
            ("docs/AGENTS.md", &docs),
            ("crates/a.rs", "fn Far_Name() {}\n"),
            (
                "docs/gen.rs",
                "const GENERATORS: u8 = 1;\n// Missing_Name\n",
            ),
            ("crates/tests/a.rs", "fn Lost_Name() {}\n"),
        ],
    );
    assert_eq!(
        found,
        [
            "[WORD-002] docs/AGENTS.md:8",
            "[WORD-002] docs/AGENTS.md:9",
            "[WORD-002] docs/AGENTS.md:11"
        ]
    );
}

/// A command that a guide quotes is one that its program takes.
///
/// Scenario: the hub of `docs` quotes `cargo xtask nosuch`, `cargo xtask guides` and `cargo xtask`; then `firstorder nosuch` and `firstorder describe`, which a stand-in for cargo answers as the program's reader would; then the program's reader cannot be built.
///
/// Expected behavior:
/// - `cargo xtask nosuch` and `firstorder nosuch` are each a finding of `GUIDE-008`, and the others none;
/// - a reader that cannot be built fails the run with exit 2, in cargo's words.
#[test]
fn a_quoted_command_is_one_that_its_program_takes() {
    let docs = format!(
        "{}\n- `cargo xtask nosuch`, `cargo xtask guides` and `cargo xtask`.\n",
        super::DOCS
    );
    assert_eq!(
        planted("commands-xtask", &[("docs/AGENTS.md", &docs)]),
        ["[GUIDE-008] docs/AGENTS.md:7"]
    );
    let cargo = "#!/bin/sh\nwhile read -r words; do if [ \"$words\" = describe ]; then echo yes; else echo \"no \\`$words\\` is no command\"; fi; done\n";
    let docs = format!(
        "{}\n```sh\nfirstorder nosuch\n$ firstorder describe  # says what it is\n```\n",
        super::DOCS
    );
    let tree = guides(
        "commands-program",
        &[("docs/AGENTS.md", &docs), ("cargo", cargo)],
    );
    tree.run("chmod +x cargo");
    let said = tree.xtask("guides");
    assert_eq!(said.exit, Some(1), "{}", said.err);
    assert!(
        said.out
            .starts_with("[GUIDE-008] docs/AGENTS.md:8: `firstorder nosuch`")
            && said.out.lines().count() == 1,
        "{}",
        said.out
    );
    tree.write(
        "cargo",
        "#!/bin/sh\necho 'error: no example `takes`' >&2\nexit 101\n",
    );
    let said = tree.xtask("guides");
    assert!(
        said.exit == Some(2) && said.err.contains("no example `takes`"),
        "{}",
        said.err
    );
}

/// A context's page and the hub of its folder are one owner; any other two are two.
///
/// Scenario: `crates/map.toml` names the context `flow`; its page `docs/spec/flow.md` and the hub of `crates/contexts/flow` both own `card`; then the page and the hub of `crates/other`, which is no context's, both own it.
///
/// Expected behavior:
/// - the first is no finding; the second is a finding of `WORD-003` at each.
#[test]
fn a_context_and_its_page_are_one_owner() {
    let owns = |first: &str| format!("{first}\n\n## Language\n\nOwns:\n\n- **card**: a card.\n");
    let (page, hub, other) = (owns("# Flow"), owns("The flow."), owns("The other."));
    let map = "rows = []\n\n[context.flow]\n";
    let tree = guides(
        "words-context",
        &[
            ("crates/map.toml", map),
            ("docs/spec/flow.md", &page),
            ("crates/contexts/flow/AGENTS.md", &hub),
        ],
    );
    tree.xtask("gen");
    let said = tree.xtask("guides");
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
    let tree = guides(
        "words-other",
        &[
            ("crates/map.toml", map),
            ("docs/spec/flow.md", &page),
            ("crates/other/AGENTS.md", &other),
        ],
    );
    tree.xtask("gen");
    let said = tree.xtask("guides");
    let found: Vec<&str> = said
        .out
        .lines()
        .map(|line| line.split(": ").next().unwrap_or_default())
        .collect();
    assert_eq!(
        found,
        [
            "[WORD-003] crates/other/AGENTS.md:7",
            "[WORD-003] docs/spec/flow.md:7"
        ],
        "{}",
        said.out
    );
}

/// The parts of a `## Language` are those of the form, in their order.
///
/// Scenario: the hub of `docs` holds, after `Owns`, a paragraph that opens no part; then `Never says` before `Reads from`.
///
/// Expected behavior:
/// - each is one finding of `WORD-003`, at the paragraph.
#[test]
fn the_parts_are_known_and_in_order() {
    let unknown = speaking("- **page**: a page.", "\nSome prose.\n");
    assert_eq!(
        planted("words-unknown", &[("docs/AGENTS.md", &unknown)]),
        ["[WORD-003] docs/AGENTS.md:9"]
    );
    let order = speaking(
        "- **page**: a page.",
        "\nNever says: lane.\n\nReads from: nothing.\n",
    );
    assert_eq!(
        planted("words-order", &[("docs/AGENTS.md", &order)]),
        ["[WORD-003] docs/AGENTS.md:11"]
    );
}

/// A quoted line in the form of the tool's help is held to its help, and a shell's end of a command ends what is read.
///
/// Scenario: a page of `docs` quotes, in a code block, each usage line that `cargo xtask` prints, `cargo xtask land` alone and with `<number> --check`, and `cargo xtask guides` before `| grep --nosuch`, `; echo x` and `&& echo x`; then `cargo xtask <command>`; then `cargo xtask verify --member <name> --nosuch`; then `cargo xtask land <number> --nosuch`.
///
/// Expected behavior:
/// - the first block passes; each of the other three is one finding of `GUIDE-008`.
#[test]
fn a_line_in_the_helps_form_is_held_to_it() {
    let help = guides("commands-help", &[]).xtask("");
    let usages: Vec<&str> = help
        .out
        .lines()
        .filter(|line| line.starts_with("cargo xtask"))
        .collect();
    assert!(usages.len() > 10, "{}", help.out);
    let block = format!(
        "Usage.\n\n```sh\n{}\ncargo xtask land\ncargo xtask land <number> --check\ncargo xtask guides | grep --nosuch\ncargo xtask guides; echo x\ncargo xtask guides && echo x\n```\n",
        usages.join("\n")
    );
    let said = guides("commands-usages", &[("docs/usage.md", &block)]).xtask("guides");
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
    for (name, line) in [
        ("commands-placeholder", "cargo xtask <command>"),
        (
            "commands-flag",
            "cargo xtask verify --member <name> --nosuch",
        ),
    ] {
        let docs = format!("{}\n`{line}`\n", super::DOCS);
        assert_eq!(
            planted(name, &[("docs/AGENTS.md", &docs)]),
            ["[GUIDE-008] docs/AGENTS.md:7"],
            "{name}"
        );
    }
}

/// The program's reader answers each line once.
///
/// Scenario: the hub of `docs` quotes two `firstorder` lines, and a stand-in for cargo answers one.
///
/// Expected behavior:
/// - the run fails with exit 2.
#[test]
fn a_reader_that_answers_too_few_lines_fails() {
    let docs = format!("{}\n`firstorder a` and `firstorder b`\n", super::DOCS);
    let tree = guides(
        "commands-count",
        &[
            ("docs/AGENTS.md", &docs),
            ("cargo", "#!/bin/sh\necho yes\n"),
        ],
    );
    tree.run("chmod +x cargo");
    let said = tree.xtask("guides");
    assert_eq!(said.exit, Some(2), "{}{}", said.out, said.err);
}

/// An item's word is that of the outer item, whatever it nests.
///
/// Scenario: the root's hub owns `lane` and `ghost`; the hub of `docs` owns `lane` in an item with a plain item nested in it; then it lists a plain item with `**ghost**:` nested in it.
///
/// Expected behavior:
/// - the first is `lane` owned twice, a finding of `WORD-003` at each owner, and no other;
/// - the second is one finding of `WORD-003`, at the plain item, and `ghost` has one owner.
#[test]
fn a_nested_item_is_the_outer_items() {
    let root = root("- **lane**: a lane.\n- **ghost**: a ghost.");
    let lane = speaking("- **lane**: a lane.\n  - a plain note.", "");
    assert_eq!(
        planted(
            "words-nested",
            &[("AGENTS.md", &root), ("docs/AGENTS.md", &lane)]
        ),
        ["[WORD-003] AGENTS.md:13", "[WORD-003] docs/AGENTS.md:7"]
    );
    let ghost = speaking("- a plain item.\n  - **ghost**: a ghost.", "");
    assert_eq!(
        planted(
            "words-ghost",
            &[("AGENTS.md", &root), ("docs/AGENTS.md", &ghost)]
        ),
        ["[WORD-003] docs/AGENTS.md:7"]
    );
}

/// Each judgement of the form is held: a part is named by its opening word alone, an owned word has its colon, an `Owns:` at the end of the text owes its list, and only the first `## Language` is read.
///
/// Scenario: in turn, the hub of `docs` holds, after `Owns`, a paragraph that names `Never says` inside it; one that opens with `Ownsership`; an item `**page** a page.`; `Owns:` as its last line; and a second `## Language`, whose paragraph opens no part.
///
/// Expected behavior:
/// - each of the first four is one finding of `WORD-003` at its line, and `Ownsership`'s says that it opens no part;
/// - the last is a finding of `GUIDE-003` for the section that stands twice, and none of `WORD-003`.
#[test]
fn each_judgement_of_the_form_is_held() {
    let owns = "The prose.\n\n## Language\n\nOwns: no word.\n\n";
    for (name, docs, place) in [
        (
            "words-inside",
            format!("{owns}A note on what Never says holds.\n"),
            "docs/AGENTS.md:7",
        ),
        (
            "words-ownsership",
            format!("{owns}Ownsership of words.\n"),
            "docs/AGENTS.md:7",
        ),
        (
            "words-colon",
            speaking("- **page** a page.", ""),
            "docs/AGENTS.md:7",
        ),
        (
            "words-last",
            "The prose.\n\n## Language\n\nOwns:\n".to_owned(),
            "docs/AGENTS.md:5",
        ),
    ] {
        assert_eq!(
            planted(name, &[("docs/AGENTS.md", &docs)]),
            [format!("[WORD-003] {place}")],
            "{name}"
        );
    }
    let twice = format!("{owns}## Language\n\nSome prose.\n");
    assert_eq!(
        planted("words-second", &[("docs/AGENTS.md", &twice)]),
        ["[GUIDE-003] docs/AGENTS.md:7"]
    );
    // "Ownsership" is read as no part, and not as `Owns` in another form.
    let ownsership = format!("{owns}Ownsership of words.\n");
    let said = guides("words-ownsership-said", &[("docs/AGENTS.md", &ownsership)]).xtask("guides");
    assert!(
        said.out
            .contains("This paragraph opens no part of a `## Language`"),
        "{}",
        said.out
    );
}
