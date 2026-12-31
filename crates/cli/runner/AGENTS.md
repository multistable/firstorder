The runner of a pool: it claims attempts, starts each that it can where its pool runs turns, and hands back what it cannot run.

The crate `runner/`, the package `firstorder-runner`, of the row `cli`, whose [hub](../AGENTS.md) its rules join. Built today: the round, the loop, the launcher for a machine and the calls of a cluster. The runner calls `serve` over HTTP, with its pool's token. No command runs a runner or makes a pool.

## Rules

- **What stands outside a runner stands behind a trait of its own, and nothing else does:** the program, `ProgramCalls`; the place where the pool runs turns, `Launcher`; and the engine's key, `OrderKey`, which checks a work order and signs none. Each is earned by the outside world, as [`ports-as-one-value.md`](../../../.agents/patterns/ports-as-one-value.md) asks. The first is made over the crate `client`, which alone names the library of HTTP; the third is given by whatever starts a runner. What every launcher must do is its suite, which each launcher's tests call. Held by review.
- **A runner keeps nothing from one round to the next, and its launcher knows what the pool holds from the pool alone,** so that a runner that starts again, or takes another's place, goes on from there. Held by `a_new_runner_on_the_same_pool_makes_the_same_next_call`, and by the suite.
- **An attempt's first process on a machine is the built program as its supervisor, and no shell,** a role and no command, which `main` takes from the name that the program is started under, `SUPERVISOR`. It alone signals the attempt's group of processes, only while it has not collected the program that leads it, and it starts the file that was named, or nothing. Held by SEC-001, `the_supervisors_name_reaches_no_command` and `a_file_of_no_known_form_never_begins_and_no_shell_runs_it`, and by review.
- **On a machine, whether an attempt runs is told by the lock on its output, and never by a process's number,** and `src/machine/folder.rs` says what its program can spoil. One whose folder is shut stands as one that runs, and a person is told of it by one log line at `error` for as long as its launcher finds it shut. Held by `an_ending_that_is_no_plain_file_of_the_supervisors_is_silent` and `an_attempt_whose_folder_is_shut_is_held_still`, and the lock by review.
- **An attempt can outlive the release that started it, so the words and the files between a launcher and a supervisor change only so that each still reads the other.** Held by review.
- **A `claim` says every attempt that the pool holds, or that they could not all be read, and never a part,** since the program takes an attempt left out for gone, and may give its turn another. Held by [`calls.rs`](tests/runner/calls.rs).
- **What was stopped or lapsed is removed before any claim is started, and where one is not removed nothing is started,** so that two attempts of one turn never run at once; but one of which nothing ran before the `claim` holds none back. Nothing is started either where the pool could not be read, since an attempt that the program no longer has may run there unnamed. Held by [`answers.rs`](tests/runner/answers.rs) and [`ends.rs`](tests/runner/ends.rs), and by `a_pool_not_read_starts_nothing_until_it_is`; what a removal and a read must come to is each launcher's, by the suite.
- **What ended is removed only once the program knows of it:** one whose loss the runner can say in a return once that return was taken, and every other that ended, once a `claim` that named it was answered, since a claim that no call listed is handed out again, and would be started twice. Held by `ends.rs`; that a launcher tells how each stands, by the suite.
- **An answer to retire ends the rounds, and starts and removes nothing,** since what runs is left to the pool's next active runner. So does what a person must mend, which `Finished` hands on with its fix: a refusal, an answer that does not read, and a server over TLS that is not believed or asks for a certificate. But no answer, a refusal that may be tried again, and a `bug` are met by the same call after the rest, save a `retire`, made once. Held by [`rounds.rs`](tests/runner/rounds.rs) and the host's [`called.rs`](../../hosts/firstorder/tests/firstorder/launched/called.rs).
- **A runner gives a call up later than any `claim` waits at the program,** so that one that waits its longest is heard. Held by the host's `a_runner_gives_a_call_up_later_than_a_claim_may_wait`.
- **Two attempts of one turn never run at once, and none is started twice, whatever is lost, repeated, ended or restarted,** and though the program acts on a call after a later one, where it answers as stopped an attempt that a call names and that it no longer has, as law 21 of `flow.md` asks. Held by the property in [`any_order.rs`](tests/runner/any_order.rs), and by [`late.rs`](tests/runner/late.rs).
- **What went wrong in a round is one log line at `warn`, each time,** and none is at `error`, since a runner cannot tell a removal that fails once from one that a person must mend: the program is to tell, and does not yet. A line names its attempt, with a code at most, and never says why its launcher failed. What ends the loop writes none: its caller is handed it. Held by [`logged.rs`](tests/runner/logged.rs).
- **A claim is started once, however often it is handed out.** Held by `answers.rs`; to leave as it is one whose attempt the pool holds is each launcher's, by the suite.
- **An order that cannot be used costs its claim alone, which is returned as never started, with why,** as law 69 of `flow.md` says. Held by [`orders.rs`](tests/runner/orders.rs).
- **A runner that has its engine's key judges and starts the text that was signed, and nothing beside it:** no code here writes an order again to check it. Held by [`signed.rs`](tests/runner/signed.rs).
- **The launcher is handed the work order as it came, never as it was read,** so that what a newer program wrote is not lost. Held by `the_launcher_is_handed_the_order_as_it_came`; to start the attempt from it, and from its claim's token, is each launcher's, by the suite.
- **A cluster is asked through `kube` in `src/cluster` alone, which hands on no type of its** ([why](../../../docs/decisions/2026-12-31-a-pools-runner-asks-a-cluster-through-kube.md)). Each call is sent once, within a longest wait, and one with no whole answer is away, never refused. A Job is an attempt's by its labels alone; what a cluster shows and is not known here reads as an attempt that runs; and what a Secret holds is in no failure and no log line. Held by MAP-006, by [`cluster.rs`](tests/runner/cluster.rs) and its modules, by the host's `a_call_that_a_busy_cluster_turns_away_is_sent_once`, and by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/runner.rs`](src/runner.rs): `Runner`, one round, and its `Outcome`.
- [`src/rounds.rs`](src/rounds.rs): the loop, `Runner::run`, its end and log lines.
- [`src/orders.rs`](src/orders.rs): what a runner starts an attempt from, `Orders`, and `OrderKey`.
- [`src/calls.rs`](src/calls.rs): `ProgramCalls` and `Unanswered`.
- [`src/http.rs`](src/http.rs): `ProgramOverHttp`, and the bound of a call.
- [`src/launcher.rs`](src/launcher.rs): `Launcher`, and its failure.
- [`src/machine.rs`](src/machine.rs): `MachineLauncher`.
- [`src/cluster.rs`](src/cluster.rs): `Cluster`, and its failure.
- [`src/suite.rs`](src/suite.rs): the launchers' suite, and `PoolUnderTest`.
- [`src/testing.rs`](src/testing.rs): the stand-ins, under the feature `testing`.

## Language

Owns:

- **launcher**: what runs a pool's attempts where the pool runs turns, `Launcher`: it says which the pool **holds**, starts one and removes one. A pool holds an attempt from its start until what was started for it is removed, so one that ended is listed until its removal. How it stands (`Standing`) is said with it, one of three: something of it **runs**, or is yet to; it **ended**, and the launcher knows of no loss; or it was **lost**, and the launcher knows what took it. One that went with no word of how it ended is lost, as by a crash.
- **place (of a pool)**: the folder of a machine that is all that its pool holds: one folder for each attempt.
- **supervisor (of an attempt)**: the first process of an attempt on a machine, which starts its program, ends it where a launcher asks, and writes how it ended.
- **round**: one going of a runner over its pool, `Runner::round`: what was lost is returned, one `claim` is made, and its answer is acted on. It **halts** where a call is answered to retire or brings no answer to act on (`Halt`).
- **rest (of a runner)**: the wait that the loop's caller gives before the next call or round. The loop says how the last one went (`Went`), and the caller answers to go on or to retire (`Word`). Another sense than flow's **rest (of the forge)**.
- **finished**: said of the loop once it calls no more, and why (`Finished`): it retired, it is not its pool's active one, or a refusal ended it. An attempt **ends**.
- **end (of an attempt)**: how a clause of the suite has what runs of an attempt end by itself: well, or by a crash (`End`).
- **program's calls**: a pool's four calls as its runner makes them of the program, `ProgramCalls`.
- **away**: said of the program, or a cluster, where nothing answered a call, or a gateway did, at 408, 429 or a 5xx, so that it is not known whether the call took effect.
- **fault (of a launcher)**: what a clause of the suite makes a launcher fail at: reading what the pool holds, starting an attempt or removing one (`Fault`). Another sense than the tools' **fault**.

Reads from the specification: runner (of a pool), pool, call (of a pool), active, retire, remove, attempt, claim, work order, signed order, attempt token, return, loss (of an attempt) and turn, which [`flow.md`](../../../docs/spec/flow.md) states; from `wire`, refusal; and from the crate `client`, stop (of a call). Each keeps its owner's sense.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-runner  # the crate's tests
cargo test --package firstorder --test firstorder launched::  # the launchers', and a runner's over a connection
```
