// SPDX-License-Identifier: Apache-2.0
//! What a change owes, by the kind of each path that it changes, read against one workspace of seven crates and three members.

use std::collections::BTreeSet;

use proptest::prelude::*;

use super::{Given, Kind, Owed, dependants, included, kinds, locked, owed};
use crate::checks::workspace::{Crate, Import, Part};
use crate::members::Member;

/// The paths that the door holds.
const HELD: [&str; 3] = ["tools/xtask", "Cargo.toml", "crates/map.toml"];

/// A crate as [`CRATES`] lists it: its folder, its name, and each folder that it imports, for its code or its tests alone.
type Listed = (&'static str, &'static str, &'static [(&'static str, Part)]);

/// Each crate, by its folder, its name, and what it imports for its code or its tests alone. `t`'s tests alone import `b`, and `u` imports `t`; `a/inner` stands in `a`'s folder; `lone` imports nothing, and nothing imports it.
const CRATES: [Listed; 8] = [
    ("crates/wire", "wire", &[]),
    ("crates/a", "a", &[("crates/wire", Part::Code)]),
    ("crates/a/inner", "inner", &[]),
    ("crates/b", "b", &[("crates/a", Part::Code)]),
    ("crates/t", "t", &[("crates/b", Part::Tests)]),
    ("crates/u", "u", &[("crates/t", Part::Code)]),
    ("crates/lone", "lone", &[]),
    ("tools/xtask", "xtask", &[]),
];

/// The members: `crates` publishes the contracts and the manifest, and `packaging` reads it; `docs` reads nothing.
const MEMBERS: [(&str, &str); 3] = [
    (
        "crates",
        "holds = \"The crates.\"\npublishes = [\"contracts\", \"Cargo.toml\"]",
    ),
    (
        "packaging",
        "holds = \"The packages.\"\nreads = [\"crates\"]",
    ),
    ("docs", "holds = \"The pages.\""),
];

/// Returns the crates of [`CRATES`].
fn crates() -> Vec<Crate> {
    let import = |(folder, part): &(&str, Part)| Import {
        folder: (*folder).to_owned(),
        name: folder.rsplit('/').next().unwrap_or_default().to_owned(),
        line: 1,
        part: *part,
    };
    let one = |(folder, name, imports): &Listed| Crate {
        folder: (*folder).to_owned(),
        name: (*name).to_owned(),
        named_at: 1,
        manifest: String::new(),
        imports: imports.iter().map(import).collect(),
    };
    CRATES.iter().map(one).collect()
}

/// Returns the members of [`MEMBERS`], as `members.toml` would give them.
fn members() -> Result<Vec<(String, Member)>, toml::de::Error> {
    let one = |(name, text): &(&str, &str)| Ok(((*name).to_owned(), toml::from_str(text)?));
    MEMBERS.iter().map(one).collect()
}

/// Returns what `changed` owes, where `a` includes `contracts/x.json` and the change to the lock moves what `lone` imports.
fn owing(changed: &[&str]) -> Result<Owed, toml::de::Error> {
    owing_where(changed, &["crates/lone"])
}

/// Returns what `changed` owes, where `a` includes `contracts/x.json` and the change to the lock moves what the crates of the folders `locked` import.
fn owing_where(changed: &[&str], locked: &[&str]) -> Result<Owed, toml::de::Error> {
    let (crates, members) = (crates(), members()?);
    let held: Vec<String> = HELD.map(str::to_owned).into();
    let included = [("contracts/x.json".to_owned(), "crates/a".to_owned())];
    let locked: BTreeSet<String> = locked.iter().map(|folder| (*folder).to_owned()).collect();
    let given = Given {
        held: &held,
        members: &members,
        crates: &crates,
        included: &included,
        locked: &locked,
    };
    let changed: Vec<String> = changed.iter().map(|path| (*path).to_owned()).collect();
    Ok(owed(&changed, &given))
}

/// Returns the kinds of `path`, read as [`owing`] reads it.
fn kinds_of(path: &str) -> Result<BTreeSet<Kind>, toml::de::Error> {
    let (crates, members) = (crates(), members()?);
    let held: Vec<String> = HELD.map(str::to_owned).into();
    let included = [("contracts/x.json".to_owned(), "crates/a".to_owned())];
    let locked = BTreeSet::new();
    let given = Given {
        held: &held,
        members: &members,
        crates: &crates,
        included: &included,
        locked: &locked,
    };
    Ok(kinds(path, &given))
}

/// Returns what is owed of these members and crates.
fn some(members: &[&str], crates: &[&str]) -> Owed {
    let set = |all: &[&str]| all.iter().map(|one| (*one).to_owned()).collect();
    Owed::Some {
        members: set(members),
        crates: set(crates),
    }
}

/// A file of a crate owes that crate's tests, and those of each crate that imports it for its code, to any depth, and of each whose tests import one of those.
///
/// Scenario: a change to a file of `wire`, which `a` imports, which `b` imports, whose tests alone `t` imports, which `u` imports; and a change to `b` alone.
///
/// Expected behavior:
/// - `wire` owes `wire`, `a`, `b` and `t`, and the checks of `crates`;
/// - `u` is not owed, since `t`'s code does not import `b`;
/// - `b` owes `b` and `t`.
#[test]
fn a_crate_owes_its_dependants_to_any_depth_and_tests_one_further() {
    assert_eq!(
        owing(&["crates/wire/src/lib.rs"]).unwrap(),
        some(&["crates"], &["a", "b", "t", "wire"])
    );
    assert_eq!(
        owing(&["crates/b/tests/b.rs"]).unwrap(),
        some(&["crates"], &["b", "t"])
    );
}

/// A file is its nearest crate's, where one crate's folder holds another's.
///
/// Scenario: a file of `crates/a/inner`, which stands in `crates/a`.
///
/// Expected behavior:
/// - it is `inner`'s alone, and owes `inner` and not `a`.
#[test]
fn a_file_is_its_nearest_crate_s() {
    assert_eq!(
        kinds_of("crates/a/inner/src/lib.rs").unwrap(),
        BTreeSet::from([
            Kind::Crate("crates/a/inner".to_owned()),
            Kind::Member("crates".to_owned())
        ])
    );
    assert_eq!(
        owing(&["crates/a/inner/src/lib.rs"]).unwrap(),
        some(&["crates"], &["inner"])
    );
}

/// A file that a crate includes owes that crate, and a path that a member publishes owes each member that reads it.
///
/// Scenario: a change to `contracts/x.json`, which `a` includes and `crates` publishes, and which no member's folder holds; and one to `contracts/y.json`, which nothing includes.
///
/// Expected behavior:
/// - `x.json` is included by `a` and published by `crates`;
/// - it owes `a` with its dependants, and so `crates`, which holds them, and `packaging`, which reads `crates`;
/// - `y.json` owes `packaging` alone.
#[test]
fn an_included_file_owes_its_crate_and_a_published_one_its_readers() {
    assert_eq!(
        kinds_of("contracts/x.json").unwrap(),
        BTreeSet::from([
            Kind::Included("crates/a".to_owned()),
            Kind::Published("crates".to_owned())
        ])
    );
    assert_eq!(
        owing(&["contracts/x.json"]).unwrap(),
        some(&["crates", "packaging"], &["a", "b", "t"])
    );
    assert_eq!(
        owing(&["contracts/y.json"]).unwrap(),
        some(&["packaging"], &[])
    );
}

/// A change to the lock owes the crates whose locked dependencies it moves.
///
/// Scenario: a change to `Cargo.lock` that moves what `lone` imports.
///
/// Expected behavior:
/// - it is the lock, and owes `lone` alone, with `crates`, which holds it.
#[test]
fn the_lock_owes_the_crates_whose_dependencies_it_moves() {
    assert_eq!(
        kinds_of("Cargo.lock").unwrap(),
        BTreeSet::from([Kind::Lock])
    );
    assert_eq!(
        owing(&["Cargo.lock"]).unwrap(),
        some(&["crates"], &["lone"])
    );
}

/// A change to a crate's manifest owes every crate's tests, and not every member's checks: cargo unifies the features of the dependencies over the whole build, so one manifest can change what any crate is built with.
///
/// Scenario: a change to the manifest of `b`, which `lone` does not reach and which reaches no member but `crates`; then the same with a file of `docs`.
///
/// Expected behavior:
/// - the manifest is `b`'s file, a manifest, and `crates`' file;
/// - it owes the tests of every crate, the tool's and `lone`'s among them, with `crates`, and not `packaging`;
/// - beside `docs/a.md` it owes `docs` too.
#[test]
fn a_crate_s_manifest_owes_every_crate_s_tests() {
    assert_eq!(
        kinds_of("crates/b/Cargo.toml").unwrap(),
        BTreeSet::from([
            Kind::Crate("crates/b".to_owned()),
            Kind::Manifest,
            Kind::Member("crates".to_owned())
        ])
    );
    let every: Vec<&str> = CRATES.iter().map(|(_, name, _)| *name).collect();
    assert_eq!(
        owing(&["crates/b/Cargo.toml"]).unwrap(),
        some(&["crates"], &every)
    );
    assert_eq!(
        owing(&["crates/b/Cargo.toml", "docs/a.md"]).unwrap(),
        some(&["crates", "docs"], &every)
    );
}

/// A held path owes everything, even where it is also a crate's file or published, and so does a change of nothing.
///
/// Scenario: a change to a file of the tool, which is a crate; one to the manifest, which `crates` publishes; one to the map in `crates`' folder, beside a file of `lone`; and one that changes nothing.
///
/// Expected behavior:
/// - each owes everything.
#[test]
fn a_held_path_owes_everything() {
    assert!(
        kinds_of("tools/xtask/src/main.rs")
            .unwrap()
            .contains(&Kind::Held)
    );
    for changed in [
        &["tools/xtask/src/main.rs"][..],
        &["Cargo.toml"],
        &["crates/lone/src/lib.rs", "crates/map.toml"],
        &[],
    ] {
        assert_eq!(owing(changed).unwrap(), Owed::Everything, "{changed:?}");
    }
}

/// A change that reaches a crate whose folder the door holds owes everything, as a change to its files does, since no member's tests run that crate's.
///
/// Scenario: a change to `Cargo.lock` that moves what the tool imports, which no file of the tool changes; then one that moves what the tool and `lone` import.
///
/// Expected behavior:
/// - each owes everything.
#[test]
fn a_held_crate_reached_by_the_lock_owes_everything() {
    for locked in [&["tools/xtask"][..], &["crates/lone", "tools/xtask"]] {
        assert_eq!(
            owing_where(&["Cargo.lock"], locked).unwrap(),
            Owed::Everything,
            "{locked:?}"
        );
    }
}

/// A path of a member's folder that no crate holds owes that member's checks and no crate's tests, unless the member holds crates, whose tests are all that it owes; and a path of no kind owes no member's checks and no test.
///
/// Scenario: a change to `docs/a.md`; to `crates/AGENTS.md`, which no crate's folder holds, in the folder of `crates`, which holds crates; and to `README.md`, which nothing holds, includes or publishes.
///
/// Expected behavior:
/// - `docs/a.md` owes `docs`;
/// - `crates/AGENTS.md` owes no crate, and so no check of `crates`;
/// - `README.md` is of no kind, and owes no member's checks and no test.
#[test]
fn a_path_of_no_crate_owes_its_member_s_checks_or_no_test() {
    assert_eq!(owing(&["docs/a.md"]).unwrap(), some(&["docs"], &[]));
    assert_eq!(owing(&["crates/AGENTS.md"]).unwrap(), some(&[], &[]));
    assert_eq!(kinds_of("README.md").unwrap(), BTreeSet::new());
    assert_eq!(owing(&["README.md"]).unwrap(), some(&[], &[]));
}

/// The dependants of no crate are none.
///
/// Scenario: the dependants of an empty set.
///
/// Expected behavior:
/// - none.
#[test]
fn no_crate_reaches_none() {
    assert_eq!(dependants(&BTreeSet::new(), &crates()), BTreeSet::new());
}

/// A literal include is read from the file's own folder, and a name that is no plain literal, or that leaves the root, is not.
///
/// Scenario: a test of `a` includes the contracts by a path up to the root, a file beside it with space inside the call, a name built by a macro, one with an escape, and one above the root.
///
/// Expected behavior:
/// - the first two are read, from the root;
/// - the others are not.
#[test]
fn a_literal_include_is_read_from_its_file_s_folder() {
    let text = r#"
        const X: &str = include_str!("../../../../contracts/x.json");
        const Y: &[u8] = include_bytes! ( "y.bin" );
        const Z: &str = include_str!(concat!(env!("OUT_DIR"), "/z"));
        const E: &str = include_str!("e\"scaped");
        const U: &str = include_str!("../../../../../up.json");
    "#;
    assert_eq!(
        included("crates/a/tests/a/x.rs", text),
        ["contracts/x.json", "crates/a/tests/a/y.bin"]
    );
}

/// A lock that moves a package owes each crate of the workspace that imports it, to any depth, and no other.
///
/// Scenario: two crates of the workspace, `wire`, which imports `serde`, and `lone`, which imports `itoa` through `ryu`; the change moves `itoa` from 1.0.0 to 1.0.1. Then a base that has no lock.
///
/// Expected behavior:
/// - `lone` is owed, through `ryu`, and `wire` is not;
/// - from no lock, every crate that the lock holds is owed.
#[test]
fn a_moved_package_owes_the_crates_that_import_it() {
    let lock = |itoa: &str| {
        format!(
            r#"
            version = 4
            [[package]]
            name = "wire"
            version = "0.0.0"
            dependencies = ["serde"]
            [[package]]
            name = "lone"
            version = "0.0.0"
            dependencies = ["ryu"]
            [[package]]
            name = "ryu"
            version = "1.0.0"
            source = "registry+https://github.com/rust-lang/crates.io-index"
            dependencies = ["itoa"]
            [[package]]
            name = "itoa"
            version = "{itoa}"
            source = "registry+https://github.com/rust-lang/crates.io-index"
            [[package]]
            name = "serde"
            version = "1.0.0"
            source = "registry+https://github.com/rust-lang/crates.io-index"
            "#
        )
    };
    let (base, head) = (lock("1.0.0"), lock("1.0.1"));

    assert_eq!(
        locked(Some(&base), Some(&head), &crates()).unwrap(),
        BTreeSet::from(["crates/lone".to_owned()])
    );
    assert_eq!(
        locked(None, Some(&head), &crates()).unwrap(),
        BTreeSet::from(["crates/lone".to_owned(), "crates/wire".to_owned()])
    );
}

/// What is owed is printed as three lines.
///
/// Scenario: everything; and two members with one crate.
///
/// Expected behavior:
/// - everything is `whole=yes`, with no member and no crate;
/// - the other names each, in order.
#[test]
fn what_is_owed_prints_as_three_lines() {
    assert_eq!(Owed::Everything.print(), "whole=yes\nmembers=\ncrates=\n");
    assert_eq!(
        some(&["packaging", "crates"], &["wire"]).print(),
        "whole=no\nmembers=crates packaging\ncrates=wire\n"
    );
}

/// Every path that a change may name in this workspace, of every kind, with the name of the crate that holds it, as this table states it: the crate of the nearest folder, or none.
const PATHS: [(&str, Option<&str>); 15] = [
    ("crates/wire/src/lib.rs", Some("wire")),
    ("crates/b/Cargo.toml", Some("b")),
    ("crates/a/src/lib.rs", Some("a")),
    ("crates/a/inner/src/lib.rs", Some("inner")),
    ("crates/b/tests/b.rs", Some("b")),
    ("crates/t/src/lib.rs", Some("t")),
    ("crates/u/src/lib.rs", Some("u")),
    ("crates/lone/src/lib.rs", Some("lone")),
    ("crates/AGENTS.md", None),
    ("contracts/x.json", None),
    ("Cargo.lock", None),
    ("docs/a.md", None),
    ("README.md", None),
    ("tools/xtask/src/main.rs", Some("xtask")),
    ("crates/map.toml", None),
];

/// The paths of [`PATHS`] alone.
fn paths() -> Vec<&'static str> {
    PATHS.iter().map(|(path, _)| *path).collect()
}

proptest! {
    // A failing case is printed and kept nowhere: a unit test writes nothing to the disk.
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// Whatever else a change holds, each crate whose file it changes is owed, or everything is.
    ///
    /// Scenario: any set of the paths that holds at least one.
    ///
    /// Expected behavior:
    /// - what is owed is everything, or names each crate that [`PATHS`] says holds a changed path.
    #[test]
    fn a_changed_crate_is_always_owed(changed in prop::sample::subsequence(PATHS.to_vec(), 1..=PATHS.len())) {
        let named: Vec<&str> = changed.iter().map(|(path, _)| *path).collect();
        let owed = owing(&named).map_err(|error| TestCaseError::fail(error.to_string()))?;
        if let Owed::Some { crates: owed, .. } = owed {
            for (path, holder) in &changed {
                if let Some(name) = holder {
                    prop_assert!(owed.contains(*name), "{path} of {name} in {named:?}");
                }
            }
        }
    }

    /// Whatever else a change holds, and whatever its lock moves, `crates`, whose folder holds every crate of the workspace but the tool, which the door holds, is owed exactly where a crate is, so that the crates' tests owed are run, and none is run for a change that owes none.
    ///
    /// Scenario: any set of the paths that holds at least one, with a change to the lock that moves what `lone` imports, what the tool imports, both, or neither.
    ///
    /// Expected behavior:
    /// - what is owed is everything, or names `crates` where it names a crate, and only there.
    #[test]
    fn the_member_of_the_crates_is_owed_exactly_where_a_crate_is(
        changed in prop::sample::subsequence(paths(), 1..=PATHS.len()),
        locked in prop::sample::subsequence(vec!["crates/lone", "tools/xtask"], 0..=2),
    ) {
        let owed = owing_where(&changed, &locked).map_err(|error| TestCaseError::fail(error.to_string()))?;
        if let Owed::Some { members, crates } = owed {
            prop_assert_eq!(members.contains("crates"), !crates.is_empty(), "{:?}", changed);
        }
    }

    /// Whatever else a change holds, a held path in it owes everything.
    ///
    /// Scenario: any set of the paths, with one held path added.
    ///
    /// Expected behavior:
    /// - everything is owed.
    #[test]
    fn a_held_path_always_owes_everything(
        changed in prop::sample::subsequence(paths(), 0..=PATHS.len()),
        held in prop::sample::select(HELD.to_vec()),
    ) {
        let mut changed = changed;
        changed.push(held);
        let owed = owing(&changed).map_err(|error| TestCaseError::fail(error.to_string()))?;
        prop_assert_eq!(owed, Owed::Everything);
    }
}
