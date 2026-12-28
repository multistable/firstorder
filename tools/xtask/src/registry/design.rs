// SPDX-License-Identifier: Apache-2.0
//! The design rules: the design system's own rules, each by its id, `DS-<AREA>-<NNN>`, as the design system's index lists them, which its generator writes from its leaves. `rules.toml` holds none of them: `explain` and GUIDE-001 read them here, from the checkout.

use std::path::Path;

use crate::checks::tree;
use crate::finding::Failure;

/// The index, from the root.
pub(crate) const INDEX: &str = "ui/design-system/design-rules.md";

/// The folder from which the index links each leaf.
const LEAVES: &str = "ui/design-system";

/// What to do where the checkout holds no index.
pub(crate) const FIX: &str = "where the design system's leaves are in the checkout, `pnpm --dir ui run gen` writes the index from them; elsewhere, no design rule is there to name";

/// One design rule, as a row of the index says it.
pub(crate) struct Rule {
    /// Its id.
    pub(crate) id: String,
    /// What holds, as the index names it.
    pub(crate) what: String,
    /// Its leaf, from the root, which says it whole and why.
    pub(crate) leaf: String,
    /// What holds it, as a clause: a test, a lint or a reader.
    pub(crate) held: String,
}

/// Whether `word` has a design rule's form: `DS`, a dash, its area in capitals, a dash and three digits.
pub(crate) fn is_id(word: &str) -> bool {
    let Some(("DS", rest)) = word.split_once('-') else {
        return false;
    };
    rest.split_once('-').is_some_and(|(area, number)| {
        !area.is_empty()
            && area.chars().all(|letter| letter.is_ascii_uppercase())
            && number.len() == 3
            && number.chars().all(|digit| digit.is_ascii_digit())
    })
}

/// Returns every design rule that the index under `root` lists, in its order, or why there is none: the checkout holds no index. An index that is there and cannot be read is a failure.
pub(crate) fn rules(root: &Path) -> Result<Result<Vec<Rule>, String>, Failure> {
    let index = tree::text(root, INDEX)?;
    Ok(index
        .map(|text| text.lines().filter_map(row).collect())
        .ok_or_else(|| {
            format!("`{INDEX}`, the index of the design rules, is not in this checkout")
        }))
}

/// Reads a row of the index's table, `| <id> | <rule> | [<leaf>](<path>) | <held> |`, and passes over every other line.
fn row(line: &str) -> Option<Rule> {
    // A cell writes a `|` of its own as `\|`.
    let line = line.replace("\\|", "\u{1}");
    let cells = line.strip_prefix('|')?.strip_suffix('|')?.split('|');
    let cells: Vec<String> = cells
        .map(|cell| cell.trim().replace('\u{1}', "|"))
        .collect();
    let [id, what, leaf, held] = cells.as_slice() else {
        return None;
    };
    let (_, path) = leaf.strip_suffix(')')?.split_once("](")?;
    is_id(id).then(|| Rule {
        id: id.clone(),
        what: what.clone(),
        leaf: format!("{LEAVES}/{path}"),
        held: held.clone(),
    })
}
