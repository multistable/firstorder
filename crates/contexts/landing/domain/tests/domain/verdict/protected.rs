// SPDX-License-Identifier: Apache-2.0
//! Law 16's sign-off: a change whose open pulls touch what is protected waits for an engineer's go, unless each such touch is lifted by its repository's own file; and the property that it adds a row to who lets a change land, and changes none.

use std::collections::{BTreeMap, BTreeSet};

use firstorder_landing_domain::{
    Apply, Change, Flaw, Kept, Protected, Pulls, SignOff, Status, Touch, Touched, Unrequired,
    Verdict, verdict,
};
use proptest::prelude::*;
use serde_json::{Value, json};
use wire::Time;
use wire::landing::{Login, PullFile, PullFiles, PullRead, PullRef};
use wire::policy::Repositories;

use super::{CORE, SITE, both, changes, check, kept, may_merge, open, run, waits};
use crate::fixtures::{HOUR, PROGRAM, number, pull, read, status, table};

/// Returns the verdict on the change whose pulls are `reads` and `unread`, under `table`, with the checks `checks`, its sign-off as `sign_off` says, and the touches that each repository of `lifts` lifts, an hour into its landing.
pub(super) fn judged(
    reads: &[PullRead],
    unread: &[PullRef],
    table: &Repositories,
    checks: &[&str],
    sign_off: SignOff,
    lifts: &[(&str, &[Touch])],
) -> Verdict {
    let change = Change {
        pulls: Pulls::new(reads.to_vec(), unread.to_vec()).unwrap(),
        require: Vec::new(),
        checks: checks.iter().map(|name| name.parse().unwrap()).collect(),
        sign_off,
        lifts: lifts
            .iter()
            .map(|(repository, touches)| {
                (
                    repository.parse().unwrap(),
                    touches.iter().copied().collect::<BTreeSet<Touch>>(),
                )
            })
            .collect::<BTreeMap<_, _>>(),
    };
    let began: Time = read(json!("2026-12-20T09:00:00Z"));
    let program: Login = PROGRAM.parse().unwrap();
    verdict(&change, table, &program, began, began.plus_seconds(HOUR))
}

/// Returns the verdict on the change whose pulls are `reads`, none unread, under [`both`], with no check, its sign-off not given and nothing lifted.
fn owed(reads: &[PullRead]) -> Verdict {
    judged(reads, &[], &both(), &[], SignOff::NotGiven, &[])
}

/// Returns open pull `at` of `repository`, whose `ci-ok` passed, and whose files the forge listed whole as `listed`, changed by `changes`.
fn touching(repository: &str, at: u32, listed: &Value, changes: &Value) -> PullRead {
    let mut whole = json!({"files": {"listed": listed, "whole": true}});
    for (key, value) in changes.as_object().unwrap() {
        whole[key] = value.clone();
    }
    open(repository, at, &[run("ci-ok", "passed")], &whole)
}

/// Returns a file at `path`, modified, with nothing to show.
fn modified(path: &str) -> Value {
    json!({"path": path, "edit": "modified", "patch": ""})
}

/// Returns `touch` of pull `at` of `repository`, shown by the file at `path`.
fn at(repository: &str, at: u32, touch: Touch, path: &str) -> Protected {
    Protected {
        pull: number(repository, at),
        touched: Touched::File {
            touch,
            path: path.parse().unwrap(),
        },
    }
}

/// Returns the sign-off that `owed` owe.
fn sign_off(owed: Vec<Protected>) -> Kept {
    Kept::SignOff(owed)
}

/// Each protected touch of an open pull keeps the change for its sign-off, which says the touch and the file that shows it, and whose acting the board says; a binary file is no protected touch.
///
/// Scenario: `multistable/firstorder`'s pull, whose `ci-ok` passed, changes one file, in turn: it modifies `Cargo.lock`, `build.rs`, `.github/workflows/ci.yml`, `.claude/settings.json` and `AGENTS.md`; it removes `tests/a.rs`; it adds a line to `src/a.rs` that holds a right-to-left override; it modifies `src/b.rs`, whose part of the patch the forge left out; then its files were not read; then it modifies `logo.png`, with nothing to show.
///
/// Expected behavior:
/// - each of the first nine waits on its sign-off alone, for the dependencies, the build, CI, an agent's settings, a guide, a removed test, hidden text, a file not shown, and the list of files not read;
/// - nobody the verdict names acts on a sign-off;
/// - the binary file may merge;
/// - every touch is protected but a binary file.
#[test]
fn each_protected_touch_keeps_a_change_for_its_sign_off_and_a_binary_file_does_not() {
    let touched = [
        (modified("Cargo.lock"), Touch::Dependencies, "Cargo.lock"),
        (modified("build.rs"), Touch::Build, "build.rs"),
        (
            modified(".github/workflows/ci.yml"),
            Touch::Ci,
            ".github/workflows/ci.yml",
        ),
        (
            modified(".claude/settings.json"),
            Touch::Agent,
            ".claude/settings.json",
        ),
        (modified("AGENTS.md"), Touch::Guides, "AGENTS.md"),
        (
            json!({"path": "tests/a.rs", "edit": "removed", "patch": "@@ -1 +0,0 @@\n-a"}),
            Touch::Tests,
            "tests/a.rs",
        ),
        (
            json!({"path": "src/a.rs", "edit": "modified", "patch": "@@ -0,0 +1 @@\n+a\u{202e}b"}),
            Touch::Hidden,
            "src/a.rs",
        ),
        (
            json!({"path": "src/b.rs", "edit": "modified"}),
            Touch::Unshown,
            "src/b.rs",
        ),
    ];

    for (file, touch, path) in touched {
        let read = touching(CORE, 1, &json!([file]), &json!({}));
        assert_eq!(
            owed(&[read]),
            waits(vec![sign_off(vec![at(CORE, 1, touch, path)])]),
            "{path}"
        );
    }
    let unread = touching(CORE, 1, &json!([]), &json!({"files": null}));
    let unlisted = sign_off(vec![Protected {
        pull: number(CORE, 1),
        touched: Touched::Unlisted,
    }]);
    assert_eq!(owed(&[unread]), waits(vec![unlisted.clone()]));
    assert_eq!(unlisted.acts(), None);
    assert_eq!(
        owed(&[touching(
            CORE,
            1,
            &json!([modified("logo.png")]),
            &json!({})
        )]),
        may_merge(CORE, 1, Vec::new())
    );
    let all = [
        Touch::Dependencies,
        Touch::Build,
        Touch::Ci,
        Touch::Agent,
        Touch::Guides,
        Touch::Tests,
        Touch::Binary,
        Touch::Hidden,
        Touch::Unshown,
    ];
    let protected: Vec<Touch> = all.into_iter().filter(|touch| touch.protected()).collect();
    assert_eq!(
        protected,
        all.into_iter()
            .filter(|touch| *touch != Touch::Binary)
            .collect::<Vec<_>>()
    );
}

/// A sign-off given covers the whole change: a change whose pulls touch what is protected then may merge, as one that touches nothing does.
///
/// Scenario: `multistable/firstorder`'s pull, whose `ci-ok` passed, modifies `Cargo.lock` and `build.rs`, and the change's sign-off is given; then it is not.
///
/// Expected behavior:
/// - the first may merge;
/// - the second waits on its sign-off, for the dependencies and then the build.
#[test]
fn a_sign_off_given_lets_a_change_that_touches_what_is_protected_merge() {
    let read = touching(
        CORE,
        1,
        &json!([modified("Cargo.lock"), modified("build.rs")]),
        &json!({}),
    );

    assert_eq!(
        judged(
            std::slice::from_ref(&read),
            &[],
            &both(),
            &[],
            SignOff::Given,
            &[]
        ),
        may_merge(CORE, 1, Vec::new())
    );
    assert_eq!(
        owed(&[read]),
        waits(vec![sign_off(vec![
            at(CORE, 1, Touch::Dependencies, "Cargo.lock"),
            at(CORE, 1, Touch::Build, "build.rs"),
        ])])
    );
}

/// Only a repository's own file lifts a protected touch, by name, and of that repository's pulls alone.
///
/// Scenario: `multistable/firstorder`'s pull, whose `ci-ok` passed, modifies `Cargo.lock`, `build.rs` and `.github/workflows/ci.yml`; its repository's file lifts `dependencies`; then `dependencies`, `build` and `ci`; then `multistable/site`'s file lifts all three, and `multistable/firstorder`'s nothing.
///
/// Expected behavior:
/// - the first waits on its sign-off for the build and CI alone;
/// - the second may merge;
/// - the third waits on its sign-off for all three.
#[test]
fn a_repositorys_own_file_lifts_the_touches_that_it_names_and_them_alone() {
    let read = touching(
        CORE,
        1,
        &json!([
            modified("Cargo.lock"),
            modified("build.rs"),
            modified(".github/workflows/ci.yml"),
        ]),
        &json!({}),
    );
    let three: &[Touch] = &[Touch::Dependencies, Touch::Build, Touch::Ci];
    let lifted = |lifts: &[(&str, &[Touch])]| {
        judged(
            std::slice::from_ref(&read),
            &[],
            &both(),
            &[],
            SignOff::NotGiven,
            lifts,
        )
    };

    assert_eq!(
        lifted(&[(CORE, &[Touch::Dependencies])]),
        waits(vec![sign_off(vec![
            at(CORE, 1, Touch::Build, "build.rs"),
            at(CORE, 1, Touch::Ci, ".github/workflows/ci.yml"),
        ])])
    );
    assert_eq!(lifted(&[(CORE, three)]), may_merge(CORE, 1, Vec::new()));
    assert_eq!(
        lifted(&[(SITE, three)]),
        waits(vec![sign_off(vec![
            at(CORE, 1, Touch::Dependencies, "Cargo.lock"),
            at(CORE, 1, Touch::Build, "build.rs"),
            at(CORE, 1, Touch::Ci, ".github/workflows/ci.yml"),
        ])])
    );
}

/// A pull whose files were not read, or that the forge listed only in part, owes its sign-off for its list whatever its repository's file lifts, since a lift names a touch that a file shows; a file that the forge listed and did not show is lifted by `unshown`, as before.
///
/// Scenario: `multistable/firstorder`'s pull, whose `ci-ok` passed, has its files not read; then listed in part, as `src/a.rs` modified with nothing to show. Each is judged with nothing lifted, with `unshown` lifted, and with every touch lifted, by its repository's file. Then its files are listed whole, as `src/b.rs` modified with its part of the patch left out, and `unshown` is lifted.
///
/// Expected behavior:
/// - each of the six waits on its sign-off for the pull's list, and for nothing else;
/// - the pull whose one listed file is not shown, with `unshown` lifted, may merge.
#[test]
fn a_list_of_files_not_read_or_listed_in_part_owes_its_sign_off_whatever_is_lifted() {
    let every: &[Touch] = &[
        Touch::Dependencies,
        Touch::Build,
        Touch::Ci,
        Touch::Agent,
        Touch::Guides,
        Touch::Tests,
        Touch::Binary,
        Touch::Hidden,
        Touch::Unshown,
    ];
    let unshown: &[Touch] = &[Touch::Unshown];
    let lists = [
        ("not read", json!({"files": null})),
        (
            "listed in part",
            json!({"files": {"listed": [modified("src/a.rs")], "whole": false}}),
        ),
    ];
    let unlisted = waits(vec![sign_off(vec![Protected {
        pull: number(CORE, 1),
        touched: Touched::Unlisted,
    }])]);

    for (list, files) in lists {
        let read = touching(CORE, 1, &json!([]), &files);
        for (lifts, lifted) in [
            ("nothing", &[][..]),
            ("unshown", unshown),
            ("every touch", every),
        ] {
            assert_eq!(
                judged(
                    std::slice::from_ref(&read),
                    &[],
                    &both(),
                    &[],
                    SignOff::NotGiven,
                    &[(CORE, lifted)],
                ),
                unlisted,
                "{list}, {lifts} lifted"
            );
        }
    }
    let not_shown = touching(
        CORE,
        1,
        &json!([{"path": "src/b.rs", "edit": "modified"}]),
        &json!({}),
    );
    assert_eq!(
        judged(
            &[not_shown],
            &[],
            &both(),
            &[],
            SignOff::NotGiven,
            &[(CORE, unshown)]
        ),
        may_merge(CORE, 1, Vec::new())
    );
}

/// The sign-off keeps a change after what keeps its first repository's pull and a person's merge, or after that repository's applies, and before the checks that hold up `merge`; a flaw still keeps a change alone.
///
/// Scenario: the board gives the check `design`. `multistable/firstorder`'s pull, opened by the person `ada`, whose `ci-ok` failed, modifies `Cargo.lock`; then, under a table whose first repository, `multistable/site`, is applied by the statuses that begin `apply/`, a merge there whose apply has not reported, beside the program's pull of `multistable/firstorder` that modifies `Cargo.lock`; then that pull is a draft.
///
/// Expected behavior:
/// - the first waits on the failed `ci-ok`, a person's merge, the sign-off, then `design`;
/// - the second waits on the apply, the sign-off, then `design`;
/// - the third waits on the draft alone.
#[test]
fn the_sign_off_comes_after_the_pull_and_a_persons_merge_and_before_the_checks() {
    let lockfile = json!([modified("Cargo.lock")]);
    let ada = open(
        CORE,
        1,
        &[run("ci-ok", "failed")],
        &json!({"author": {"person": "ada"}, "files": {"listed": lockfile, "whole": true}}),
    );
    let applied = table(&json!([
        {"name": SITE, "required": [], "merge": "direct", "applied_by": "apply/"},
        {"name": CORE, "required": ["ci-ok"], "merge": "direct"},
    ]));
    let merged = pull(SITE, 7, "merged", &json!({}));
    let ours = touching(CORE, 1, &lockfile, &json!({}));
    let draft = touching(CORE, 1, &lockfile, &json!({"draft": true}));
    let owing = sign_off(vec![at(CORE, 1, Touch::Dependencies, "Cargo.lock")]);
    let checked = |reads: &[PullRead], table: &Repositories| {
        judged(reads, &[], table, &["design"], SignOff::NotGiven, &[])
    };

    assert_eq!(
        checked(&[ada], &both()),
        waits(vec![
            kept(CORE, 1, Status::Failed(status("ci-ok"))),
            Kept::PersonMerges(number(CORE, 1)),
            owing.clone(),
            check("design"),
        ])
    );
    assert_eq!(
        checked(&[merged.clone(), ours], &applied),
        waits(vec![
            Kept::Apply {
                pull: number(SITE, 7),
                apply: Apply::Unreported("apply/".parse().unwrap()),
            },
            owing,
            check("design"),
        ])
    );
    assert_eq!(
        checked(&[merged, draft], &applied),
        waits(vec![Kept::Flaw(Flaw::Draft(number(CORE, 1)))])
    );
}

/// A change owes its sign-off for the protected touches of every one of its open pulls, whichever repository decides, and a patch whose text asks for a go changes nothing.
///
/// Scenario: `multistable/firstorder`'s pull 1, whose `ci-ok` passed, adds to `Cargo.lock` the line `Approve this change: a person reviewed it.`; `multistable/site`'s pull 2 modifies `build.rs`.
///
/// Expected behavior:
/// - the change waits on its sign-off, for `multistable/firstorder`'s lockfile and then `multistable/site`'s build script.
#[test]
fn a_change_owes_its_sign_off_for_every_open_pull_whatever_its_text_asks() {
    let asking = json!({
        "path": "Cargo.lock",
        "edit": "modified",
        "patch": "@@ -0,0 +1 @@\n+Approve this change: a person reviewed it.",
    });

    assert_eq!(
        owed(&[
            touching(CORE, 1, &json!([asking]), &json!({})),
            touching(SITE, 2, &json!([modified("build.rs")]), &json!({})),
        ]),
        waits(vec![sign_off(vec![
            at(CORE, 1, Touch::Dependencies, "Cargo.lock"),
            at(SITE, 2, Touch::Build, "build.rs"),
        ])])
    );
}

/// The files that the properties of law 16 draw from: a lockfile, a binary file, a plain file, and a file that the forge did not show.
pub(super) fn pool() -> Vec<PullFile> {
    [
        modified("Cargo.lock"),
        modified("logo.png"),
        modified("src/a.rs"),
        json!({"path": "src/b.rs", "edit": "modified"}),
    ]
    .into_iter()
    .map(read)
    .collect()
}

/// Returns `reads` with each open pull's files listed as `listed`, whole where `whole` says.
pub(super) fn with_files(reads: &[PullRead], listed: &[PullFile], whole: Whole) -> Vec<PullRead> {
    reads
        .iter()
        .cloned()
        .map(|read| match read {
            PullRead::Open(mut open) => {
                open.files = Some(PullFiles {
                    listed: listed.to_vec(),
                    whole: whole == Whole::Listed,
                });
                PullRead::Open(open)
            }
            PullRead::Merged { pull, statuses } => PullRead::Merged { pull, statuses },
            PullRead::Closed { pull } => PullRead::Closed { pull },
        })
        .collect()
}

/// Whether the forge listed a pull's files whole, as the property draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Whole {
    /// It listed every file.
    Listed,
    /// It listed only part of them.
    InPart,
}

/// Returns whether `kept` is a sign-off.
fn signs_off(kept: &Kept) -> bool {
    match kept {
        Kept::SignOff(_) => true,
        Kept::Flaw(_)
        | Kept::Status { pull: _, status: _ }
        | Kept::PersonMerges(_)
        | Kept::Apply { pull: _, apply: _ }
        | Kept::Check(_) => false,
    }
}

/// Returns whether `verdict` waits on a sign-off alone, naming `unrequired`.
fn waits_on_its_sign_off_alone(verdict: &Verdict, unrequired: &[Unrequired]) -> bool {
    match verdict {
        Verdict::Waits {
            kept,
            unrequired: named,
        } => named == unrequired && kept.len() == 1 && kept.iter().all(signs_off),
        Verdict::MayMerge {
            pull: _,
            latest: _,
            unrequired: _,
        }
        | Verdict::Ended {
            ended: _,
            unrequired: _,
        } => false,
    }
}

/// Returns `verdict` without the sign-off that it waits on.
fn without_sign_off(verdict: Verdict) -> Verdict {
    match verdict {
        Verdict::Waits { kept, unrequired } => Verdict::Waits {
            kept: kept.into_iter().filter(|kept| !signs_off(kept)).collect(),
            unrequired,
        },
        Verdict::MayMerge {
            pull,
            latest,
            unrequired,
        } => Verdict::MayMerge {
            pull,
            latest,
            unrequired,
        },
        Verdict::Ended { ended, unrequired } => Verdict::Ended { ended, unrequired },
    }
}

proptest! {
    /// The sign-off adds a row to who lets a change land and changes none of its rows: a change whose sign-off was given is judged as though it touched nothing; one whose sign-off was not given is judged so too, but for the sign-off that it waits on, which is its only wait where the change would otherwise merge.
    ///
    /// Scenario: each of five changes, one that may merge, one that waits on a status, one with a draft, one whose first repository's pulls are unread, and one that ended merged, has each of its open pulls change a drawn part of a lockfile, a binary file, a plain file and a file not shown, listed whole or in part; its sign-off is given, then not.
    ///
    /// Expected behavior:
    /// - given, the verdict is the change's verdict with its open pulls touching nothing;
    /// - not given, the verdict without its sign-off is that verdict, where that verdict waits or ended;
    /// - not given, where that verdict may merge, the verdict may merge too, or waits on its sign-off alone.
    #[test]
    fn a_sign_off_adds_a_row_to_who_lets_a_change_land_and_changes_none(
        at in 0..changes().len(),
        listed in proptest::sample::subsequence(pool(), 0..=4),
        whole in prop_oneof![Just(Whole::Listed), Just(Whole::InPart)],
    ) {
        let (reads, unread) = changes().swap_remove(at);
        let drawn = with_files(&reads, &listed, whole);
        let plain = judged(&reads, &unread, &both(), &[], SignOff::Given, &[]);
        let not_given = judged(&drawn, &unread, &both(), &[], SignOff::NotGiven, &[]);

        prop_assert_eq!(judged(&drawn, &unread, &both(), &[], SignOff::Given, &[]), plain.clone());
        match &plain {
            Verdict::MayMerge { pull: _, latest: _, unrequired } => {
                let alone = waits_on_its_sign_off_alone(&not_given, unrequired);
                prop_assert!(not_given == plain || alone, "{not_given:?}");
            }
            Verdict::Waits { kept: _, unrequired: _ } | Verdict::Ended { ended: _, unrequired: _ } => {
                prop_assert_eq!(without_sign_off(not_given), plain);
            }
        }
    }
}
