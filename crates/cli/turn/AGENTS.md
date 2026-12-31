The scripted turn: a script that the program carries plays a turn in its host's place, reports it and ends it, and no agent runs.

The crate `turn/`, the package `firstorder-turn`, of the row `cli`, whose [hub](../AGENTS.md) its rules join. The launcher for a machine starts it as an attempt's program, and no command makes such a launcher yet. It is no turn host: no agent, no clone and no session stands behind it.

## Rules

- **A scripted turn says that no agent runs, claims no work and tells no spend,** so that nobody takes it for an agent's: `SENTENCE` opens its output and is the last report of the script that the program carries, and no step of a script says that anything was made or checked. Held by `the_carried_script_says_that_no_agent_runs_and_claims_no_work`.
- **It is a role of the built program and no command:** `main` takes the word `SCRIPTED` before a command reads any, and no list and no refusal offers it. Held by `the_word_of_a_scripted_turn_reaches_no_command`.
- **It plays the work order that its launcher left, and asks the server for none,** so that it runs what the runner of its pool judged. The file `order` is that order written again, so its bytes may differ from those that the runner was handed, and no signature is ever checked against that file. Held by `a_scripted_turn_plays_the_order_that_its_launcher_left`, and the last by review.
- **Each of its two calls is made again, the same, until the server answers it,** after rests of 1, 2, 4, 8 and 16 seconds and then of 30, for ten minutes at most: a claim that is not heard of lapses later than that, so the turn is over before its next attempt begins. A refusal that the same call would meet again ends its calls at once, but a `bug`, which may not recur, does not. Held by the tests in [`tries.rs`](tests/turn/tries.rs).
- **Nothing of a script is played once the turn is to end,** whether a report's answer says so, the machine asks or the minutes of the order are over, counted from the claim: its next call is its end. A turn that waits reports each 30 seconds, by which it is heard of and learns it. Held by the tests in [`ends.rs`](tests/turn/ends.rs) and [`waits.rs`](tests/turn/waits.rs), and by `a_scripted_turn_that_is_asked_to_end_stops_and_one_that_is_killed_is_lost`.
- **A script is read whole before any of it is played, and one that does not read ends the turn as `failed`,** and never as a loss, after which the program would have it played again, alike. Held by `a_script_with_a_step_that_is_not_known_ends_its_turn_once`.
- **A renewed token takes the place of the one before it, in its file too, in one step,** so that no file holds a token that the turn does not show. Held by `a_renewed_token_is_kept_and_shown_from_then_on` and `a_renewed_token_stands_in_the_place_of_the_first`.
- **It exits with 0 once the server took its end, however it ended, and with another status where it did not,** so that its launcher takes it for lost only then. Held by `a_scripted_turn_that_is_refused_exits_by_its_refusal`.
- **What stands outside it stands behind one trait, `Outside`:** the clock, the request to end, what carries its calls, and the place of its token. It is earned by the third reason of [`ports-as-one-value.md`](../../../.agents/patterns/ports-as-one-value.md), the outside world; [`src/machine.rs`](src/machine.rs) has its one implementation, and the tests their stand-in. Held by review.
- **The names of the files that a launcher leaves are the runner's, in its `src/machine/form.rs`, and are written again in [`src/given.rs`](src/given.rs),** since neither crate names the other. Held by the host's [`scripted.rs`](../../hosts/firstorder/tests/firstorder/launched/scripted.rs), whose launcher writes what this crate reads.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/calls.rs`](src/calls.rs): the report and the end, each made until it is answered.
- [`src/given.rs`](src/given.rs): `Given`, what a launcher left, and the token's file.
- [`src/machine.rs`](src/machine.rs): `run`, the role on a machine, and its exit.
- [`src/outside.rs`](src/outside.rs): `Outside`.
- [`src/play.rs`](src/play.rs): `play`, one turn from its order to its end.
- [`src/script.rs`](src/script.rs): `Script`, its steps, and `SENTENCE`.

## Language

Owns:

- **script**: the steps that a scripted turn plays, in order, `Script`: the one that the program carries, or a file's, which is an object of JSON.
- **step (of a script)**: one thing that a scripted turn does, `Step`: it reports what it does, or it waits. Another sense than flow's **step**.
- **request to end**: the word of what started a turn that the turn is to end now; on a machine, the signal `SIGTERM`.
- **outside (of a turn)**: what a turn asks of what it runs on, `Outside`.

Reads from the specification: scripted turn, turn, turn host, attempt, claim, lapse, work order, attempt token, report, end (of an attempt), spend and loss (of an attempt), which [`flow.md`](../../../docs/spec/flow.md) states; from `wire`, refusal; from the crate `client`, transport and stop (of a call); and from the crate `runner`, launcher. Each keeps its owner's sense.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-turn  # the crate's tests
cargo test --package firstorder --test firstorder launched::scripted::  # the built program in the role
```
