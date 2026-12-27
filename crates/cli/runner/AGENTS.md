The runner of a pool: it claims attempts, starts each that it can where its pool runs turns, and hands back what it cannot run.

The crate `runner/`, the package `firstorder-runner`, of the row `cli`, whose [hub](../AGENTS.md) its rules join. Built today: the round, and the loop that registers, goes round and retires. One launcher starts attempts, as processes of the runner's own machine. No program answers its calls yet, so nothing runs a runner.

## Rules

- **What stands outside a runner stands behind a trait of its own, and nothing else does:** the program, `PoolCalls`, and the place where the pool runs turns, `Launcher`. Each is earned by the third reason of [`ports-as-one-value.md`](../../../.agents/patterns/ports-as-one-value.md), the outside world. Each has one stand-in, under the feature `testing`. What every launcher must do is the suite of `Launcher`, under the feature `suite`: a function for each clause, which each launcher's tests call, the stand-in's among them. Held by review.
- **A runner keeps nothing from one round to the next,** so that one that starts again, or takes another's place, goes on from what the pool holds. Held by `a_new_runner_on_the_same_pool_makes_the_same_next_call`.
- **A launcher knows what the pool holds from the pool alone, and never from memory,** so that a runner that starts again finds what the one before it left. Held by the suite's clause `a_launcher_made_anew_knows_what_the_pool_holds`.
- **On a machine, whether an attempt runs is told by the lock on its output, and never by a process's number,** which the machine gives again once its process ended, to a process that is not ours. Held by review.
- **An attempt's first process on a machine is the built program as the attempt's supervisor, and only that signals the attempt's program:** the one group that it started, and only until it collected the process that leads it, so that the number is certain. A launcher asks it to by a word, and ends no process but a supervisor of its own that did not say that the program began. Held by review; that the supervisor stands outside what it ends, by `a_program_whose_group_is_stopped_is_removed`.
- **An attempt's program is the file that was named, or nothing:** the supervisor looks for it itself, and starts it by the call that runs a file and falls back to nothing, since the standard library's hands a file of a form that the machine does not know to a shell on macOS. Held by `a_file_of_no_known_form_never_begins_and_no_shell_runs_it`.
- **To supervise is a role and no command:** `main` tells it by the name that the program is started under, `SUPERVISOR`, before it reads a word, and a launcher is handed the path of the program that it starts so. Held by `the_supervisors_name_reaches_no_command`.
- **Nothing that an attempt's program writes fails the list of what its pool holds:** it works in a folder inside the attempt's, and what the launcher reads there it opens without waiting and believes only as the plain file that a supervisor writes. A program that reaches out of its folder on purpose can still hide that it runs, which only a sandbox stops. Held by `an_ending_that_is_no_plain_file_of_the_supervisors_is_silent`.
- **An attempt of a machine whose folder is shut stands as one that runs,** since what became of it is not known, and a person is told of it by one log line at `error`, once for as long as its launcher finds it shut, which can neither open nor remove it. Held by `an_attempt_whose_folder_is_shut_is_held_still`.
- **An attempt outlives the release that started it, so the words and the files between a launcher and a supervisor change only so that each still reads the other.** [`form.rs`](src/machine/form.rs) states them. Held by review.
- **A test that starts a process stands in the host's tests,** [`launched/`](../../hosts/firstorder/tests/firstorder/launched/mod.rs), since a test of this row starts none. Held by TEST-002.
- **A `claim` says every attempt that the pool holds, or that they could not all be read, and never a part,** since the program takes an attempt left out for gone, and may give its turn another. Held by `every_call_names_its_runner_version_and_build_and_says_what_the_pool_holds` and `a_pool_not_read_whole_sends_no_list`.
- **What was stopped or lapsed is removed before any claim is started, and where one is not removed nothing is started,** so that two attempts of one turn never run at once; but one of which nothing ran before the `claim` holds none back. Nothing is started either where the pool could not be read, since an attempt that the program no longer has may run there unnamed. Held by `the_stopped_and_the_lapsed_go_before_the_claims_start`, `a_removal_that_fails_starts_nothing_until_it_is_done`, `a_lapsed_attempt_that_cannot_be_removed_starts_nothing`, `an_attempt_that_ended_and_was_stopped_is_removed_once_and_holds_no_claim_back` and `a_pool_not_read_starts_nothing_until_it_is`; that a removal returns only once nothing of the attempt runs is for each launcher to hold, by the suite's clauses `nothing_of_an_attempt_runs_once_its_removal_returned` and, where the pool cannot be read, `a_pool_that_cannot_be_read_is_not_taken_for_an_empty_one`.
- **What ended is removed only once the program knows of it:** one whose loss the runner can say in a return once that return was taken, and every other that ended, once a `claim` that named it was answered, since a claim that no call listed is handed out again, and would be started twice. Held by the tests in [`ends.rs`](tests/runner/ends.rs); that a launcher tells one that runs from one that ended, and a crash from the rest, by the suite's clause `how_each_attempt_stands_is_told_with_it`.
- **An answer to retire ends the rounds, and starts and removes nothing,** since what runs is left to the runner that took its place; so does a refusal, which a person must mend, but one that says that the call may be tried again. That call, and one that nothing answered, is made again after the rest (of a runner), but a `retire`, which is made once. Held by `an_answer_of_retire_starts_and_removes_nothing` and the tests in [`rounds.rs`](tests/runner/rounds.rs).
- **Two attempts of one turn never run at once, and none is started twice, whatever is lost, repeated, ended or restarted,** and though the program acts on a call after a later one, where it answers as stopped an attempt that a call names and that it no longer has, as law 21 of [`flow.md`](../../../docs/spec/flow.md) asks. Held by the property in [`any_order.rs`](tests/runner/any_order.rs), over the stand-ins, and by the tests in [`late.rs`](tests/runner/late.rs).
- **What went wrong in a round is one log line at `warn`, each time,** and a runner writes none at `error`, since it cannot tell a removal that fails once from one that a person must mend: that an attempt stays is the program's to tell a person, from the calls that go on naming it. A line names the attempt, with a code at most, and never says why its launcher failed. What ends the loop writes none, since its caller is handed it. Held by the tests in [`logged.rs`](tests/runner/logged.rs).
- **A claim is started once, however often it is handed out.** Held by `a_claim_whose_answer_was_lost_is_started_once_when_it_is_handed_out_again` and `a_claim_answered_twice_is_started_once`; to leave as it is a claim whose attempt the pool holds already is for each launcher to hold, by the suite's clause `a_claim_handed_again_is_started_once`, since a runner starts every claim that it is handed.
- **An order that cannot be used costs its claim alone, which is returned as never started:** one of another shape, one that names another attempt, organisation or pool, and one whose last time has passed as its attempt is to be started. Held by the tests in [`orders.rs`](tests/runner/orders.rs).
- **The launcher is handed the work order as it came, never as it was read,** so that what a newer program wrote is not lost. Held by `the_launcher_is_handed_the_order_as_it_came`; to start the attempt from that order, and from its claim's token, is for each launcher to hold, by the suite's clause `an_attempt_is_started_from_its_order_as_it_came_and_its_token`.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/runner.rs`](src/runner.rs): `Runner`, one round and what it comes to, `Outcome`.
- [`src/rounds.rs`](src/rounds.rs): the loop, `Runner::run`, what ends it, and its log lines.
- [`src/calls.rs`](src/calls.rs): `PoolCalls`, and why no answer came, `Unanswered`.
- [`src/launcher.rs`](src/launcher.rs): `Launcher`, and why it did not do what it was asked.
- [`src/machine.rs`](src/machine.rs): `MachineLauncher`, the launcher for a machine, and what it starts, `Program`; [`src/machine/folder.rs`](src/machine/folder.rs), the folder of an attempt, how its supervisor is started, asked and known to run, and what became of its process, `Process`; [`src/machine/supervisor.rs`](src/machine/supervisor.rs), the supervisor, `supervise`; [`src/machine/form.rs`](src/machine/form.rs), what the two share.
- [`src/suite.rs`](src/suite.rs): the suite that every launcher is held to, and what a launcher's tests hand it, `PoolUnderTest`.
- [`src/testing.rs`](src/testing.rs): the two stand-ins, `ProgramOfAPool` and `LauncherInMemory`.

## Language

Owns:

- **launcher**: what runs a pool's attempts where the pool runs turns, `Launcher`: it says which the pool **holds**, starts one and removes one. A pool holds an attempt from its start until what was started for it is removed, whether or not anything of it still runs, so one that ended is listed until its removal. How it stands (`Standing`) is said with it, one of three: something of it **runs**, or is yet to; it **ended**, and the launcher knows of no loss; or it was **lost**, and the launcher knows what took it. An attempt that went with no word of how it ended is **lost** too, as one that crashed.
- **place (of a pool)**: the folder of a machine that is all that its pool holds: one folder for each attempt.
- **supervisor (of an attempt)**: the first process of an attempt on a machine, which starts the attempt's program, ends it where a launcher asks for that, and writes how it ended.
- **round**: one going of a runner over its pool, `Runner::round`: what was lost is returned, one `claim` is made, and its answer is acted on. It **halts** where a call is answered to retire or brings no answer to act on (`Halt`).
- **rest (of a runner)**: the wait that the loop's caller gives before the next call or round. The loop says how the last one went (`Went`), and the caller answers with its word: to go on or to retire (`Word`). Another sense than flow's **rest (of the forge)**.
- **finished**: said of the loop once it calls no more, and why (`Finished`): it retired, another runner took its place, or a refusal ended it. An attempt **ends**.
- **end (of an attempt)**: how a clause of the suite has what runs of an attempt end by itself: well, or by a crash (`End`).
- **away**: said of the program where nothing answered a call, so that it is not known whether the call took effect: `Unanswered::Away`.
- **fault (of a launcher)**: what a clause of the suite makes a launcher fail at, to see what it does then: reading what the pool holds, starting an attempt or removing one (`Fault`). Another sense than the tools' **fault**, stated in [`tools/AGENTS.md`](../../../tools/AGENTS.md).

Reads from the specification: runner (of a pool), pool, call (of a pool), active, retire, remove, attempt, claim, work order, attempt token, return, loss (of an attempt) and turn, which [`flow.md`](../../../docs/spec/flow.md) states; and from `wire`, refusal. Each keeps its owner's sense.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-runner  # the crate's tests
cargo test --package firstorder --test firstorder launched::  # the launcher for a machine's
```
