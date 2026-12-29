// SPDX-License-Identifier: Apache-2.0
//! The entries of the known findings that the render counts, whose rules open with `render/`: what `verify` still holds of one, and what it leaves.

use super::{branch, commit};

/// An entry of the render's is held to its trailer by `verify`, and its count is left to the render.
///
/// Scenario: a whole run of a check that finds nothing, with an entry of `render/overlap`, for a file that no check names: with no trailer, then with one; and then with an entry of `render` beside it, whose rule only begins as the render's do, and its trailer.
///
/// Expected behavior:
/// - the entry is a finding until a trailer says why;
/// - with its trailer nothing is said of it, though no check finds what it names;
/// - the other entry is found to cover less than it says.
#[test]
fn an_entry_of_the_render_s_is_left_to_the_render() {
    let tree = branch("known-render", &[("found.txt", ""), ("a.html", "")]);
    tree.write(
        "members.toml",
        "[member.one]\nholds = \"\"\n[member.one.check.layout]\nrun = \"sh says.sh found.txt 0 1\"\nreport = \"files\"\nfix = \"mend it\"\n",
    );
    let entry = |rule: &str| {
        format!(
            "[[known]]\nrule = \"{rule}\"\npath = \"a.html\"\ncount = 1\nreason = \"it waits\"\n"
        )
    };

    tree.write("known.toml", &entry("render/overlap"));
    let unsaid = tree.xtask("verify");
    commit(
        &tree,
        "know it\n\nKnown-Finding: render/overlap a.html it waits\n",
    );
    let said = tree.xtask("verify");
    tree.write("known.toml", &(entry("render/overlap") + &entry("render")));
    commit(
        &tree,
        "the other\n\nKnown-Finding: render a.html it waits\n",
    );
    let other = tree.xtask("verify");

    assert_eq!(unsaid.exit, Some(1), "{}", unsaid.err);
    assert!(
        unsaid.out.starts_with("[KNOWN-001] known.toml:1: The change adds to the known findings of `render/overlap` in `a.html`, and no commit of it says why."),
        "{}",
        unsaid.out
    );
    assert_eq!(
        (said.exit, said.out.as_str()),
        (Some(0), ""),
        "{}",
        said.err
    );
    assert_eq!(other.exit, Some(1), "{}", other.err);
    assert!(
        other.out.starts_with(
            "[KNOWN-001] known.toml:1: The entry of `render` in `a.html` names 1, and there are 0."
        ),
        "{}",
        other.out
    );
    assert_eq!(other.out.lines().count(), 1, "{}", other.out);
}
