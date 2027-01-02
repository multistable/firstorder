The scripted turn: a script that the program carries plays a turn in its host's place, reports it and ends it, and no agent runs.

The crate `turn/`, the package `firstorder-turn`, of the row `cli`, whose [hub](../AGENTS.md) its rules join. Both launchers of a pool's runner start it: the one for a cluster, which `pool run` makes, as the session of each kind that is given no image of its own; and the one for a machine, as an attempt's program, which no command makes yet. It is no turn host: no agent, no clone and no session stands behind it.

## Rules

- **Every scripted turn says that no agent runs, and tells no spend,** so that nobody takes it for an agent's: `SENTENCE` opens its output and is its first report, whatever its script is. The script that the program carries claims no work; what a file's script reports after that sentence is its writer's word, and is reported as it is written. Held by `the_carried_script_says_that_no_agent_runs_and_claims_no_work` and `a_scripts_steps_are_played_in_order`.
- **It is a role of the built program and no command:** `main` takes the word `SCRIPTED` before a command reads any, and no list and no refusal offers it. Held by `the_word_of_a_scripted_turn_reaches_no_command`.
- **It plays the work order that its launcher left, and asks the server for none,** so that it runs what the runner of its pool judged. The file `order` is that order written again, so its bytes may differ from those that the runner was handed, and no signature is ever checked against that file. Held by `a_scripted_turn_plays_the_order_that_its_launcher_left`, and the last by review.
- **Each of its two calls is made again, the same, until the server takes it,** after rests of 1, 2, 4, 8 and 16 seconds and then of 30, and none is begun more than ten minutes after the last call that the server took: one patience for both, so that an end after a long unanswered report has what is left of it. It is over once either clock of the machine says so, `Moment`, since the one can be set and the other may stand still as the machine sleeps. It is less than the 15 minutes after which a claim lapses; but what lets the turn's next attempt begin is the word that this one is gone, and no time. A refusal that the same call would meet again ends its calls at once, but a `bug`, which may not recur, does not. Held by the tests in [`tries.rs`](tests/turn/tries.rs).
- **A report whose words the server refuses, by a refusal of the class `invalid`, ends the turn as `failed`,** and the end is told: the server hears the turn, and does not take that text alone. Held by `a_report_whose_words_are_refused_ends_its_turn_as_failed`.
- **Nothing of a script is played once the turn is to end,** whether a report's answer says so, the machine asks or the minutes of the order are over, counted from the claim, or from the turn's start where the launcher left no word of the claim's time: its next call is its end. The last two are judged before each step, after each wait and in the rests between a report's tries. The first report, before any step, is made once all the same. The claim's time is the store's, and is held against the machine's clock, so a machine whose clock is ahead ends its turn that much sooner: a known limit. Held, but for that limit, by the tests in [`ends.rs`](tests/turn/ends.rs), by those of [`waits.rs`](tests/turn/waits.rs) on a request to end, and by `a_scripted_turn_that_is_asked_to_end_stops_and_one_that_is_killed_is_lost`.
- **A turn that waits is heard of, whatever its steps are:** it reports once 30 seconds have passed since its last report was answered, in whichever step it then stands. Held by `a_turn_that_waits_reports_within_each_minute` and `a_turn_of_several_short_waits_reports_across_them`.
- **A script is read whole before any of it is played, and one that does not read ends the turn as `failed`,** and never as a loss, after which the program would have it played again, alike. Held by `a_script_with_a_step_that_is_not_known_ends_its_turn_once`.
- **A renewed token takes the place of the one before it, in its file too, in one step,** so that no file holds a token that the turn does not show. On a machine that is the file that its launcher left. In a cluster, where nobody writes what a Secret gives, it is a file of the turn's own, which its launcher names by `FIRSTORDER_TOKEN_FILE`, and which holds the first token from the turn's start. Held by `a_renewed_token_is_kept_and_shown_from_then_on`, `a_renewed_token_stands_in_the_place_of_the_first` and the host's `a_command_of_a_session_sends_the_token_that_its_turn_was_given_last`.
- **It exits with 0 once the server took its end, however it ended, and with another status where it did not,** so that its launcher takes it for lost only then. Held by `a_scripted_turn_that_is_refused_exits_by_its_refusal`.
- **What stands outside it stands behind one trait, `Outside`:** the machine's two clocks, the request to end, what carries its calls, and the place of its token. It is earned by the third reason of [`ports-as-one-value.md`](../../../.agents/patterns/ports-as-one-value.md), the outside world; [`src/machine.rs`](src/machine.rs) has its one implementation, and the tests their stand-in. Held by review.
- **The names of the files that a launcher leaves are the runner's, in its `src/machine/form.rs` and its `src/cluster/launcher.rs`, and are written again in [`src/given.rs`](src/given.rs),** since neither crate names the other. Held by the host's [`scripted.rs`](../../hosts/firstorder/tests/firstorder/launched/scripted.rs) and [`clustered.rs`](../../hosts/firstorder/tests/firstorder/launched/clustered.rs), whose launchers write what this crate reads.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/calls.rs`](src/calls.rs): the report and the end, each made until it is taken, and the waits between them.
- [`src/given.rs`](src/given.rs): `Given`, what a launcher left, and the token's file.
- [`src/machine.rs`](src/machine.rs): `run`, the role on a machine, and its exit.
- [`src/outside.rs`](src/outside.rs): `Outside`, and `Moment`, by both clocks of a machine.
- [`src/play.rs`](src/play.rs): `play`, one turn from its order to its end.
- [`src/script.rs`](src/script.rs): `Script`, its steps, and `SENTENCE`.

## Language

Owns:

- **script**: the steps that a scripted turn plays, in order, `Script`: the one that the program carries, or a file's, which is an object of JSON.
- **step (of a script)**: one thing that a scripted turn does, `Step`: it reports what it does, or it waits. Another sense than flow's **step**.
- **request to end**: the word of what started a turn that the turn is to end now: the signal `SIGTERM`, on a machine and in a cluster's pod alike.
- **outside (of a turn)**: what a turn asks of what it runs on, `Outside`.

Reads from the specification: scripted turn, turn, turn host, attempt, claim, lapse, work order, attempt token, report, end (of an attempt), spend and loss (of an attempt), which [`flow.md`](../../../docs/spec/flow.md) states; from `wire`, refusal; from the crate `client`, transport and stop (of a call); and from the crate `runner`, launcher. Each keeps its owner's sense.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-turn  # the crate's tests
cargo test --package firstorder --test firstorder launched::scripted::  # the built program in the role
```
