// SPDX-License-Identifier: Apache-2.0
//! The tests of `cargo xtask guides`: each rule of guides refuses its planted fault, and passes a tree that keeps it.

use crate::tree::Tree;

mod held;
mod quoted;
mod unread;
mod words;

/// The settings of the tests: small budgets, so that a fault is a few lines.
pub(super) const SETTINGS: &str = r#"
[budget]
root = { lines = 20, tokens = 400 }
language = { lines = 30, tokens = 600 }
hub = { lines = 10, tokens = 200 }
headroom = 2
chain = 500
index = 12
reference = 8
pattern = 8
card = 4

[hubs]
owed = ["."]
sections = ["Rules", "Map", "Language", "Commands", "Pointers"]
"#;

/// The root's hub, with the map that `gen` writes.
pub(super) const ROOT: &str = "The repository.\n\n## Map\n\n<!-- begin generated map -->\n- [`docs/`](docs/AGENTS.md): the prose.\n<!-- end generated map -->\n\n## Language\n\nOwns: no word.\n";

/// The hub of `docs`, whose first line is the member's.
pub(super) const DOCS: &str =
    "The prose.\n\n## Rules\n\n- A rule, held by `ONE-001`, over [the crates](../crates/).\n";

/// A skill's index, which links its one reference.
pub(super) const SKILL: &str =
    "---\nname: writing\ndescription: How to write.\n---\n\nRead [the form](references/form.md).\n";

/// Returns a repository whose guides keep every rule, with `more` files written over it.
pub(super) fn guides(name: &str, more: &[(&str, &str)]) -> Tree {
    let tree = Tree::new(name, "[member.docs]\nholds = \"The prose.\"\n");
    tree.run("git init --quiet --initial-branch main");
    for (path, text) in [
        ("tools/xtask/guides.toml", SETTINGS),
        (
            "tools/xtask/rules.toml",
            "[ONE-001]\nrule = \"One.\"\n[GUIDE-001]\nrule = \"Links.\"\n",
        ),
        (
            "README.md",
            "See [the prose](docs/) and [the root's hub](AGENTS.md).\n",
        ),
        ("crates/map.toml", "rows = []\n"),
        ("Cargo.toml", "[workspace]\nmembers = []\n"),
        ("AGENTS.md", ROOT),
        ("docs/AGENTS.md", DOCS),
        (".agents/skills/writing/SKILL.md", SKILL),
        (".agents/skills/writing/references/form.md", "The form.\n"),
        (".claude/rules/one.md", "A card.\n"),
    ]
    .iter()
    .chain(more)
    {
        tree.write(path, text);
    }
    tree.run("git add --all");
    tree
}

/// Returns the exit of `cargo xtask guides`, and the rule and place of each line it printed.
fn found(tree: &Tree) -> (Option<i32>, Vec<String>) {
    let said = tree.xtask("guides");
    let places = said
        .out
        .lines()
        .map(|line| line.split(": ").next().unwrap_or_default().to_owned());
    (said.exit, places.collect())
}

/// Returns the findings of a repository with `more` written over the one that keeps every rule.
pub(super) fn planted(name: &str, more: &[(&str, &str)]) -> Vec<String> {
    let (exit, places) = found(&guides(name, more));
    assert_eq!(exit, Some(1), "{places:?}");
    places
}

/// A repository whose guides keep every rule passes.
///
/// Scenario: a root's hub with its map, a member's hub, a skill with its reference, and a card.
///
/// Expected behavior:
/// - it exits 0, and prints nothing.
#[test]
fn guides_that_keep_every_rule_pass() {
    let tree = guides("guides-clean", &[]);
    let said = tree.xtask("guides");
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
}

/// What a guide names is there: a link leads to a file of the repository, a rule id is a rule, and every hub is reached from the root's.
///
/// Scenario: the hub of `docs` links a file that is not there and a place above the repository, and names a rule that is not one; a hub stands in a folder that no hub links.
///
/// Expected behavior:
/// - each is a finding of `GUIDE-001`, at its line.
#[test]
fn a_dead_link_is_refused() {
    let docs = format!("{DOCS}\nSee [the guide](guide.md), [above](../../x.md) and `ONE-002`.\n");
    let found = planted(
        "guides-links",
        &[
            ("docs/AGENTS.md", &docs),
            ("docs/lost/AGENTS.md", "Lost.\n"),
        ],
    );
    assert!(
        found.contains(&"[GUIDE-001] docs/lost/AGENTS.md:1".to_owned()),
        "{found:?}"
    );
    assert_eq!(
        found
            .iter()
            .filter(|one| one.as_str() == "[GUIDE-001] docs/AGENTS.md:7")
            .count(),
        3,
        "{found:?}"
    );
}

/// A design rule that a guide names is one that the design system's index lists.
///
/// Scenario: the hub of `docs` names a design rule that the index lists, and on another line one that it does not; first with no index in the checkout, then with an index in the generator's shape.
///
/// Expected behavior:
/// - with no index, each is a finding of `GUIDE-001` at its line, which says that the checkout holds no index;
/// - with the index, the one that it does not list alone is, and says so.
#[test]
fn a_design_rule_that_the_index_does_not_list_is_refused() {
    let docs = format!("{DOCS}\nAs `DS-RANGE-001` says.\nAs DS-RANGE-099 says.\n");
    let index = [("docs/AGENTS.md", &*docs)];
    let tree = guides("guides-designs", &index);
    let absent = tree.xtask("guides");
    tree.write(
        "ui/design-system/design-rules.md",
        include_str!("../design-rules.md"),
    );

    let listed = tree.xtask("guides");

    assert_eq!(absent.exit, Some(1), "{}", absent.err);
    let lines: Vec<&str> = absent.out.lines().collect();
    let place = |line: &str| line.split(": ").next().unwrap_or_default().to_owned();
    // A guide's words are read before its code, so the findings come in that order.
    let mut places: Vec<String> = lines.iter().map(|line| place(line)).collect();
    places.sort();
    let at = [
        "[GUIDE-001] docs/AGENTS.md:7",
        "[GUIDE-001] docs/AGENTS.md:8",
    ];
    assert_eq!(places, at, "{}", absent.out);
    let why = "names a design rule, and `ui/design-system/design-rules.md`, the index of the design rules, is not in this checkout.";
    assert!(
        lines.iter().all(|line| line.contains(why)),
        "{}",
        absent.out
    );
    let said = "[GUIDE-001] docs/AGENTS.md:8: `DS-RANGE-099` is no design rule of `ui/design-system/design-rules.md`. — fix: ";
    assert_eq!(listed.exit, Some(1), "{}", listed.err);
    assert!(listed.out.starts_with(said), "{}", listed.out);
    assert_eq!(listed.out.lines().count(), 1, "{}", listed.out);
}

/// A hub stays within its class's budget, and the hubs above it within the chain's.
///
/// Scenario: the hub of `docs` holds eleven lines, where a hub holds ten; then the chain is given fewer tokens than the root's and `docs`' hubs hold.
///
/// Expected behavior:
/// - each is a finding of `GUIDE-002` at the hub.
#[test]
fn an_oversized_hub_is_refused() {
    let long = format!("{DOCS}{}", "- More.\n".repeat(6));
    assert_eq!(
        planted("guides-long", &[("docs/AGENTS.md", &long)]),
        ["[GUIDE-002] docs/AGENTS.md:1"]
    );
    let tight = SETTINGS.replace("chain = 500", "chain = 40");
    let found = planted("guides-chain", &[("tools/xtask/guides.toml", &tight)]);
    assert!(
        found.contains(&"[GUIDE-002] docs/AGENTS.md:1".to_owned()),
        "{found:?}"
    );
}

/// A hub is where it is owed, in its form, with the lines that `gen` writes, and no `CLAUDE.md` stands beside it.
///
/// Scenario: in turn, the hub of `docs` is taken away; it opens with a title; it holds a section of another name, its sections out of order, `## Language` that the settings do not give it, and raw HTML; its first line is not the member's; a `CLAUDE.md` stands beside it.
///
/// Expected behavior:
/// - each is a finding of `GUIDE-003`, the last of `GUIDE-009`, at its line; the last says what `explain GUIDE-009` says to do.
#[test]
fn a_hub_out_of_its_form_is_refused() {
    let owed = SETTINGS.replace("owed = [\".\"]", "owed = [\".\", \"docs\"]");
    let tree = guides("guides-owed", &[("tools/xtask/guides.toml", &owed)]);
    tree.run("git rm --quiet --force docs/AGENTS.md");
    assert!(
        found(&tree)
            .1
            .contains(&"[GUIDE-003] docs/AGENTS.md:1".to_owned())
    );
    for (name, docs, place) in [
        ("guides-title", "The prose.\n\n# Docs\n", "docs/AGENTS.md:3"),
        (
            "guides-notes",
            "The prose.\n\n## Notes\n",
            "docs/AGENTS.md:3",
        ),
        (
            "guides-order",
            "The prose.\n\n## Pointers\n\n## Rules\n",
            "docs/AGENTS.md:5",
        ),
        (
            "guides-twice",
            "The prose.\n\n## Rules\n\n## Rules\n",
            "docs/AGENTS.md:5",
        ),
        (
            "guides-html",
            "The prose.\n\n<b>bold</b>\n",
            "docs/AGENTS.md:3",
        ),
        ("guides-stale", "Something else.\n", "docs/AGENTS.md:1"),
    ] {
        assert_eq!(
            planted(name, &[("docs/AGENTS.md", docs)]),
            [format!("[GUIDE-003] {place}")],
            "{name}"
        );
    }
    let beside = guides("guides-beside", &[("docs/CLAUDE.md", "More.\n")]);
    let said = beside.xtask("guides");
    assert_eq!(
        found(&beside),
        (Some(1), vec!["[GUIDE-009] docs/CLAUDE.md:1".to_owned()])
    );
    beside.says_explained(&said.out, "[GUIDE-009]", "GUIDE-009");
}

/// A skill names its folder and says what it is for, links each reference, and each guide that is no hub is within its lines.
///
/// Scenario: in turn, a skill's front matter names another folder and has no description; a second reference is linked by no index; a card holds five lines, where a card holds four.
///
/// Expected behavior:
/// - each is a finding of `GUIDE-004`.
#[test]
fn a_skill_out_of_its_form_is_refused() {
    let named = "---\nname: other\n---\n\nRead [the form](references/form.md).\n";
    let found = planted(
        "guides-front",
        &[(".agents/skills/writing/SKILL.md", named)],
    );
    assert_eq!(found, ["[GUIDE-004] .agents/skills/writing/SKILL.md:1"; 2]);
    let unlinked = planted(
        "guides-unlinked",
        &[(".agents/skills/writing/references/more.md", "More.\n")],
    );
    assert_eq!(
        unlinked,
        ["[GUIDE-004] .agents/skills/writing/references/more.md:1"]
    );
    let card = planted(
        "guides-card",
        &[(".claude/rules/one.md", "1\n2\n3\n4\n5\n")],
    );
    assert_eq!(card, ["[GUIDE-004] .claude/rules/one.md:1"]);
}

/// The map's marks are each once, in order, under `## Map`, on lines of their own outside a code block, and `gen` writes no map where they are not.
///
/// Scenario: in turn, the root's hub loses its end mark and gains a stale line; has its marks swapped; holds its marks in a code block; holds them under another section. Then `gen` runs over the swapped marks, and over a hub whose first line is stale.
///
/// Expected behavior:
/// - each is one finding of `GUIDE-003` at the hub's `## Map`, or at its first line where there is no `## Map`;
/// - `gen` exits 2 over the swapped marks and names the hub, writing nothing; over the stale line it writes the member's line back.
#[test]
fn a_map_whose_marks_are_not_in_place_is_refused() {
    let begin = "<!-- begin generated map -->";
    let end = "<!-- end generated map -->";
    let stale = format!(
        "The repository.\n\n## Map\n\n{begin}\n- [`docs/`](docs/AGENTS.md): the prose.\n- [`old/`](docs/): gone.\n"
    );
    let swapped = format!("The repository.\n\n## Map\n\n{end}\n{begin}\n");
    let fenced = format!("The repository.\n\n## Map\n\n```\n{begin}\n{end}\n```\n");
    let other = format!("The repository.\n\n## Rules\n\n{begin}\n{end}\n");
    for (name, root, place) in [
        ("guides-unended", stale.as_str(), "AGENTS.md:3"),
        ("guides-swapped", &swapped, "AGENTS.md:3"),
        ("guides-fenced", &fenced, "AGENTS.md:3"),
        ("guides-nomap", &other, "AGENTS.md:1"),
    ] {
        let found = planted(name, &[("AGENTS.md", root)]);
        assert!(
            found.contains(&format!("[GUIDE-003] {place}")),
            "{name}: {found:?}"
        );
    }
    let tree = guides("guides-gen-swapped", &[("AGENTS.md", &swapped)]);
    let said = tree.xtask("gen");
    assert!(
        said.exit == Some(2)
            && said
                .err
                .contains("writes no generated lines into `AGENTS.md`"),
        "{}",
        said.err
    );
    assert_eq!(tree.read("AGENTS.md"), swapped);
    let tree = guides(
        "guides-gen",
        &[("docs/AGENTS.md", "Something else.\n\n## Rules\n")],
    );
    tree.xtask("gen");
    assert_eq!(tree.read("docs/AGENTS.md"), "The prose.\n\n## Rules\n");
}

/// A rule id is held only where its family is a rule's, in prose and in code.
///
/// Scenario: the hub of `docs` says, in prose, `SHA-256`, `UTF-016` and `GUIDE-099`, where the rules hold `ONE-001` and `GUIDE-001`.
///
/// Expected behavior:
/// - one finding of `GUIDE-001`, for `GUIDE-099`; the other two are words.
#[test]
fn a_word_with_an_ids_form_is_no_id() {
    let docs = format!("{DOCS}\nHashed by SHA-256, read as UTF-016, held by GUIDE-099.\n");
    let found = guides("guides-families", &[("docs/AGENTS.md", &docs)]);
    let said = found.xtask("guides");
    assert_eq!(said.out.lines().count(), 1, "{}", said.out);
    assert!(said.out.contains("`GUIDE-099` is no rule"), "{}", said.out);
}

/// Each budget's two halves, its classes and its margin, and each guide's limit of lines, are held.
///
/// Scenario: in turn, the hub of `docs` holds one line of 900 characters; it holds 15 lines with `## Language`, which its class allows, and then without; the root's hub holds 21 lines; the hub of `docs` holds 10 lines, which a hub that the change did not grow may hold and one that it grew may not; and an index, a reference, a pattern and a card each hold one line past their limit.
///
/// Expected behavior:
/// - each past its limit is one finding of `GUIDE-002` for a hub, or of `GUIDE-004` for another guide, and each within it none.
#[test]
fn each_budget_is_held_whole() {
    let wide = format!("The prose.\n\n## Rules\n\n- {}\n", "word ".repeat(180));
    assert_eq!(
        planted("guides-tokens", &[("docs/AGENTS.md", &wide)]),
        ["[GUIDE-002] docs/AGENTS.md:1"]
    );
    let speaking = format!(
        "The prose.\n\n## Language\n\nOwns: no word.\n\n{}",
        "- A word.\n".repeat(11)
    );
    let tree = guides("guides-class", &[("docs/AGENTS.md", &speaking)]);
    assert_eq!(found(&tree), (Some(0), Vec::new()));
    let plain = speaking.replace("## Language", "## Rules");
    assert_eq!(
        planted("guides-plain", &[("docs/AGENTS.md", &plain)]),
        ["[GUIDE-002] docs/AGENTS.md:1"]
    );
    let root = format!("{ROOT}{}", "\n".repeat(15));
    assert_eq!(
        planted("guides-root", &[("AGENTS.md", &root)]),
        ["[GUIDE-002] AGENTS.md:1"]
    );
    let ten = format!("{DOCS}{}", "- More.\n".repeat(5));
    let tree = guides("guides-margin", &[("docs/AGENTS.md", &ten)]);
    tree.run("git -c user.name=a -c user.email=a@b commit --quiet --message base");
    tree.run("git update-ref refs/remotes/origin/main HEAD");
    assert_eq!(found(&tree), (Some(0), Vec::new()));
    tree.write("docs/AGENTS.md", &ten);
    tree.run("git -c user.name=a -c user.email=a@b commit --quiet --allow-empty --message same");
    tree.write(
        "docs/AGENTS.md",
        &format!("{DOCS}{}", "- More.\n".repeat(4)),
    );
    tree.run("git -c user.name=a -c user.email=a@b commit --quiet --all --message smaller");
    tree.run("git update-ref refs/remotes/origin/main HEAD");
    tree.write("docs/AGENTS.md", &ten);
    tree.run("git add --all");
    assert_eq!(
        found(&tree),
        (Some(1), vec!["[GUIDE-002] docs/AGENTS.md:1".to_owned()])
    );
    let index = format!("{SKILL}{}", "More.\n".repeat(7));
    for (name, path, text) in [
        ("guides-index", ".agents/skills/writing/SKILL.md", index),
        (
            "guides-reference",
            ".agents/skills/writing/references/form.md",
            "1\n".repeat(9),
        ),
        ("guides-pattern", ".agents/patterns/one.md", "1\n".repeat(9)),
    ] {
        assert_eq!(
            planted(name, &[(path, &text)]),
            [format!("[GUIDE-004] {path}:1")],
            "{name}"
        );
    }
}

/// A guide that is no hub holds no raw HTML, its front matter closes, and the writer of a hub's first line keeps a heading and a blank line, and a link at the root resolves.
///
/// Scenario: in turn, a skill's index holds `<b>`; a card opens front matter and never closes it; the hub of `docs` opens with a heading, then with a blank line; a Markdown file at the root links a file that is not there.
///
/// Expected behavior:
/// - the first two are findings of `GUIDE-004`, the next two of `GUIDE-003` at the hub's first line, the last of `GUIDE-001`.
#[test]
fn the_other_forms_are_held() {
    let html = format!("{SKILL}\n<b>bold</b>\n");
    assert_eq!(
        planted(
            "guides-skill-html",
            &[(".agents/skills/writing/SKILL.md", &html)]
        ),
        ["[GUIDE-004] .agents/skills/writing/SKILL.md:8"]
    );
    assert_eq!(
        planted(
            "guides-open",
            &[(".claude/rules/one.md", "---\nname: one\n")]
        ),
        ["[GUIDE-004] .claude/rules/one.md:1"]
    );
    for (name, docs) in [
        ("guides-heading", "## Rules\n"),
        ("guides-blank", "\nThe prose.\n"),
    ] {
        assert_eq!(
            planted(name, &[("docs/AGENTS.md", docs)]),
            ["[GUIDE-003] docs/AGENTS.md:1"],
            "{name}"
        );
    }
    assert_eq!(
        planted("guides-readme", &[("README.md", "See [it](gone.md).\n")]),
        ["[GUIDE-001] README.md:1"]
    );
}
