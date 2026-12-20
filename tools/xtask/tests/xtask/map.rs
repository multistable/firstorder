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

/// Returns the text of a manifest as `manifest` writes it, and after it the crates that its tests alone import.
fn tested(named: &str, imports: &[&str], tests: &[&str]) -> String {
    let lines = tests.iter().map(|import| {
        let name = name(import);
        format!("{name} = {{ path = \"{{root}}/{import}\" }}\n")
    });
    let lines: String = lines.collect();
    format!("{}[dev-dependencies]\n{lines}", manifest(named, imports))
}

/// Returns the text of a manifest that names the crate in `folder` twice: on its fifth line, under `[dev-dependencies]` and by the name `called`, and on its seventh, under the table `then` and by its package's name.
fn twice(named: &str, folder: &str, called: &str, then: &str) -> String {
    let package = name(folder);
    let path = format!("path = \"{{root}}/{folder}\"");
    let renamed = if called == package {
        String::new()
    } else {
        format!(", package = \"{package}\"")
    };
    format!(
        "[package]\nname = \"{named}\"\nedition = \"2024\"\n[dev-dependencies]\n{called} = {{ {path}{renamed} }}\n[{then}]\n{package} = {{ {path} }}\n"
    )
}

/// Returns a workspace of `crates`, with the map of this repository.
fn workspace(name: &str, crates: &[(&str, String)]) -> Tree {
    workspace_with(name, crates, &[], "")
}

/// Returns a workspace of `crates`, with the map of this repository, crates `beside` it that are no members, and `more` in its root manifest.
fn workspace_with(
    name: &str,
    crates: &[(&str, String)],
    beside: &[(&str, String)],
    more: &str,
) -> Tree {
    let tree = Tree::new(name, "");
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = fs::read_to_string(here.join("../../crates/map.toml")).unwrap();
    tree.write("crates/map.toml", &map);
    let folders: Vec<String> = crates.iter().map(|(at, _)| format!("\"{at}\"")).collect();
    let members = folders.join(", ");
    let root = format!("[workspace]\nresolver = \"3\"\nmembers = [{members}]\n{more}");
    tree.write("Cargo.toml", &root);
    for (folder, manifest) in crates.iter().chain(beside) {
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
/// Scenario: the map is planted with one fault at a time: a key that is none, a layer that names a row that is none, a row and a context that may import what stands above them, and a context that is listed with nothing said of it.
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
            "holds = \"crates\"\nmay_import = []\n\n# `may_import` names the contexts",
            "holds = \"crates\"\nmay_import = [\"hosts\"]\n\n# `may_import` names the contexts",
            "row `utils` may import `hosts`, which the map lists above it",
        ),
        (
            "says = \"Who is asking, and what they may do.\"\nmay_import = []",
            "says = \"Who is asking, and what they may do.\"\nmay_import = [\"flow\"]",
            "context `access` may import `flow`, which the map lists above it",
        ),
        (
            "contexts = [\"flow\",",
            "contexts = [\"lake\", \"flow\",",
            "lists the context `lake`, and says nothing of it",
        ),
        (
            "tests_may_import = [\"infrastructure\"]",
            "tests_may_import = [\"store\"]",
            "`application` names `store`, which is no layer of the map",
        ),
        (
            "tests_may_import = [\"infrastructure\"]",
            "tests_may_import = [\"utils\"]",
            "`application` names `utils`, which is no layer of the map",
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

/// What is outside the workspace is imported by no crate of it, and an import for the tests is held like any other.
///
/// Scenario: a crate imports one that stands outside the workspace's folder, and so is no member; another imports what its row may not, for its tests in a table of its own and for its code; and the root manifest patches a crate.
///
/// Expected behavior:
/// - each is a finding at its first line, but the second, which is one finding at the line that names it for the code, and whose fix says what the row may import;
/// - nothing else is.
#[test]
fn what_is_outside_or_for_the_tests_is_held_too() {
    let wire = "[package]\nname = \"firstorder-wire\"\nedition = \"2024\"\n\n[dev-dependencies.firstorder-text]\npath = \"{root}/crates/utils/text\"\n\n[dependencies]\nfirstorder-text = { path = \"{root}/crates/utils/text\" }\n";
    let crates = [
        ("crates/wire", wire.to_owned()),
        ("crates/utils/text", manifest("firstorder-text", &[])),
        (
            "crates/cli/cli",
            "[package]\nname = \"firstorder-cli\"\nedition = \"2024\"\n[dependencies]\nfirstorder-away = { path = \"{root}/../map-away\" }\n".to_owned(),
        ),
    ];
    let tree = workspace_with(
        "map-outside",
        &crates,
        &[("../map-away", manifest("firstorder-away", &[]))],
        "\n[patch.crates-io]\nfirstorder-away = { path = \"../map-away\" }\n",
    );

    let all = tree.xtask("map");
    let (exit, mut found) = said(&all);
    found.sort();

    let mut owed = vec![
        "[MAP-001] Cargo.toml:5: `[patch]` puts another crate in the place of one, which no check sees.".to_owned(),
        "[MAP-001] crates/cli/cli/Cargo.toml:5: The crate imports `firstorder-away`, and it is no member of the workspace, so no check judges it.".to_owned(),
        "[MAP-001] crates/wire/Cargo.toml:9: The crate imports `firstorder-text`, and the row `wire` may import nothing.".to_owned(),
    ];
    owed.sort();
    assert_eq!((exit, found), (Some(1), owed));
    assert!(
        all.out
            .contains("— fix: Take the import out, since the row `wire` may import nothing;"),
        "{}",
        all.out
    );
}

/// A layer's tests import what the map names for them, and its code does not.
///
/// Scenario: the map lets the tests of an `application` import the `infrastructure` of their own context. One application imports it for its tests; one for its code; one both ways; one imports, for its tests, the `infrastructure` of another context and a layer above its own, and for its code another layer above, which neither of its lists names; and a `domain` imports the `infrastructure` of its own context for its tests.
///
/// Expected behavior:
/// - the first is no finding;
/// - each other import is one finding at the first line that names it, and says who may: the tests alone, what the tests may, or, for the code and for a layer with no list for its tests, what the layer may.
#[test]
fn a_layers_tests_import_what_the_map_names_for_them_alone() {
    let of = |context: &str, layer: &str| format!("crates/contexts/{context}/{layer}");
    let alone = |context: &str, layer: &str| {
        let folder = of(context, layer);
        let text = manifest(&name(&folder), &[]);
        (folder, text)
    };
    let crate_of = |context: &str, layer: &str, imports: &[&str], tests: &[&str]| {
        let folder = of(context, layer);
        let text = tested(&name(&folder), imports, tests);
        (folder, text)
    };
    let store = |context: &str| of(context, "infrastructure");
    let (board, landing, access) = (store("board"), store("landing"), store("access"));
    let (above, api) = (of("flow", "processes"), of("flow", "api"));
    let crates = [
        alone("board", "infrastructure"),
        alone("landing", "infrastructure"),
        alone("access", "infrastructure"),
        alone("flow", "processes"),
        alone("flow", "api"),
        crate_of("board", "application", &[], &[&board]),
        crate_of("landing", "application", &[&landing], &[]),
        crate_of("access", "application", &[&access], &[&access]),
        crate_of("flow", "application", &[&api], &[&board, &above]),
        crate_of("access", "domain", &[], &[&access]),
    ];
    let crates: Vec<(&str, String)> = crates
        .iter()
        .map(|(folder, text)| (folder.as_str(), text.clone()))
        .collect();
    let tree = workspace("map-tests", &crates);

    let (exit, mut found) = said(&tree.xtask("map"));
    found.sort();

    let code = "the tests of the layer `application` alone may import `infrastructure`, under `[dev-dependencies]`";
    let mut owed = vec![
        format!("[MAP-001] crates/contexts/landing/application/Cargo.toml:5: The crate imports `firstorder-landing-infrastructure`, and {code}."),
        format!("[MAP-001] crates/contexts/access/application/Cargo.toml:5: The crate imports `firstorder-access-infrastructure`, and {code}."),
        "[MAP-001] crates/contexts/flow/application/Cargo.toml:5: The crate imports `firstorder-flow-api`, and the layer `application` may import `ports`, `domain`, `mechanisms`, `wire` alone.".to_owned(),
        "[MAP-001] crates/contexts/flow/application/Cargo.toml:7: The crate imports `firstorder-board-infrastructure`, and of another context, the layer `application` may import `application` alone.".to_owned(),
        "[MAP-001] crates/contexts/flow/application/Cargo.toml:8: The crate imports `firstorder-flow-processes`, and the tests of the layer `application` may import `ports`, `domain`, `mechanisms`, `wire`, `infrastructure` alone.".to_owned(),
        "[MAP-001] crates/contexts/access/domain/Cargo.toml:6: The crate imports `firstorder-access-infrastructure`, and the layer `domain` may import `mechanisms`, `wire` alone.".to_owned(),
    ];
    owed.sort();
    assert_eq!((exit, found), (Some(1), owed));
}

/// A crate that a manifest names for its tests first and for its code after is one import of the code, held at the line that names it for the code and under that line's name.
///
/// Scenario: the map lets the tests of an `application` import the `infrastructure` of their own context. Three applications each name theirs under `[dev-dependencies]` and then again: one under `[dependencies]`, one under `[build-dependencies]`, and one under `[dependencies]` after a line of `[dev-dependencies]` that gives it another name.
///
/// Expected behavior:
/// - each is one finding, at the line under its second table, under the package's own name, and says that the tests alone may import it;
/// - nothing else is.
#[test]
fn a_crate_named_for_the_tests_and_then_the_code_is_held_at_the_codes_line() {
    let of = |context: &str, layer: &str| format!("crates/contexts/{context}/{layer}");
    let store = |context: &str| {
        let folder = of(context, "infrastructure");
        let text = manifest(&name(&folder), &[]);
        (folder, text)
    };
    let both = |context: &str, called: &str, then: &str| {
        let folder = of(context, "application");
        let text = twice(&name(&folder), &of(context, "infrastructure"), called, then);
        (folder, text)
    };
    let crates = [
        store("board"),
        store("landing"),
        store("access"),
        both("board", "firstorder-board-infrastructure", "dependencies"),
        both(
            "landing",
            "firstorder-landing-infrastructure",
            "build-dependencies",
        ),
        both("access", "store", "dependencies"),
    ];
    let crates: Vec<(&str, String)> = crates
        .iter()
        .map(|(folder, text)| (folder.as_str(), text.clone()))
        .collect();
    let tree = workspace("map-both", &crates);

    let (exit, mut found) = said(&tree.xtask("map"));
    found.sort();

    let code = "the tests of the layer `application` alone may import `infrastructure`, under `[dev-dependencies]`";
    let mut owed = vec![
        format!(
            "[MAP-001] crates/contexts/board/application/Cargo.toml:7: The crate imports `firstorder-board-infrastructure`, and {code}."
        ),
        format!(
            "[MAP-001] crates/contexts/landing/application/Cargo.toml:7: The crate imports `firstorder-landing-infrastructure`, and {code}."
        ),
        format!(
            "[MAP-001] crates/contexts/access/application/Cargo.toml:7: The crate imports `firstorder-access-infrastructure`, and {code}."
        ),
    ];
    owed.sort();
    assert_eq!((exit, found), (Some(1), owed));
}
