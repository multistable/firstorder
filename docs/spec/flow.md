# flow

What happens next to a piece of work. flow is a core context, and the topmost of [the four](contexts.md#3-the-order): it may use landing, board and access.

## Language

Owns:

- **run**: what the program keeps of one card's progress, worked out from what the log holds of the card: its sessions, the turn in flight and what its turns have cost. When the card is next due joins it with the step.
- **session**: an agent's conversation on a card, of one kind, which goes on from turn to turn.
- **turn**: one stretch of an agent's work in a session, which the program starts, and which ends with a result, a stop, a loss or its time running out.
- **attempt**: one try at a turn, with a token and a spend of its own.
- **number (of a turn, an attempt or a session)**: a whole number from 1 that names one without an id: a turn's and a session's are counted for their card, and an attempt's for its turn, so that a greater number began later.
- **occasion**: why a turn began. A turn is begun as the card's first of its kind.
- **loss (of an attempt)**: what took an attempt without a result: `crashed`, where it ran crashed, which counts against its turn, or `preempted`, where it ran was taken back to make room for other work, which counts nothing. An attempt so taken is **lost**, whatever took it, and its turn goes on with its next, until the loss that ends it.
- **stopping**: what a turn is once the program has asked it to stop, until it ends. A turn that runs and is not stopping is **going**.
- **ending**: how a turn ended: `stopped`, its attempt gone once the program asked it to stop, or `lost`, its attempts lost past what a turn survives, counting the crashed ones alone. A turn ends only by its end, `turn.ended`, which settles it.
- **spend**: what a turn or an attempt is known to have cost, in whole millionths of a US dollar; a turn's is over all of its attempts, and nothing spent is a spend too.
- **read through (of a session)**: the `seq` of the last line (of the log) about the card that a session is known to have read, or none where it is known to have read none. An end that names one moves its session's read through to it; an end that names none leaves it where it stood. An end that brought no result names none.
- **step**: the one thing decided next for a card, from a closed set: begin a turn, stop one, ask a person, move the card, hand it to a person, remind, land, close, or wait until a time.
- **effect (an act owed outside)**: one act that the program owes the outside world, such as starting a turn or merging a pull.
- **slot**: room for one running turn of a kind of session.
- **line**: the cards that wait for a slot, in their order.
- **budget**: what may be spent, by one card and by the whole install. An install is one running set-up of the program, with its own policy.
- **reminder**: a wake at a set time: one that a session asked for, or one owed because a person or a session has been quiet past its time.
- **driver (of the engine)**: what wakes flow for a card that is due. The engine is flow at work: what takes a card from one step to the next.
- **extension**: a separate program that follows the feed and acts through the same commands as everyone: it creates cards and adds what it knows. It sets no check yet: the checks that it runs arrive with the kit that extensions are written with, as board's page says.
- **hold**: a tag's effect that stops turns, writes or landing on its card.
- **runner (of a tag)**: a tag's effect on how its card's turns run: the model and the one to fall back on, how hard it works, how many steps a turn may take, whether it is the fake model, and what the turns run as in the cloud.
- **working day**: a day of the policy's working week, in its time zone. A person's quiet is counted in working days for a reminder, and a session's in hours.

Reads from below: from landing, pull, change and verdict; from board, card, tag, effect (of a tag), check, stage, move, ask, holder, log, line (of the log), event, feed and policy; from access, actor, token and kind (of session). Each keeps its owner's sense, and reaches flow in the published language.

Translates at: its infrastructure layer, where a turn is run: what the system that runs a turn reports of it becomes a turn's state.

Never says: lane, for the line or for anything else; ledger, for the log; driver alone, since the map has a driver of its own.

## Laws

A law is a statement of this page that code keeps and a named test holds. It enters the page in the change that brings both.

1. A turn moves by the table below and in no other way. A turn's line (of the log) whose cell is –, or that names another turn, or an attempt that is not the one that runs, changes nothing; nor does a line (of the log) of any of the board's kinds. Held by `each_state_of_a_turn_meets_each_event_as_its_table_says` and `an_event_of_the_boards_changes_nothing_of_the_run`, in [`turns.rs`](../../crates/contexts/flow/domain/tests/domain/turns.rs).
2. A turn ends only by `turn.ended`: the first end of the attempt that runs settles it, as its `how` says, and an end after it changes nothing; however many of its attempts are lost, it goes on. Held by `the_first_end_settles_the_turn_and_a_later_end_changes_nothing`, in [`sessions.rs`](../../crates/contexts/flow/domain/tests/domain/sessions.rs), and `a_lost_attempt_never_ends_its_turn`, in [`turns.rs`](../../crates/contexts/flow/domain/tests/domain/turns.rs).
3. `judge_loss` says which kind of line (of the log) the loss of a turn's attempt is: a going turn goes on after each of its first three crashed attempts, which is `attempt.lost`, and the fourth crash ends it, lost, which is `turn.ended`; a preempted attempt counts none, nor does one taken in a way that the program does not know. The loss of a stopping turn's attempt ends it, stopped, whatever took the attempt. Held by `a_going_turn_survives_three_crashed_attempts_and_ends_lost_at_the_fourth`, `a_preempted_attempt_never_counts_against_its_turn` and `a_stopping_turn_whose_attempt_goes_ends_stopped`, in [`losses.rs`](../../crates/contexts/flow/domain/tests/domain/losses.rs).
4. A start that begins a turn opens the session that it names, of the kind that it names, where the run has no session of that number, and the run keeps each session by its number; an end that names a line (of the log) moves its session's read through to it, and an end that names none leaves it where it stood. Held by `a_start_opens_the_session_that_it_names_once`, `the_first_end_settles_the_turn_and_a_later_end_changes_nothing` and `an_end_moves_its_sessions_read_through_only_where_it_names_a_line_of_the_log`, in [`sessions.rs`](../../crates/contexts/flow/domain/tests/domain/sessions.rs).

5. The run keeps what the card's turns have cost: the sum of the spends of the ends that settled them, so an end that changes nothing adds nothing. A turn in flight keeps the occasion that its start names, as it came. Held by `the_run_keeps_the_sum_of_the_spends_of_the_ends_that_settled_its_turns`, in [`spend.rs`](../../crates/contexts/flow/domain/tests/domain/spend.rs), and `a_turn_in_flight_keeps_the_occasion_that_its_start_names`, in [`turns.rs`](../../crates/contexts/flow/domain/tests/domain/turns.rs).

The turn's table, of law 1. Each row is a state of a card's turn, and each column a kind of line (of the log) that names the turn that runs and its attempt that runs; a cell gives the state after such a line, and – where it changes nothing. A loss gives the turn its next attempt, and counts one where the attempt crashed. The loss of a stopping turn's attempt is never written as `attempt.lost`, since law 3 makes it the turn's end; a reader that meets one reads it as the cell says.

| | `turn.started` | `attempt.lost` | `turn.stopping` | `turn.ended` |
|---|---|---|---|---|
| no turn runs | going, at its first attempt | – | – | – |
| going | – | going, at the next attempt | stopping | no turn runs, ended as it says |
| stopping | – | stopping, at the next attempt | – | no turn runs, ended as it says |
