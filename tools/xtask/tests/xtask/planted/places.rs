// SPDX-License-Identifier: Apache-2.0
//! Where the planted files of each language are put in a copy of the repository, and the place and rule of each fault that they hold.

use std::collections::{BTreeMap, BTreeSet};

use super::PLANTED;
use crate::tree::Tree;

/// Where the files of each rule are put, by the folder of the faults of their language: each a program, or a module, of its own, so that no fault hides another. A language's faults stand beside the code of each member that is written in it, and the rules last named are those that the place's settings leave out, whose files are put there and refused by nothing.
const PLACES: [(&str, &str, &[&str]); 10] = [
    ("rust", "crates/wire/src/bin", &[]),
    ("typescript", "typescript/firstorder/src/planted", &[]),
    // Nothing reads the declarations of the tools, so their exports need not state their types.
    ("typescript", "ui/tools/src/planted", &["TS9010"]),
    // Nothing reads the declarations of the app either.
    ("typescript", "ui/app/src/planted", &["TS9010"]),
    // An import across the edge of a package of `ui/`, by its path, by a path through `node_modules` in an import or in a type, and by its name, and an export of the kit's that does not state its type.
    ("ui/kit", "ui/packages/kit/src/planted", &[]),
    // An import of the kit's sources by a path through pnpm's own folder.
    ("ui/tools", "ui/tools/src/planted", &[]),
    // An import of the kit's sources by a path that leaves the app, which has no `rootDir`, one of a package that its manifest does not name, and one of a module of code for what it does.
    ("ui/app", "ui/app/src/planted", &[]),
    // A stylesheet of the design system's parts, which the rules of ours that read CSS read.
    ("css", "ui/design-system/components/planted", &[]),
    ("python", "python/planted", &[]),
    // The scripts that pack the program, which checks of their own judge by the settings of `python/`.
    ("python", "packaging/planted", &[]),
];

/// Returns the line of a planted file's fault: after its marker, two lines below the other marker, or the first.
fn faulted(text: &str) -> usize {
    let at = |marker: &str| text.lines().position(|line| line.contains(marker));
    let line = at("The fault: ").map(|above| above + 2);
    line.or(at("The fault, two lines down: ").map(|above| above + 3))
        .unwrap_or(1)
}

/// The folders of planted faults that a copy puts beside code, each once, with each place where it puts them: where a rule's planted fault is, and which settings judge it.
pub(super) fn families() -> BTreeMap<&'static str, Vec<&'static str>> {
    let mut families: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for (faults, place, _) in PLACES {
        families.entry(faults).or_default().push(place);
    }
    families
}

/// Puts each planted program beside the code of a crate, and each planted module beside the code of a package, and returns the place and rule of each of their faults.
pub(super) fn programs(tree: &Tree) -> BTreeSet<String> {
    let mut planted = BTreeSet::new();
    for (faults, place, unmet) in PLACES {
        planted.extend(placed(tree, faults, place, unmet));
    }
    planted
}

/// Puts the planted files of the folder `faults` at `place`, each under the folder of its rule, and returns the place and rule of each of their faults, but of those of the rules `unmet`.
fn placed(tree: &Tree, faults: &str, place: &str, unmet: &[&str]) -> BTreeSet<String> {
    let mut planted = BTreeSet::new();
    for path in tree.listed(&format!("{PLANTED}/{faults}")) {
        let (rule, file) = path
            .strip_prefix(&format!("{PLANTED}/{faults}/"))
            .unwrap()
            .split_once('/')
            .unwrap();
        let text = repeated(&tree.read(&path));
        let put = format!("{place}/{rule}/{file}");
        tree.write(&put, &text);
        let line = faulted(&text);
        if unmet.contains(&rule) {
            continue;
        }
        if !text.contains("No fault: ") {
            planted.insert(format!("{put}:{line}: {rule}"));
        }
        // Another tool's lint that meets the same fault, which the rule's finding stands beside.
        let beside = text
            .split_once("(with `")
            .and_then(|(_, rest)| rest.split_once("` beside)"));
        if let Some((other, _)) = beside {
            planted.insert(format!("{put}:{line}: {other}"));
        }
    }
    planted
}

/// Returns the text with each line that ends with `// <n> times` put there so often.
fn repeated(text: &str) -> String {
    let lines = text.lines().map(|line| {
        let words: Vec<&str> = line.rsplitn(4, ' ').collect();
        let (code, times) = match words[..] {
            ["times", times, "//", code] => (code.trim_end(), times.parse().unwrap()),
            _ => (line, 1),
        };
        format!("{code}\n").repeat(times)
    });
    lines.collect()
}
