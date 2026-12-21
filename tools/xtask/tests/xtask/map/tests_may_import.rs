// SPDX-License-Identifier: Apache-2.0
//! What the map's `tests_may_import` lets a layer's tests import, held to a workspace of the test's own: what the tests may import, what the code may not, the crate itself, a crate that a manifest names for both, and the line of each finding in every form of table.

use super::{manifest, name, said, workspace};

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

/// A crate's tests import the crate itself, so that a feature of its own turns on for them, and the map says nothing of that import.
///
/// Scenario: the board's `infrastructure` has a feature `testing`, and names itself under `[dev-dependencies]`, by another name than its package's, with that feature.
///
/// Expected behavior:
/// - the run exits 0, with no finding.
#[test]
fn a_crates_tests_import_the_crate_itself() {
    let folder = "crates/contexts/board/infrastructure";
    let named = name(folder);
    let itself = format!(
        "{}[features]\ntesting = []\n[dev-dependencies]\nboard-infrastructure = {{ path = \"{{root}}/{folder}\", package = \"{named}\", features = [\"testing\"] }}\n",
        manifest(&named, &[])
    );
    let tree = workspace("map-itself", &[(folder, itself)]);

    let found = said(&tree.xtask("map"));

    assert_eq!(found, (Some(0), Vec::new()));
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

/// The finding of a layer's tests names each layer that they may import once, where the map names one in both of the layer's lists or twice in one.
///
/// Scenario: the map's `application` names `ports` in `tests_may_import` as well as in `may_import`, and `infrastructure` twice there; the tests of an application import a layer above their own.
///
/// Expected behavior:
/// - the one finding lists `ports` and `infrastructure` once each, in the order of the two lists.
#[test]
fn a_layer_that_the_map_names_twice_is_said_once() {
    let (application, above) = (
        "crates/contexts/flow/application",
        "crates/contexts/flow/processes",
    );
    let crates = [
        (above, manifest(&name(above), &[])),
        (application, tested(&name(application), &[], &[above])),
    ];
    let tree = workspace("map-twice", &crates);
    let map = tree.read("crates/map.toml");
    let right = "tests_may_import = [\"infrastructure\"]";
    assert!(map.contains(right), "{right}");
    let twice = "tests_may_import = [\"ports\", \"infrastructure\", \"infrastructure\"]";
    tree.write("crates/map.toml", &map.replacen(right, twice, 1));

    let (exit, found) = said(&tree.xtask("map"));

    let owed = "[MAP-001] crates/contexts/flow/application/Cargo.toml:6: The crate imports `firstorder-flow-processes`, and the tests of the layer `application` may import `ports`, `domain`, `mechanisms`, `wire`, `infrastructure` alone.";
    assert_eq!((exit, found), (Some(1), vec![owed.to_owned()]));
}

/// A finding stands at the line that names the import for its part, where a manifest gives the crate a table of its own or names it under a target's table.
///
/// Scenario: the map lets the tests of an `application` import the `infrastructure` of their own context. One application's code imports its `infrastructure` in a table of that crate alone, `[dependencies.<name>]`; another's tests import a layer above their own in a table of that crate alone, `[dev-dependencies.<name>]`; and a third's tests import a layer above their own under `[target.'cfg(unix)'.dev-dependencies]`.
///
/// Expected behavior:
/// - the first two are each one finding at the heading of the crate's own table, the manifest's fourth line;
/// - the third is one finding at the line under the target's table that names the crate, the fifth;
/// - each says who may: the tests alone, or what the tests may;
/// - nothing else is.
#[test]
fn a_finding_stands_at_its_parts_line_in_a_table_of_its_own_or_a_targets() {
    let of = |context: &str, layer: &str| format!("crates/contexts/{context}/{layer}");
    let alone = |folder: String| {
        let text = manifest(&name(&folder), &[]);
        (folder, text)
    };
    let tabled = |folder: String, tables: String| {
        let text = format!(
            "[package]\nname = \"{}\"\nedition = \"2024\"\n{tables}",
            name(&folder)
        );
        (folder, text)
    };
    let path = |folder: &str| format!("path = \"{{root}}/{folder}\"");
    let (store, above) = (of("board", "infrastructure"), of("landing", "processes"));
    let (also_above, target) = (of("access", "processes"), "target.'cfg(unix)'");
    let crates = [
        alone(store.clone()),
        alone(above.clone()),
        alone(also_above.clone()),
        tabled(
            of("board", "application"),
            format!("[dependencies.{}]\n{}\n", name(&store), path(&store)),
        ),
        tabled(
            of("landing", "application"),
            format!("[dev-dependencies.{}]\n{}\n", name(&above), path(&above)),
        ),
        tabled(
            of("access", "application"),
            format!(
                "[{target}.dev-dependencies]\n{} = {{ {} }}\n",
                name(&also_above),
                path(&also_above)
            ),
        ),
    ];
    let crates: Vec<(&str, String)> = crates
        .iter()
        .map(|(folder, text)| (folder.as_str(), text.clone()))
        .collect();
    let tree = workspace("map-tables", &crates);

    let (exit, mut found) = said(&tree.xtask("map"));
    found.sort();

    let tests = "the tests of the layer `application` may import `ports`, `domain`, `mechanisms`, `wire`, `infrastructure` alone";
    let mut owed = vec![
        "[MAP-001] crates/contexts/board/application/Cargo.toml:4: The crate imports `firstorder-board-infrastructure`, and the tests of the layer `application` alone may import `infrastructure`, under `[dev-dependencies]`.".to_owned(),
        format!("[MAP-001] crates/contexts/landing/application/Cargo.toml:4: The crate imports `firstorder-landing-processes`, and {tests}."),
        format!("[MAP-001] crates/contexts/access/application/Cargo.toml:5: The crate imports `firstorder-access-processes`, and {tests}."),
    ];
    owed.sort();
    assert_eq!((exit, found), (Some(1), owed));
}
