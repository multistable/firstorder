// SPDX-License-Identifier: Apache-2.0
//! The map of this repository, held to a workspace of the test's own: which imports it allows, and which it refuses.

use crate::tree::{Said, Tree, unread};

mod tests_may_import;

/// Each crate by its folder, with the crates that it imports and what the map says of each import: a reason, or nothing where it is allowed.
const CRATES: [(&str, &[(&str, &str)]); 26] = [
    (
        "crates/hosts/firstorder",
        &[
            ("crates/cli/cli", ""),
            ("crates/contexts/board/infrastructure", ""),
            ("crates/http", ""),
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
        "crates/http",
        &[
            ("crates/wire", ""),
            (
                "crates/contexts/access/application",
                "the row `http` may import `wire` alone",
            ),
            (
                "crates/contexts/board/infrastructure",
                "the row `http` may import `wire` alone",
            ),
            (
                "crates/mechanisms/webhooks",
                "the row `http` may import `wire` alone",
            ),
            ("crates/utils/pg", "the row `http` may import `wire` alone"),
        ],
    ),
    (
        "crates/wire",
        &[("crates/utils/text", "the row `wire` may import nothing")],
    ),
    ("crates/utils/text", &[]),
    ("crates/utils/pg", &[]),
    ("crates/utils/objects", &[]),
    ("crates/utils/outward", &[]),
    ("crates/utils/sandbox", &[]),
    ("crates/mechanisms/rules", &[("crates/utils/text", "")]),
    ("crates/mechanisms/webhooks", &[]),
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
                "crates/contexts/lake/application",
                "the context `flow` may reach `landing`, `board`, `access` alone",
            ),
            (
                "crates/utils/text",
                "the layer `application` may import `ports`, `domain`, `mechanisms`, `wire` alone",
            ),
            (
                "crates/http",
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
            ("crates/http", ""),
            (
                "crates/contexts/flow/ports",
                "the layer `api` may import `application`, `domain`, `http`, `wire` alone",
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
    ("crates/contexts/access/application", &[]),
    (
        "crates/contexts/board/infrastructure",
        &[
            ("crates/utils/pg", ""),
            ("crates/utils/objects", ""),
            ("crates/mechanisms/webhooks", ""),
            (
                "crates/utils/text",
                "the layer `infrastructure` may import `ports`, `domain`, `wire`, `mechanisms/webhooks`, `utils/objects`, `utils/outward`, `utils/pg`, `utils/sandbox` alone",
            ),
            (
                "crates/contexts/board/application",
                "the layer `infrastructure` may import `ports`, `domain`, `wire`, `mechanisms/webhooks`, `utils/objects`, `utils/outward`, `utils/pg`, `utils/sandbox` alone",
            ),
        ],
    ),
    (
        "crates/contexts/landing/infrastructure",
        &[("crates/utils/outward", ""), ("crates/utils/sandbox", "")],
    ),
    (
        "crates/contexts/lake/application",
        &[(
            "crates/contexts/board/application",
            "the context `lake` may reach nothing",
        )],
    ),
    (
        "crates/desks/place",
        &[
            ("crates/wire", ""),
            ("crates/mechanisms/rules", ""),
            ("crates/desks/shared", ""),
            (
                "crates/contexts/board/application",
                "the row `desks` may import `desks`, `mechanisms`, `wire`, `utils` alone",
            ),
        ],
    ),
    ("crates/desks/shared", &[("crates/wire", "")]),
    ("tools/xtask", &[("crates/wire", "")]),
];

/// Returns the name that a package in `folder` owes.
fn name(folder: &str) -> String {
    match folder {
        "crates/hosts/firstorder" => "firstorder".to_owned(),
        "tools/xtask" => "xtask".to_owned(),
        "crates/http" => "firstorder-http".to_owned(),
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
    tree.takes("crates/map.toml", "crates/map.toml");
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

/// A crate is a member of the workspace, and stands in a folder that the map gives it, under the name that the folder gives it.
///
/// Scenario: a crate is in no row, one is below a row's one crate, one is right in a context, one is in a layer that is none, and one has another name than its folder's; and a crate in its right folder is no member, as where the workspace's line that names it was dropped.
///
/// Expected behavior:
/// - each is a finding at its manifest: the fifth says both names, and the last that it is no member.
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
    let dropped = "crates/utils/left";
    let tree = workspace_with(
        "map-places",
        &crates,
        &[(dropped, manifest(&name(dropped), &[]))],
        "",
    );

    let (exit, mut found) = said(&tree.xtask("map"));
    found.sort();

    let mut owed: Vec<String> = stray
        .iter()
        .map(|folder| {
            format!("[MAP-002] {folder}/Cargo.toml:1: The crate stands at no place of the map.")
        })
        .collect();
    owed.push("[MAP-002] crates/utils/text/Cargo.toml:2: The package is named `text`, and its folder names it `firstorder-text`.".to_owned());
    owed.push(format!("[MAP-002] {dropped}/Cargo.toml:1: The crate is no member of the workspace, so no check builds it, tests it or holds it to the map."));
    owed.sort();
    assert_eq!((exit, found), (Some(1), owed));
}

/// A map that is not of its form is a failure, and never a finding, as if a crate were at fault.
///
/// Scenario: a workspace holds one crate in its place. The map is a table that never closes; and then it is this repository's with a key that is none.
///
/// Expected behavior:
/// - each run exits 2, with no finding; it says first that the map is not of its form, then the parser's words, and last to correct it as its comments say.
#[test]
fn a_map_of_a_wrong_form_is_a_failure() {
    let tree = workspace(
        "map-wrong",
        &[("crates/wire", manifest("firstorder-wire", &[]))],
    );
    let map = tree.read("crates/map.toml");
    let right = "reaches = [\"application\"]";
    assert!(map.contains(right));
    let wrong = [
        ("[open\n".to_owned(), "TOML parse error at line 1, "),
        (
            map.replacen(right, "reach = []", 1),
            "unknown field `reach`",
        ),
    ];
    for (text, why) in wrong {
        tree.write("crates/map.toml", &text);

        let (exit, out, err) = tree.xtask("map").whole();

        assert_eq!((exit, out.as_str()), (Some(2), ""), "{err}");
        let opening = "tool `xtask` failed: `crates/map.toml` is not of its form: ";
        assert!(err.starts_with(opening) && err.contains(why), "{err}");
        let fix = " — fix: Correct the file, whose comments say its form.\n";
        assert!(err.ends_with(fix), "{err}");
    }
}

/// A map that is of its form and names what it does not list, or what stands above, is a finding, and no import is judged by it.
///
/// Scenario: the map is planted with one fault at a time: a layer that names a row that is none, a row and a context that may import what stands above them, a context that is listed with nothing said of it, and a layer whose tests may import a name that is no layer: first one that the map does not list, then a row.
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
            "\"utils/outward\", \"utils/pg\",",
            "\"utils/outward\", \"helpers/pg\",",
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
            "contexts = [\"lake\",",
            "contexts = [\"extra\", \"lake\",",
            "lists the context `extra`, and says nothing of it",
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

/// What is outside the workspace is imported by no crate of it, and an import for the tests is held like the code's, but for what its layer's `tests_may_import` names.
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

/// A map or a folder of crates that cannot be read is a failure, and the map is told apart from one that is not there.
///
/// Scenario: a workspace holds one crate, and beside it stands a folder of a crate that is no member. The check runs while nobody may open the map, then while nobody may open that folder, and then with no map.
///
/// Expected behavior:
/// - each run exits 2, with no finding;
/// - the first two say in one line that the map, and the folder, cannot be read, and to see that it can be;
/// - the last says that the map cannot be read, since it is not there, and to put it back.
#[test]
fn a_map_or_a_folder_that_cannot_be_read_is_a_failure() {
    let left = "crates/utils/left";
    let tree = workspace_with(
        "map-unread",
        &[("crates/wire", manifest("firstorder-wire", &[]))],
        &[(left, manifest(&name(left), &[]))],
        "",
    );
    let closed = ["crates/map.toml", left];

    let said = closed.map(|path| tree.closed(path, || tree.xtask("map")).whole());
    tree.run("rm crates/map.toml");
    let (exit, out, err) = tree.xtask("map").whole();

    assert_eq!(said, closed.map(unread));
    assert_eq!((exit, out.as_str()), (Some(2), ""));
    let opening = "tool `xtask` failed: `crates/map.toml` cannot be read: No such file";
    assert!(err.starts_with(opening), "{err}");
    assert!(err.contains(" — fix: Put the map back"), "{err}");
}
