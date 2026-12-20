# flow

What happens next to a piece of work. flow is a core context, and the topmost of [the four](contexts.md#3-the-order): it may use landing, board and access.

## Language

Owns:

- **run**: what the program keeps of one card's progress, worked out from what the log holds of the card: its sessions, the turn in flight, what its turns have cost, its news that wakes, and what a line (of the log) still owes it: the platform's move that a yes, a no or a duplicate link calls for, which **follows** that line, a turn **owed** to tell a decline or for the card's opening again, and the hand-on of a lost turn. A run is **retired**, by the step of that name, where its card is closed and owes nothing, as row 6 of law 6's table says. When the card is next due joins it with the step.
- **session**: an agent's conversation on a card, of one kind, which goes on from turn to turn.
- **turn**: one stretch of an agent's work in a session, which the program starts, and which ends with a result, a stop, a loss or its time running out.
- **attempt**: one try at a turn, with a token and a spend of its own.
- **number (of a turn, an attempt or a session)**: a whole number from 1 that names one without an id: a turn's and a session's are counted for their card, and an attempt's for its turn, so that a greater number began later.
- **occasion**: why a turn began, from a set that may grow: `first`, the card's first turn of its kind; `declined`, to tell the card's reporter that a person declined it; `reopened`, since the card was opened again; `news`, since news woke its session. A turn begun again after a stop has the occasion of the turn that the stop ended.
- **loss (of an attempt)**: what took an attempt without a result: `crashed`, where it ran crashed, which counts against its turn, or `preempted`, where it ran was taken back to make room for other work, which counts nothing. An attempt so taken is **lost**, whatever took it, and its turn goes on with its next, until the loss that ends it.
- **stopping**: what a turn is once the program has asked it to stop, until it ends. A turn that runs and is not stopping is **going**.
- **ending**: how a turn ended: `stopped`, its attempt gone once the program asked it to stop; `lost`, its attempts lost past what a turn survives, counting the crashed ones alone; or `completed`, its work done, by itself. A turn ends only by its end, `turn.ended`, which settles it.
- **spend**: what a turn or an attempt is known to have cost, in whole millionths of a US dollar; a turn's is over all of its attempts, and nothing spent is a spend too.
- **last start (of a session)**: the `seq` of the start of its last turn, which was begun on the lines (of the log) before it.
- **read through (of a session)**: the `seq` of the last line (of the log) about the card that a session is known to have read, or none where it is known to have read none. An end that names one moves its session's read through to it; an end that names none leaves it where it stood. An end that brought no result names none.
- **step**: the one thing decided next for a card, from a closed set: begin a turn, stop one, move the card, hand it on, retire its run, or wait, until a time or until a line (of the log) about the card comes. A step is the first row of law 6's table that holds.
- **situation**: what a step reads of its card besides its run: the card's role and holder, whether a hold of turns stands on it, what was decided of it (a yes, a no, or neither yet; the last stands), its word on the gate, or none where it is untyped, whether a link of the kind `duplicate` stands on it, and whether a slot is free for it. Board says each, and flow keeps no copy of how but one: the reading of a move as a no, which law 8 restates from [board's table of yes and no](board.md#laws), with the card's reporter that the run keeps for it.
- **news**: a line (of the log) about a card that a person wrote, as the card's sessions hear it: by their own hand, through the page, the command line, Linear, Slack or a door that the program does not know, or by their laptop's session, which acts for them; a line (of the log) of an agent's turn, an extension's or the program's own is none. A line (of the log) of news **wakes** a session, which then owes a turn, or **rides** to the session's next turn and begins none of itself, as law 9's table says.
- **gather (of news)**: to wait, before news that wakes begins a turn, for more of it: `GATHERS_FOR_SECONDS`, 10 seconds, after its last line (of the log), and never past `GATHERS_AT_MOST_SECONDS`, 30 seconds, after its first.
- **hand on**: to pass a card to a person, since the program's work on it can go no further, which `card.handed_on` records with its reason in words. A turn that ended lost owes it.
- **effect (an act owed outside)**: one act that the program owes the outside world, such as starting a turn or merging a pull.
- **slot**: room for one running turn of a kind of session.
- **line**: the cards that wait for a slot, in their order.
- **budget**: what may be spent, by one card and by the whole install. An install is one running set-up of the program, with its own policy.
- **reminder**: a wake at a set time that a session asked for.
- **driver (of the engine)**: what wakes flow for a card that is due. The engine is flow at work: what takes a card from one step to the next.
- **extension**: a separate program, a follower of the feed, that acts through the same commands as everyone: it creates cards and adds what it knows. It sets no check yet: the checks that it runs arrive with the kit that extensions are written with, as board's page says.
- **hold**: a tag's effect that stops turns, writes or landing on its card.
- **runner (of a tag)**: a tag's effect on how its card's turns run: the model and the one to fall back on, how hard it works, how many steps a turn may take, whether it is the fake model, and what the turns run as in the cloud.
- **working day**: a day of the policy's working week, in its time zone.

Reads from below: from landing, pull, change and verdict; from board, card, reporter (of a card), role (of a column), accept, decline, close, withdrawal, grounds (of a move), cite, reason (in words), take, hand back, comment, body, link, kind (of a link), tag, effect (of a tag), check, stage, move, ask, holder, log, line (of the log), event, feed, follower, policy, gate, short of the gate, past the gate, word on the gate, gated, ungated and untyped; from access, actor, token and kind (of session). Each keeps its owner's sense, and reaches flow in the published language.

Translates at: its infrastructure layer, where a turn is run: what the system that runs a turn reports of it becomes a turn's state.

Never says: lane, for the line or for anything else; ledger, for the log; driver alone, since the map has a driver of its own.

## Laws

A law is a statement of this page that code keeps and a named test holds. It enters the page in the change that brings both.

1. A turn moves by the table below and in no other way. A turn's line (of the log) whose cell is –, or that names another turn, or an attempt that is not the one that runs, changes nothing of it; nor does a line (of the log) of any other kind change the turn, the sessions or the spend. Held by `each_state_of_a_turn_meets_each_event_as_its_table_says` and `an_event_of_another_kind_changes_nothing_of_the_runs_turn`, in [`turns.rs`](../../crates/contexts/flow/domain/tests/domain/turns.rs).
2. A turn ends only by `turn.ended`: the first end of the attempt that runs settles it, as its `how` says, and an end after it changes nothing; however many of its attempts are lost, it goes on. Held by `the_first_end_settles_the_turn_and_a_later_end_changes_nothing`, in [`sessions.rs`](../../crates/contexts/flow/domain/tests/domain/sessions.rs), and `a_lost_attempt_never_ends_its_turn`, in [`turns.rs`](../../crates/contexts/flow/domain/tests/domain/turns.rs).
3. `judge_loss` says which kind of line (of the log) the loss of a turn's attempt is: a going turn goes on after each of its first three crashed attempts, which is `attempt.lost`, and the fourth crash ends it, lost, which is `turn.ended`; a preempted attempt counts none, nor does one taken in a way that the program does not know. The loss of a stopping turn's attempt ends it, stopped, whatever took the attempt. Held by `a_going_turn_survives_three_crashed_attempts_and_ends_lost_at_the_fourth`, `a_preempted_attempt_never_counts_against_its_turn` and `a_stopping_turn_whose_attempt_goes_ends_stopped`, in [`losses.rs`](../../crates/contexts/flow/domain/tests/domain/losses.rs).
4. A start that begins a turn opens the session that it names, of the kind that it names, where the run has no session of that number, and is that session's last start; the run keeps each session by its number; an end that names a line (of the log) moves its session's read through to it, and an end that names none leaves it where it stood. Held by `a_start_opens_the_session_that_it_names_once`, `the_first_end_settles_the_turn_and_a_later_end_changes_nothing` and `an_end_moves_its_sessions_read_through_only_where_it_names_a_line_of_the_log`, in [`sessions.rs`](../../crates/contexts/flow/domain/tests/domain/sessions.rs).
5. The run keeps what the card's turns have cost: the sum of the spends of the ends that settled them, so an end that changes nothing adds nothing. A turn in flight keeps the occasion that its start names, as it came. Held by `the_run_keeps_the_sum_of_the_spends_of_the_ends_that_settled_its_turns`, in [`spend.rs`](../../crates/contexts/flow/domain/tests/domain/spend.rs), and `a_turn_in_flight_keeps_the_occasion_that_its_start_names`, in [`turns.rs`](../../crates/contexts/flow/domain/tests/domain/turns.rs).
6. The step is the first row of the table of steps below that holds of the card's run, its situation and the time. A hold of turns stops turns in one sense, on an open card and a closed one: a decline's telling that it stopped is owed again once it no longer stands, as law 8's first clause says, and the run of a closed card that owes nothing is retired under it. Held by `each_row_gives_its_step_where_it_is_the_first_that_holds` and `a_hold_of_turns_stops_a_closed_cards_telling_until_it_lifts`, in [`steps.rs`](../../crates/contexts/flow/domain/tests/domain/steps.rs).
7. No build begins on a card that carries no yes where its word on the gate is gated or where it is untyped, nor ever on an ungated card, in working, landing and needs a person alike. In working and landing an ungated card is investigated. A decline's telling is the one exception: it is of the kind that acted last, as law 8 gives it, and is begun for the occasion `declined`. Held by `no_build_begins_on_a_card_that_carries_no_yes` and `needs_a_person_builds_only_where_working_would_and_a_telling_is_of_the_kind_that_acted_last`, in [`gate.rs`](../../crates/contexts/flow/domain/tests/domain/gate.rs).
8. A card owes a turn for the first of these that holds: a decline to tell, where a person declined the card after its last turn began to tell one, or a stop ended that turn, the card is closed and still carries the no, the program holds it and a turn of a kind that the program knows acted on it last, which the turn is of and runs in; else, of the kind that its role gives, the card's opening again, the turn that a stop ended, but a decline's telling, which the first clause alone owes, a first session of that kind, and news that wakes. A turn that a stop ended is owed again, for its own occasion and in its own session, once nothing that stops a turn stands, with no news: a hold of turns lifted, or the card handed back; it is owed no more once the card's role gives another kind. Intake and waiting for a yes give an investigation; working and landing a build, as law 7 allows; needs a person, the kind that acted last, but a build only where working would give one; any other role none. A turn begins in the session of its kind with the greatest number, or in a new one numbered past every session of the card, and is numbered past the card's last turn. A no that owes the telling is said by `card.declined`, or by an engineer's move of another's card into dropped, out of a role short of the gate, by the mover's own right, the card's reporter being whom the line (of the log) that created the card names: [board's table of yes and no](board.md#laws) reads both as a no, and this reading of the move is the one rule of board's that flow restates. The reporter's move into dropped, their own or a turn's that cites them, withdraws the card and owes none, nor does a move into dropped from past the gate. A turn that begins for a decline or an opening again pays what its line (of the log) owed; a no said where no turn has acted on the card owes no telling, then or later. Held by `each_occasion_begins_the_turn_that_it_owes`, `a_role_that_gives_no_kind_begins_no_turn`, `a_turn_for_a_decline_or_a_reopen_pays_what_its_line_of_the_log_owed_once`, `a_turn_begins_in_the_greatest_session_of_its_kind_or_one_past_every_session`, `a_turn_that_a_stop_ended_is_owed_again_once_nothing_stops_it`, `a_no_said_by_a_move_owes_the_telling_and_a_withdrawal_none` and `a_no_is_told_only_while_it_stands_and_one_that_no_turn_acted_on_owes_nothing`, in [`occasions.rs`](../../crates/contexts/flow/domain/tests/domain/occasions.rs).
9. A line (of the log) is news as the table of news below says, and only where a person wrote it, by their own hand or by their laptop's session. News that wakes wakes a session only past both its read through and its last start, and gathers before it begins a turn. Held by `each_line_of_the_log_is_news_as_its_row_says`, `news_gathers_ten_seconds_after_its_last_line_of_the_log_and_never_past_thirty_after_its_first` and `a_line_of_the_log_before_the_start_of_its_sessions_last_turn_wakes_it_no_more`, in [`news.rs`](../../crates/contexts/flow/domain/tests/domain/news.rs).
10. The platform's move that a line (of the log) calls for follows such a line once, while the card stands short of the gate and no person holds it: after `card.accepted`, `accepted`, into waiting to start; after `card.declined`, `declined`, and after a link of the kind `duplicate`, `duplicate`, each into dropped, the last while such a link stands on the card. The card's next move, close or opening again owes it no more, and a later line (of the log) that calls for one takes its place. Held by `the_platforms_move_follows_its_line_of_the_log_once`, in [`moves.rs`](../../crates/contexts/flow/domain/tests/domain/moves.rs).
11. A turn that ended lost owes its card's hand-on once, whoever holds the card: `card.handed_on` pays it, and the next turn that ends lost owes another. Held by `a_lost_turn_hands_its_card_on_once`, in [`moves.rs`](../../crates/contexts/flow/domain/tests/domain/moves.rs).
12. The step is a function of the run, the situation and the time: the same run, built from its parts in another order, gives the same step. Held by `the_same_inputs_built_in_another_order_give_the_same_step`, in [`steps.rs`](../../crates/contexts/flow/domain/tests/domain/steps.rs).

The turn's table, of law 1. Each row is a state of a card's turn, and each column a kind of line (of the log) that names the turn that runs and its attempt that runs; a cell gives the state after such a line, and – where it changes nothing. A loss gives the turn its next attempt, and counts one where the attempt crashed. The loss of a stopping turn's attempt is never written as `attempt.lost`, since law 3 makes it the turn's end; a reader that meets one reads it as the cell says.

| | `turn.started` | `attempt.lost` | `turn.stopping` | `turn.ended` |
|---|---|---|---|---|
| no turn runs | going, at its first attempt | – | – | – |
| going | – | going, at the next attempt | stopping | no turn runs, ended as it says |
| stopping | – | stopping, at the next attempt | – | no turn runs, ended as it says |

The table of steps, of law 6. A row gives its step where it holds and no row above it does.

| | step | where |
|---|---|---|
| 1 | stop the turn | a turn is going, and the card is closed and the turn tells no decline, or the program does not hold the card, or a hold of turns stands, whether the card is open or closed |
| 2 | wait, for a line (of the log) | a turn runs |
| 3 | hand on | the card's last turn ended lost, and the card was not handed on since |
| 4 | move, as law 10 says | a line (of the log) calls for the platform's move, the card stands short of the gate, and no person holds it; for `duplicate`, a link of that kind stands on the card |
| 5 | wait, for a line (of the log) | the card is open, and the program does not hold it or a hold of turns stands; or the card is closed, owes a decline to tell, and a hold of turns stands |
| 6 | retire its run | the card is closed, and owes no decline to tell |
| 7 | move into working, `begun` | the card waits to start, and a slot is free for it |
| 8 | begin a turn | the card owes one now, as law 8 says |
| 9 | wait | until the card's news has gathered, where it gathers; else for a line (of the log) |

The table of news, of law 9, for a line (of the log) that a person wrote, by their own hand or by their laptop's session.

| | kinds |
|---|---|
| wakes | `comment.added`, `ask.answered`, `card.handed_back`, `card.moved`, and `card.edited` where it writes a new body |
| rides, and begins no turn of itself | `card.edited` with no new body, `card.assigned`, `card.taken`, `tag.added` and `tag.removed` |
| no news | every other kind |
