// SPDX-License-Identifier: Apache-2.0
//! The map of this repository, held to a workspace of the test's own: which imports it allows, and which it refuses.

use std::fs;
use std::path::Path;

use crate::tree::{Said, Tree};

/// Each crate by its folder, with the crates that it imports and what the map says of each import: a reason, or nothing where it is allowed.
const CRATES: [(&str, &[(&str, &str)]); 17] = [
    (
        "crates/hosts/firstorder",
        &[
            ("crates/cli/cli", ""),
            ("crates/contexts/board/infrastructure", ""),
            ("tools/xtask", "a tool is no part of the program"),
        ],
    ),
    ("crates/cli/client", &[]),
    (
        "crates/cli/cli",
        &[
            ("crates/cli/client", ""),
            ("crates/wire", ""),
            (
                "crates/contexts/flow/application",
                "the row `cli` may import `cli`, `wire`, `utils` alone",
            ),
        ],
    ),
    (
        "crates/wire",
        &[("crates/utils/text", "the row `wire` may import nothing")],
    ),
    ("crates/utils/text", &[]),
    ("crates/utils/pg", &[]),
    ("crates/mechanisms/rules", &[("crates/utils/text", "")]),
    (
        "crates/contexts/flow/application",
        &[
            ("crates/contexts/flow/ports", ""),
            ("crates/contexts/board/application", ""),
            (
                "crates/contexts/board/infrastructure",
                "of another context, the layer `application` may import `application` alone",
            ),
            (
                "crates/utils/text",
                "the layer `application` may import `ports`, `domain`, `mechanisms`, `wire` alone",
            ),
        ],
    ),
    (
        "crates/contexts/flow/ports",
        &[("crates/contexts/flow/domain", "")],
    ),
    (
        "crates/contexts/flow/domain",
        &[("crates/mechanisms/rules", "")],
    ),
    (
        "crates/contexts/flow/api",
        &[
            ("crates/contexts/flow/application", ""),
            (
                "crates/contexts/flow/ports",
                "the layer `api` may import `application`, `domain`, `wire` alone",
            ),
            (
                "crates/contexts/board/application",
                "of another context, the layer `api` may import nothing",
            ),
        ],
    ),
    (
        "crates/contexts/flow/processes",
        &[
            ("crates/contexts/flow/application", ""),
            ("crates/contexts/flow/ports", ""),
        ],
    ),
    (
        "crates/contexts/board/application",
        &[(
            "crates/contexts/landing/application/queue",
            "the context `board` may reach `access` alone",
        )],
    ),
    ("crates/contexts/landing/application/queue", &[]),
    (
        "crates/contexts/board/infrastructure",
        &[
            ("crates/utils/pg", ""),
            (
                "crates/utils/text",
                "the layer `infrastructure` may import `ports`, `domain`, `wire`, `utils/pg` alone",
            ),
            (
                "crates/contexts/board/application",
                "the layer `infrastructure` may import `ports`, `domain`, `wire`, `utils/pg` alone",
            ),
        ],
    ),
    ("crates/connectors/place", &[("crates/wire", "")]),
    ("tools/xtask", &[("crates/wire", "")]),
];

/// Returns the name that a package in `folder` owes.
fn name(folder: &str) -> String {
    match folder {
        "crates/hosts/firstorder" => "firstorder".to_owned(),
        "tools/xtask" => "xtask".to_owned(),
        "crates/wire" => "firstorder-wire".to_owned(),
        _ => {
            let words = folder.splitn(3, '/').nth(2).unwrap();
            format!("firstorder-{}", words.replace('/', "-"))
        }
    }
}

/// Returns the text of a manifest whose dependencies start on its fifth line.
fn manifest(named: &str, imports: &[&str]) -> String {
    let lines = imports.iter().map(|import| {
        let name = name(import);
        format!("{name} = {{ path = \"{{root}}/{import}\" }}\n")
    });
    let lines: String = lines.collect();
    format!("[package]\nname = \"{named}\"\nedition = \"2024\"\n[dependencies]\n{lines}")
}

/// Returns a workspace of `crates`, with the map of this repository.
fn workspace(name: &str, crates: &[(&str, String)]) -> Tree {
    let tree = Tree::new(name, "");
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = fs::read_to_string(here.join("../../crates/map.toml")).unwrap();
    tree.write("crates/map.toml", &map);
    let folders: Vec<String> = crates.iter().map(|(at, _)| format!("\"{at}\"")).collect();
    let members = folders.join(", ");
    let root = format!("[workspace]\nresolver = \"3\"\nmembers = [{members}]\n");
    tree.write("Cargo.toml", &root);
    for (folder, manifest) in crates {
        tree.write(&format!("{folder}/Cargo.toml"), manifest);
        tree.write(&format!("{folder}/src/lib.rs"), "");
    }
    lock(&tree);
    tree
}

/// Writes the workspace's lock file.
fn lock(tree: &Tree) {
    let locked = tree.run("cargo generate-lockfile --offline");
    assert_eq!(locked.exit, Some(0), "{}", locked.err);
}

/// Returns the exit, and each finding up to its fix.
fn said(said: &Said) -> (Option<i32>, Vec<String>) {
    let lines = said.out.lines();
    let found = lines.map(|line| line.split(" — fix: ").next().unwrap().to_owned());
    (said.exit, found.collect())
}

/// Each import is allowed or refused as the map says, and the finding says why, at the line that imports.
///
/// Scenario: a workspace has crates in most rows and layers, each with imports that the map allows and some that it refuses. Cargo refuses a ring of crates, so each way is tried where it makes none.
///
/// Expected behavior:
/// - the run exits 1, and its findings are the refused imports, each with its reason, and nothing else.
#[test]
fn an_import_is_held_to_the_map() {
    let of = |(folder, imports): &(&'static str, &[(&str, &str)])| {
        let imports: Vec<&str> = imports.iter().map(|(to, _)| *to).collect();
        (*folder, manifest(&name(folder), &imports))
    };
    let tree = workspace("map-imports", &CRATES.iter().map(of).collect::<Vec<_>>());
    let mut refused = Vec::new();
    for (folder, imports) in CRATES {
        for (at, (to, why)) in imports.iter().enumerate() {
            if !why.is_empty() {
                let to = name(to);
                refused.push(format!(
                    "[MAP-001] {folder}/Cargo.toml:{}: The crate imports `{to}`, and {why}.",
                    at + 5
                ));
            }
        }
    }
    refused.sort();

    let (exit, mut found) = said(&tree.xtask("map"));
    found.sort();

    assert_eq!((exit, found), (Some(1), refused));
}

/// A crate stands in a folder that the map gives it, under the name that the folder gives it.
///
/// Scenario: a crate is in no row, one is below a row's one crate, one is right in a context, one is in a layer that is none, and one has another name than its folder's.
///
/// Expected behavior:
/// - each is a finding at its manifest, and the last says both names.
#[test]
fn a_crate_stands_where_the_map_puts_it() {
    let stray = [
        "crates/helpers/text",
        "crates/wire/more",
        "crates/contexts/flow",
        "crates/contexts/flow/store",
    ];
    let mut crates: Vec<(&str, String)> = stray
        .iter()
        .map(|folder| (*folder, manifest(&name(folder), &[])))
        .collect();
    crates.push(("crates/utils/text", manifest("text", &[])));
    let tree = workspace("map-places", &crates);

    let (exit, mut found) = said(&tree.xtask("map"));
    found.sort();

    let mut owed: Vec<String> = stray
        .iter()
        .map(|folder| {
            format!("[MAP-002] {folder}/Cargo.toml:1: The crate stands at no place of the map.")
        })
        .collect();
    owed.push("[MAP-002] crates/utils/text/Cargo.toml:2: The package is named `text`, and its folder names it `firstorder-text`.".to_owned());
    owed.sort();
    assert_eq!((exit, found), (Some(1), owed));
}

/// A map that says what its form has no place for, or names what it does not list, is a finding, and no import is judged by it.
///
/// Scenario: the map is planted with one fault at a time: a key that is none, a layer that names a row that is none, and a context that is listed with nothing said of it.
///
/// Expected behavior:
/// - each is one finding of `map`, which names the word.
#[test]
fn a_map_that_names_what_it_does_not_list_is_refused() {
    let tree = workspace(
        "map-form",
        &[("crates/wire", manifest("firstorder-wire", &[]))],
    );
    assert_eq!(tree.xtask("map").exit, Some(0));
    let map = tree.read("crates/map.toml");
    let faults = [
        (
            "reaches = [\"application\"]",
            "reach = []",
            "unknown field `reach`",
        ),
        (
            "\"wire\", \"utils/pg\"]",
            "\"wire\", \"helpers/pg\"]",
            "`infrastructure` names `helpers/pg`, which the map does not list",
        ),
        (
            "contexts = [\"flow\",",
            "contexts = [\"lake\", \"flow\",",
            "lists the context `lake`, and says nothing of it",
        ),
    ];
    for (right, wrong, why) in faults {
        assert!(map.contains(right), "{right}");
        tree.write("crates/map.toml", &map.replacen(right, wrong, 1));

        let (exit, found) = said(&tree.xtask("map"));

        assert_eq!((exit, found.len()), (Some(1), 1), "{found:?}");
        assert!(found[0].starts_with("[map] crates/map.toml:1: "));
        assert!(found[0].contains(why), "{}", found[0]);
    }
}
