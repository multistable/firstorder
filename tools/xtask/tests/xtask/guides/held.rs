// SPDX-License-Identifier: Apache-2.0
//! The judgements of `cargo xtask guides` and of the hubs' writer that the cases of each rule do not reach alone: what the parser reads, and each bound.

use super::{DOCS, ROOT, SETTINGS, SKILL, guides, planted};

/// The map's marks.
const MARKS: &str = "<!-- begin generated map -->\n- [`docs/`](docs/AGENTS.md): the prose.\n<!-- end generated map -->\n";

/// The parser, not a reading by hand, says where a code block and a heading are.
///
/// Scenario: the root's hub opens a block of four backticks that holds a line of three, closes it, and then holds a stale map; then its `## Map` is a heading underlined with dashes; then a rule id stands in a fenced block of the hub of `docs`.
///
/// Expected behavior:
/// - the stale map is a finding of `GUIDE-003`, and the underlined heading is read as `## Map`, with no finding;
/// - the rule id in the block is a finding of `GUIDE-001`.
#[test]
fn the_parser_says_where_blocks_are() {
    let stale = MARKS.replace("the prose.", "gone.");
    let fenced = format!(
        "The repository.\n\n````\n```\n````\n\n## Map\n\n{stale}\n## Language\n\nOwns: no word.\n"
    );
    assert_eq!(
        planted("held-fence", &[("AGENTS.md", &fenced)]),
        ["[GUIDE-003] AGENTS.md:1"]
    );
    let underlined = ROOT.replace("## Map\n", "Map\n---\n");
    let said = guides("held-setext", &[("AGENTS.md", &underlined)]).xtask("guides");
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
    let docs = format!("{DOCS}\n```\nGUIDE-099\n```\n");
    assert_eq!(
        planted("held-block-id", &[("docs/AGENTS.md", &docs)]),
        ["[GUIDE-001] docs/AGENTS.md:8"]
    );
}

/// A link's every bound is held.
///
/// Scenario: the root's `README.md` links a place above the repository and an image that is not there; the hub of `docs` names `ONE-0001` and `ONE-01`, which are no ids, beside `ONE-001`.
///
/// Expected behavior:
/// - the place above is said to lead outside, and the image to lead to nothing;
/// - the words that are no ids are no findings.
#[test]
fn each_bound_of_a_link_is_held() {
    let readme = "See [above](../x.md).\n\n![a picture](nothere.png)\n";
    let said = guides("held-outside", &[("README.md", readme)]).xtask("guides");
    let lines: Vec<&str> = said.out.lines().collect();
    assert!(
        lines.len() == 2
            && lines[0].starts_with("[GUIDE-001] README.md:1: The link `../x.md` leads outside")
            && lines[1]
                .starts_with("[GUIDE-001] README.md:3: The link `nothere.png` leads to nothing"),
        "{}",
        said.out
    );
    let docs = format!("{DOCS}\nNot ONE-0001 nor ONE-01.\n");
    let said = guides("held-id-form", &[("docs/AGENTS.md", &docs)]).xtask("guides");
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
}

/// The chain's allowance is a bound that it may reach, and not pass.
///
/// Scenario: the chain is given exactly the tokens of the root's hub and the hub of `docs`, then one fewer.
///
/// Expected behavior:
/// - at the bound no finding; one under it, a finding of `GUIDE-002` at the hub of `docs`.
#[test]
fn a_chain_may_reach_its_allowance() {
    let tokens = |text: &str| text.chars().count().div_ceil(4);
    let chain = tokens(ROOT) + tokens(DOCS);
    let at = SETTINGS.replace("chain = 500", &format!("chain = {chain}"));
    let said = guides("held-chain", &[("tools/xtask/guides.toml", &at)]).xtask("guides");
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
    let under = SETTINGS.replace("chain = 500", &format!("chain = {}", chain - 1));
    assert_eq!(
        planted("held-chain-under", &[("tools/xtask/guides.toml", &under)]),
        ["[GUIDE-002] docs/AGENTS.md:1"]
    );
}

/// A hub's sections in their order pass, and an owed hub carries `## Language`.
///
/// Scenario: the hub of `docs` holds `## Rules` then `## Pointers`; then `docs` is owed, and its hub has no `## Language`.
///
/// Expected behavior:
/// - the first passes; the second is a finding of `GUIDE-003` at its first line.
#[test]
fn sections_in_order_pass_and_an_owed_hub_speaks() {
    let ordered = "The prose.\n\n## Rules\n\n## Pointers\n";
    let said = guides("held-ordered", &[("docs/AGENTS.md", ordered)]).xtask("guides");
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
    let owed = SETTINGS.replace("owed = [\".\"]", "owed = [\".\", \"docs\"]");
    assert_eq!(
        planted("held-unspoken", &[("tools/xtask/guides.toml", &owed)]),
        ["[GUIDE-003] docs/AGENTS.md:1"]
    );
}

/// The writer of a hub's first line keeps what a person wrote, and never cuts a sentence.
///
/// Scenario: `gen` runs over a hub of `docs` that opens with a heading; then over one whose opening paragraph runs onto a second line; then the member's line opens with a word of capitals.
///
/// Expected behavior:
/// - the heading is kept below the member's line and a blank line;
/// - the paragraph is a finding of `GUIDE-003`, and `gen` exits 2, names the hub and writes nothing;
/// - the map keeps the word of capitals as it is.
#[test]
fn the_first_line_is_written_whole() {
    let tree = guides("held-heading", &[("docs/AGENTS.md", "## Rules\n")]);
    tree.xtask("gen");
    assert_eq!(tree.read("docs/AGENTS.md"), "The prose.\n\n## Rules\n");
    let wrapped = "The prose,\nwrapped.\n";
    let said = guides("held-wrapped", &[("docs/AGENTS.md", wrapped)]).xtask("guides");
    assert!(
        said.out
            .starts_with("[GUIDE-003] docs/AGENTS.md:1: The hub's opening paragraph runs past"),
        "{}",
        said.out
    );
    let tree = guides("held-wrapped-gen", &[("docs/AGENTS.md", wrapped)]);
    let said = tree.xtask("gen");
    assert!(
        said.exit == Some(2) && said.err.contains("`docs/AGENTS.md`:1"),
        "{}",
        said.err
    );
    assert_eq!(tree.read("docs/AGENTS.md"), wrapped);
    let tree = guides(
        "held-capitals",
        &[
            ("members.toml", "[member.docs]\nholds = \"API pages.\"\n"),
            ("docs/AGENTS.md", "API pages.\n"),
        ],
    );
    tree.xtask("gen");
    assert!(
        tree.read("AGENTS.md").contains("): API pages.\n"),
        "{}",
        tree.read("AGENTS.md")
    );
}

/// A hub's own first line, which the map above copies, is one line of prose.
///
/// Scenario: a hub of `notes`, a folder of no member, opens with a heading.
///
/// Expected behavior:
/// - a finding of `GUIDE-003` at its first line; `gen` exits 2 and writes no line `: ` into the root's map.
#[test]
fn a_copied_first_line_is_prose() {
    let more = [("notes/AGENTS.md", "## Rules\n"), ("AGENTS.md", ROOT)];
    let found = planted("held-copied", &more);
    assert!(
        found.contains(&"[GUIDE-003] notes/AGENTS.md:1".to_owned()),
        "{found:?}"
    );
    let tree = guides("held-copied-gen", &more);
    let said = tree.xtask("gen");
    assert!(
        said.exit == Some(2) && said.err.contains("`notes/AGENTS.md`:1"),
        "{}",
        said.err
    );
    assert_eq!(tree.read("AGENTS.md"), ROOT);
}

/// A skill's index is read as the parser reads it: a comment, a link from `./`, an empty description, and front matter with Windows line endings.
///
/// Scenario: in turn, the index holds an HTML comment; links its reference as `./references/form.md`; has `description:` with nothing after it; is written with `\r\n`.
///
/// Expected behavior:
/// - the comment, the link and the line endings pass; the empty description is one finding of `GUIDE-004`.
#[test]
fn a_skill_is_read_as_the_parser_reads_it() {
    let path = ".agents/skills/writing/SKILL.md";
    for (name, text) in [
        ("held-comment", format!("{SKILL}\n<!-- a note -->\n")),
        ("held-dot", SKILL.replace("(references/", "(./references/")),
        ("held-crlf", SKILL.replace('\n', "\r\n")),
    ] {
        let said = guides(name, &[(path, &text)]).xtask("guides");
        assert_eq!(
            (said.exit, said.out.as_str()),
            (Some(0), ""),
            "{name}: {}",
            said.err
        );
    }
    let empty = SKILL.replace("description: How to write.", "description:");
    assert_eq!(
        planted("held-empty", &[(path, &empty)]),
        [format!("[GUIDE-004] {path}:1")]
    );
}

/// A hub owes its map where a place below it states its own line, and the marks of a map are held whole.
///
/// Scenario: in turn, the root's hub has no `## Map` and lists `docs/` by hand under `## Rules`, with wrong words; it holds its two marks and a third in a list; its beginning mark stands under `## Rules` and its end under `## Map`; the hub of `docs`, under which no place states a line, holds no map, and then a mark in a list.
///
/// Expected behavior:
/// - the first three are a finding of `GUIDE-003` at the root's hub, and `gen` exits 2 over the first and the third and leaves the file as it was;
/// - the hub of `docs` with no map passes, and with the mark in a list is a finding of `GUIDE-003` at its first line.
#[test]
fn a_map_is_owed_and_its_marks_are_held_whole() {
    let begin = "<!-- begin generated map -->";
    let end = "<!-- end generated map -->";
    let language = "\n## Language\n\nOwns: no word.\n";
    let unmapped = format!(
        "The repository.\n\n## Rules\n\n- [`docs/`](docs/AGENTS.md): WRONG words.\n{language}"
    );
    let third = format!("The repository.\n\n## Map\n\n{MARKS}\n- {end}\n{language}");
    let split = format!("The repository.\n\n## Rules\n\n{begin}\n\n## Map\n\n{end}\n{language}");
    for (name, root, place) in [
        ("held-unmapped", &unmapped, "AGENTS.md:1"),
        ("held-third", &third, "AGENTS.md:3"),
        ("held-split", &split, "AGENTS.md:7"),
    ] {
        let found = planted(name, &[("AGENTS.md", root)]);
        assert!(
            found.contains(&format!("[GUIDE-003] {place}")),
            "{name}: {found:?}"
        );
    }
    for (name, root) in [("held-unmapped-gen", &unmapped), ("held-split-gen", &split)] {
        let tree = guides(name, &[("AGENTS.md", root)]);
        assert_eq!(tree.xtask("gen").exit, Some(2), "{name}");
        assert_eq!(&tree.read("AGENTS.md"), root, "{name}");
    }
    let said = guides("held-unowed", &[]).xtask("guides");
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
    let nested = format!("{DOCS}\n- {begin}\n");
    assert_eq!(
        planted("held-nested", &[("docs/AGENTS.md", &nested)]),
        ["[GUIDE-003] docs/AGENTS.md:1"]
    );
}

/// The writer keeps a blank first line below the member's line, and two neighbouring sections out of order are refused.
///
/// Scenario: `gen` runs over a hub of `docs` that opens with a blank line; then that hub holds `## Pointers` before `## Commands`.
///
/// Expected behavior:
/// - `gen` writes the member's line above the blank line, and keeps the rest;
/// - the swap is a finding of `GUIDE-003` at the second heading.
#[test]
fn a_blank_first_line_is_kept_and_neighbours_keep_their_order() {
    let tree = guides("held-blank", &[("docs/AGENTS.md", "\nThe prose.\n")]);
    tree.xtask("gen");
    assert_eq!(tree.read("docs/AGENTS.md"), "The prose.\n\nThe prose.\n");
    let swapped = "The prose.\n\n## Pointers\n\n## Commands\n";
    assert_eq!(
        planted("held-neighbours", &[("docs/AGENTS.md", swapped)]),
        ["[GUIDE-003] docs/AGENTS.md:5"]
    );
}
