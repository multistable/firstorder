The runner of a pool: it claims attempts, starts each that it can where its pool runs turns, and hands back what it cannot run.

The crate `runner/`, the package `firstorder-runner`, of the row `cli`, whose [hub](../AGENTS.md) its rules join. The runner calls `serve` over HTTP, with its pool's token. No command runs a runner or makes a pool.

## Rules

- **What stands outside a runner stands behind a trait, and nothing else does:** the program, `ProgramCalls`; the place where the pool runs turns, `Launcher`; and the engine's key, wire's `KnownKeys`, which checks a work order and signs none. The first is made over the crate `client`, which alone names the library of HTTP. What every launcher must do is its suite, which each one's tests call. Held by review.
- **A runner keeps nothing from one round to the next, and its launcher knows what the pool holds from the pool alone,** so that a runner that starts again, or takes another's place, goes on from there. Held by `a_new_runner_on_the_same_pool_makes_the_same_next_call`, and by the suite.
- **An attempt's first process on a machine is the built program as its supervisor, and no shell,** a role and no command, which `main` takes from the name that the program is started under, `SUPERVISOR`. It alone signals the attempt's group of processes, only while it has not collected the program that leads it, and it starts the file that was named, or nothing. Held by SEC-001, `the_supervisors_name_reaches_no_command` and `a_file_of_no_known_form_never_begins_and_no_shell_runs_it`, and by review.
- **On a machine, whether an attempt runs is told by the lock on its output, and never by a process's number,** and `src/machine/folder.rs` says what its program can spoil. One whose folder is shut stands as one that runs, and a person is told of it by one log line at `error` while its launcher finds it shut. Held by `an_ending_that_is_no_plain_file_of_the_supervisors_is_silent` and `an_attempt_whose_folder_is_shut_is_held_still`, and the lock by review.
- **An attempt can outlive the release that started it, so the words and the files between a launcher and a supervisor change only so that each still reads the other.** Held by review.
- **A `claim` says every attempt that the pool holds, or that they could not all be read, and never a part,** since the program takes an attempt left out for gone, and may give its turn another. Held by [`calls.rs`](tests/runner/calls.rs).
- **What was stopped or lapsed is removed before any claim is started, and one that is not removed holds back the claims of its own card alone,** since it may be of a turn that the next of them goes on with; one of which nothing ran before the `claim` holds none back. On a machine they end in turn, so endings that take the round's whole minute let no claim start. Nothing is started where the pool could not be read, since an attempt that the program no longer has may run there unnamed. Held by [`answers.rs`](tests/runner/answers.rs) and [`ends.rs`](tests/runner/ends.rs), by `a_pool_not_read_starts_nothing_until_it_is`, and by the suite.
- **What ended is removed only once the program knows of it:** one whose loss the runner can say in a return once that return was taken, and every other that ended, once a `claim` that named it was answered, since a claim that no call listed is handed out again, and would be started twice. Held by `ends.rs`, and by the suite.
- **An answer to retire ends the rounds, and starts and removes nothing,** since what runs is left to the pool's next active runner. So does what a person must mend, which `Finished` hands on with its fix: a refusal, an answer that does not read, a server over TLS that is not believed or asks for a certificate, and a cluster that is not believed. But no answer, a refusal that may be tried again, and a `bug` are met by the same call after the rest, save a `retire`, made once; and a `return` that meets a `bug`, which may last, ends no round: a lost attempt is named by the `claim` after it, and held until a return of it is taken or the program stops it; a claim that was not started is held by nobody and handed out again. Held by `a_return_that_fails_for_good_stops_no_claim`, [`rounds.rs`](tests/runner/rounds.rs) and the host's [`called.rs`](../../hosts/firstorder/tests/firstorder/launched/called.rs).
- **A round begins to return, to remove and to start for a minute before its `claim` and for a minute after it, and no longer.** What is left is not returned, and is met by the next round. Held by `a_round_begins_nothing_after_a_minute_and_hands_back_nothing_for_it` and `a_round_returns_nothing_after_a_minute_and_goes_on_to_its_claim`.
- **A runner gives a call up later than any `claim` waits at the program,** so that one that waits its longest is heard. Held by the host's `a_runner_gives_a_call_up_later_than_a_claim_may_wait`.
- **Two attempts of one turn never run at once, and none is started twice, however often it is handed out and whatever is lost, repeated, late, ended or restarted,** as law 21 of `flow.md` says, while one runner of the pool at a time acts on an answer. Where two do, as while one takes another's place, one that is gone may start again, until the next `claim` names it and it is removed as stopped. Held by the property in [`any_order.rs`](tests/runner/any_order.rs), by [`late.rs`](tests/runner/late.rs) and `answers.rs`, and by the suite.
- **What went wrong in a round is one log line of the runner's own at `warn`, each time,** and none of these is at `error`, since a runner cannot tell a removal that fails once from one that a person must mend. Each names its attempt or its call, with a code at most, and never says why its launcher failed, nor what to do about it: only what ends the loop has its fix, which its caller is handed, and no line. What a launcher writes beside them is its own: the cluster's [hub](src/cluster/AGENTS.md) says it. Held by [`logged.rs`](tests/runner/logged.rs).
- **An order that cannot be used costs its claim alone, which is returned as never started, with why,** as law 69 of `flow.md` says. Held by [`orders.rs`](tests/runner/orders.rs).
- **A runner that has its engine's key judges and starts the text that was signed, and nothing beside it:** no code here writes an order again to check it. Held by [`signed.rs`](tests/runner/signed.rs).
- **The launcher is handed the work order as it came, never as it was read,** so that what a newer program wrote is not lost. Held by `the_launcher_is_handed_the_order_as_it_came`, and by the suite.

## Map

<!-- begin generated map -->
- [`src/cluster/`](src/cluster/AGENTS.md): what the runner of a pool asks of a cluster, for the attempts that the pool runs there.
<!-- end generated map -->
- [`src/runner.rs`](src/runner.rs): `Runner`, one round, and its `Outcome`.
- [`src/rounds.rs`](src/rounds.rs): the loop, `Runner::run`, its end and log lines.
- [`src/orders.rs`](src/orders.rs): what a runner starts an attempt from, `Orders`.
- [`src/calls.rs`](src/calls.rs): `ProgramCalls` and `Unanswered`.
- [`src/http.rs`](src/http.rs): `ProgramOverHttp`, and the bound of a call.
- [`src/launcher.rs`](src/launcher.rs): `Launcher`, and its failure.
- [`src/machine.rs`](src/machine.rs): `MachineLauncher`.
- [`src/suite.rs`](src/suite.rs): the launchers' suite, and `PoolUnderTest`.
- [`src/testing.rs`](src/testing.rs): the stand-ins, under the feature `testing`.

## Language

Owns:

- **launcher**: what runs a pool's attempts where the pool runs turns, `Launcher`: it says which the pool **holds**, starts one, and removes one or many. A pool holds an attempt from its start until what was started for it is removed, so one that ended is listed until its removal. How it stands (`Standing`) is said with it, one of three: something of it **runs**, or is yet to; it **ended**, and the launcher knows of no loss; or it was **lost**, and the launcher knows what took it.
- **place (of a pool)**: the folder of a machine that is all that its pool holds: one folder for each attempt.
- **supervisor (of an attempt)**: the first process of an attempt on a machine, which starts its program, ends it where a launcher asks, and writes how it ended.
- **round**: one going of a runner over its pool, `Runner::round`: what was lost is returned, one `claim` is made, and its answer is acted on. It **halts** where a call is answered to retire or brings no answer to act on, or the launcher's list fails until a person mends it (`Halt`).
- **rest (of a runner)**: the wait that the loop's caller gives before the next call or round. The loop says how the last one went (`Went`), and the caller answers to go on or to retire (`Word`). Another sense than flow's **rest (of the forge)**.
- **finished**: said of the loop once it calls no more, and why (`Finished`): it retired, it is not its pool's active one, or a refusal ended it. An attempt **ends**.
- **end (of an attempt)**: how a clause of the suite has what runs of an attempt end by itself: well, or by a crash (`End`).
- **program's calls**: a pool's four calls as its runner makes them of the program, `ProgramCalls`.
- **away**: said of the program, or a cluster, where nothing answered a call, or a gateway did, at 408, 429, a 5xx or, for a cluster, 404, so that it is not known whether the call took effect.
- **untaken**: said of an attempt's pod that no machine took yet. One that was taken and whose session has not begun is **unbegun**.
- **passed over**: said of a Job that has the pool's labels and is no attempt's.
- **fault (of a launcher)**: what a clause of the suite makes a launcher fail at: reading what the pool holds, starting an attempt or removing one (`Fault`). Another sense than the tools' **fault**.

Reads from the specification: runner (of a pool), pool, call (of a pool), active, retire, remove, attempt, claim, work order, signed order, attempt token, return, loss (of an attempt) and turn, which [`flow.md`](../../../docs/spec/flow.md) states; from `wire`, refusal; and from the crate `client`, stop (of a call). Each keeps its owner's sense.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-runner  # the crate's tests
cargo test --package firstorder --test firstorder launched::  # the launchers', and a runner's over a connection
```
