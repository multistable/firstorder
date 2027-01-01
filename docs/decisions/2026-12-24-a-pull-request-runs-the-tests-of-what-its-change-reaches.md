# A pull request runs every check that runs no test, and the tests of what its change reaches

Status: narrowed by 2027-01-01-the-tests-of-a-change-run-beside-its-checks-on-two-machines-of-their-own.md

## Context

- **What a pull request ran.** The plan of a pull request ([`tools/xtask/src/ci/plan.rs`](../../tools/xtask/src/ci/plan.rs)) owed the checks of each member whose folder the change touches, and of each member that reads one of those, however far. Both `packaging` and `typescript` read `crates`, so a change to any crate owed the checks of all three, each whole: every test of every crate, the producer's cases and the client's tests. The tests of the crates were most of the run: 271 of its 368 seconds in one run of `verify`.
- **What a change reaches.** `cargo xtask ci owed --between <base> <head>` ([`tools/xtask/src/ci/owed.rs`](../../tools/xtask/src/ci/owed.rs)) reads a change by the kind of each path. A path that the door holds owes everything, and so does a change that reaches a crate whose folder the door holds. A crate's file, a file that a crate names by a literal include, and a change to the lock that moves a crate's dependencies each owe that crate's tests, with those of every crate that depends on it; a change to a crate's manifest owes every crate's tests, since cargo unifies the features of the dependencies over the whole build. A member's file owes that member's checks, and a path that a member publishes owes those of each member that reads it. Until this change, no run read this answer.
- **What a member reads.** `members.toml` declares what each member publishes and reads. The producer and the client read the contracts, the manifests and the lock that `crates` publishes, not the crates' code.

## Decision

- **A pull request's plan owes what its change reaches.** `ci plan` takes the answer of `ci owed`, and prints the crates whose tests the run owes in a line of their own, `crates=`, beside `members=`. A member is owed by a change to its own paths, and by a change to a path that a member it reads publishes. A member whose folder holds crates is owed exactly where one of its crates is.
- **Every pull request runs every check that runs no test,** the repository's among them, once: `cargo xtask verify --fast`. Then it runs the tests of each member that the plan names, with `cargo xtask verify --tests --member <name> --crates <crates>`.
- **The tests of the crates run for the crates that are owed alone.** Nextest builds the workspace's tests as ever, and runs those of the owed crates alone, by a filter for each, `-E package(=<crate>)`. The other checks of the crates run as they are.
- **What stays whole.** A change to a held path, or to nothing, owes everything, as before. So does a plan of the base that names a member that the change no longer has. A plan of the base with no line `crates=`, as a planner older than this one prints it, owes every crate's tests, so such a planner narrows nothing. A change that owes every member and every crate runs `verify` whole. Every run of `main`, of the schedule and by hand owes everything.

## Alternatives

- **Keep the members' reads as they are, and narrow the crates alone.** Refused: a change to any crate would still owe the producer's cases and the client's tests, which read what `crates` publishes and none of its code.
- **Declare what each member reads in finer paths.** Refused: what a member reads is declared, and true. The plan uses what is already declared, and the published paths say what is read.
- **A path filter in the workflow.** Refused: the workflow decides nothing, and every run reports its one required check.
- **Narrow the checks that run no test too.** Refused: they are a minute of the run, and the lints and the workspace's checks read every crate at once.
- **Build the owed crates alone, with `--package` in place of `--workspace`.** Refused: cargo unifies the features of the dependencies over the packages that it is asked for, so a build of fewer crates builds again the dependencies that the workspace's build had kept, here 18 of the 31 that it compiled for one change of five crates. The build stays the workspace's, which the cache keeps, and the run is what is narrowed.

## Consequences

- A change to a crate runs the tests of that crate and of each crate that depends on it, and no other member's tests unless it touches what that member reads. A change to the published language reaches most of the crates, and runs most of their tests.
- What a pull request's run does not see, `main`'s whole run finds, one merge later: a file that a crate reads while it is built or while it runs, and a file that a crate names in any other way than by a literal `include_str!` or `include_bytes!`.
- A run that is not whole judges no entry of the list of known findings; `main`'s run judges it at every merge.
