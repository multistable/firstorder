# A wait on a person is a fact, and no timer reminds them of it

Status: narrowed by 2026-12-23-nothing-enters-a-board-except-through-one-of-its-channels.md

## Context

- **What `people.toml` held.** Its table `[reminders]` held three keys that counted a person's wait in working days: `remind_after_working_days`, `lead_after_working_days` and `someone_else_after_working_days`. At this change's base, each is a required field of `Reminders`, in [`crates/wire/src/policy/people.rs`](../../crates/wire/src/policy/people.rs). A fourth key, `unseen_after_hours`, counts the hours after which a session that no one touches is reminded of.
- **What the board's page promised.** The row **lead (of a tag's route)** of [`docs/spec/board.md`](../spec/board.md) said that a person who stays quiet on a card that waits on them is reminded in three steps. The first reminds them, the second tells the lead of the route that brought the card, and the third asks another person, each step after the working days that its key counts.
- **What reads the three keys.** No code. They stand in the type, its sample, the text of two tests and the row of the board's page, and nowhere else.
- **What `wire` holds itself to.** A field enters in the change whose code first answers it, so that nothing is there that no code uses: the hub of [`crates/wire/`](../../crates/wire/AGENTS.md).

## Decision

No reminder ladder is built. A wait on a person is a fact, which stands in that person's list of what waits on them. No step reminds a person after a count of working days, and no clock changes a card's engineer.

- The three keys leave `people.toml`. `unseen_after_hours`, a session's, stays, and so does the table `[working]`.
- The row **lead (of a tag's route)** says what a lead is, and nothing of reminders.
- This reverses the three keys and that sentence of the board's page.
- The rule's home is the board's page, [`docs/spec/board.md`](../spec/board.md). Its row **role (of a column)** names the roles in which a card waits on a person. Its law 6 says how a card is given its engineer: as it enters such a role, or by a person's move. The page of flow, [`docs/spec/flow.md`](../spec/flow.md), says what a reminder is: its row **reminder** is a wake at a set time that a session asked for, and its row **working day** a day of the policy's working week.

## Alternatives

- **Keep the keys until a ladder is built.** They would promise what no code does, and an install that sets them would believe that someone is reminded.
- **Make the keys optional, and read none of them.** The reading would take, in silence, what the program does nothing with.
- **Build the ladder.** Refused: a wait is a fact that the person's list shows, and no clock reminds in steps or gives the card to another person.

## Consequences

- A `people.toml` of the older shape sets all three keys, since each was required, and is refused `bad_policy` one key at a check. The one problem is at that key's line, and names the key and the one key that `[reminders]` takes, until all three are gone. Which of the three comes first is the order in which the TOML reader takes a table's keys. Held by the test `a_people_file_of_the_older_shape_is_refused_one_key_at_a_check`, in [`crates/hosts/firstorder/tests/firstorder/policy.rs`](../../crates/hosts/firstorder/tests/firstorder/policy.rs).
- No contract changes. The shapes of the policy's files are read from a folder and published in no schema of `contracts/`, which is all that OUT-003 compares.
- That list, and how a person learns what stands in it, are built with the code that owns them, and say then what they read.
