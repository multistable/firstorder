# The tests of a change run beside its checks, on two machines of their own

Status: accepted

## Context

- **What this narrows.** [A pull request runs every check that runs no test, and the tests of what its change reaches](2026-12-24-a-pull-request-runs-the-tests-of-what-its-change-reaches.md) says which tests a pull request owes, that it runs them after the checks that run none, and that a change which owes everything "runs `verify` whole". The first still holds. The other two hold of no pull request any longer: this record decides where its tests run, and when.
- **What the order cost.** No test needs what a check finds, and no check what a test finds, and yet a change waited for the one and then for the other. The older record counts the tests of the crates alone at 271 of the 368 seconds of one run.
- **What one machine did.** Where a change owed everything, one machine ran the tests of every member at once; on `main` it ran every other check beside them too. On a slow machine the check `crates/test` was ended at its limit with every test passed, and a test that an idle machine ends in half a second was ended at its own limit of 4 seconds. So a run was red where nothing was wrong. The first limit was 600 seconds: [`members.toml`](../../members.toml) has a longer one now, and says what the check takes on a slow machine. The second stands in [`.config/nextest.toml`](../../.config/nextest.toml).
- **What such a run does.** The limit of a check ends what hangs, and that of a test finds what is slow. Once a healthy run can reach either, a red run says nothing, and whoever reads it learns to run it again.

## Decision

- **The tests that a pull request owes begin when its checks do, and not after them,** in jobs of their own.
- **There are two such jobs, each on a machine of its own.** One runs the program's tests, with the database that they ask for. The other runs those of every other member, the repository's tool among them. A change that owes the tests of one job starts that job and not the other, and a change that owes no test starts neither.
- **Every member that has a test is in one of the two,** a new one as well, and the one check that the repository requires asks for each of the two that the change owes.
- **Where one run of `verify` holds every check, as on `main` and on a person's own machine, its tests begin once every other check has ended,** so that a test shares its machine with other tests alone. Those of the member `tools` begin once the program's have ended, since side by side the two would run twice as many tests as the machine has cores.

## Alternatives

- **The tests after the checks, as before.** Refused: it saves a machine or two, and each change that owes a test waits for two things, one after the other.
- **One job for every test, beside the checks.** It was taken first, and refused once the check `crates/test` had reached its limit there, on a slow machine, with every test passed.
- **Longer limits alone.** Refused: the limits of the checks were made longer as well, so that a slow machine has room, but the tests would still slow one another, and a longer limit for each test would let a slow one by.
- **One larger machine.** Refused: each run that owes a test would pay for it, where the second small one is paid for only by a change that owes the tests of both.
- **The program's tests over several machines.** Refused while one machine ends them in time: each would start a database of its own, and build the workspace's own crates again unless the build were handed on.

## Consequences

- The checks and the tests of a change that owes every test use three machines, where they used one; those of a change that owes the tests of one job use two. A change is answered once the last of its jobs has ended.
- Each of these jobs that compiles Rust builds the workspace's own crates again. What those depend on comes from the build that `main` keeps, where the change left it as it was.
- Of an entry of [`known.toml`](../../known.toml) that `verify` counts, no pull request is told any longer that it covers less than it says, since that is judged where one run holds every check: on `main`, by the schedule and by hand. The job `render` counts its own entries, on a pull request too.
- Such a run takes longer, since its tests wait for its other checks, and the tool's for the program's.
- The rule CI-001, in [`tools/xtask/rules.toml`](../../tools/xtask/rules.toml), says what the required check asks for, and [the workflow](../../.github/workflows/ci.yml) holds the jobs. The order within one run is at the head of [`members.toml`](../../members.toml), with its key `after`, and the tests `every_member_s_tests_wait_for_the_checks_that_run_no_test` and `the_tool_s_tests_wait_for_the_program_s_in_a_run_of_both` hold it.
