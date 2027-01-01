# The tests of a change run beside its checks, on two machines

Status: accepted

## Context

- **What this narrows.** [A pull request runs every check that runs no test, and the tests of what its change reaches](2026-12-24-a-pull-request-runs-the-tests-of-what-its-change-reaches.md) says which tests a pull request owes, and that it runs them after the checks that run none. Which tests it owes stands as it was. This record decides where they run, and when.
- **What one machine did.** One machine of four cores ran every test that a pull request owed: the program's, those of the repository's own tool and those of every other member, at once. On a slow machine the program's tests were ended at their limit with every test passed, and a test that takes half a second on an idle machine was ended at its own limit of four. So a run was red where nothing was wrong, on `main` too.
- **Why that is worse than a wait.** A limit is there to end what hangs. Once a healthy run can reach it, a red run says nothing, and whoever reads it learns to run it again.

## Decision

- **The tests that a pull request owes begin with its checks, and not after them,** in jobs of their own.
- **There are two such jobs, each on a machine of its own.** One runs the program's tests, with the database that they ask. The other runs those of every other member, the repository's tool among them. A change that owes the tests of one side alone starts that job alone.
- **Every member that has a test is in one of the two,** a new one as well, and the one check that the repository requires asks for each of the two that the change owes.
- **Where one machine runs everything, as for `main`, the tests begin once every other check has ended,** and the tool's begin last, so that a test shares its machine with other tests alone.

## Alternatives

- **Longer limits, and one machine as before.** Refused: a limit that no slow machine reaches is one that a hang reaches late, and the tests would still slow one another. Each limit leaves room for a slow machine, and the split is what keeps a healthy run far from it.
- **One larger machine.** Refused: every run would pay for it, where a second small one is paid for by the changes that owe both sides alone.
- **The program's tests over several machines too.** Not now: each of them would build the workspace again and start a database of its own, and the build is a large part of such a job. It is the next step where that job alone grows too long.

## Consequences

- A change that owes every test is answered once the slowest of its jobs has ended, and uses one machine more than it did.
- What both jobs need is built in each, or taken from the cache.
- The rule CI-001, in [`tools/xtask/rules.toml`](../../tools/xtask/rules.toml), says what the required check asks for, and [the workflow](../../.github/workflows/ci.yml) holds the jobs.
