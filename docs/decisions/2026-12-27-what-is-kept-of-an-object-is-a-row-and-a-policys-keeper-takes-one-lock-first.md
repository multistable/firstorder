# What is kept of a policy's object is a row beside the policy, and whoever keeps a policy takes its organisation's one lock first

Status: accepted

## Context

- An object that an organisation configures has a generation, and may have a manager: [`2026-12-23-one-api-with-three-faces-and-one-shape-of-object.md`](2026-12-23-one-api-with-three-faces-and-one-shape-of-object.md). The policy's files hold its spec, and say neither.
- A write of an object makes the next policy of its whole organisation, so two writes of objects that have nothing to do with each other meet on one number. Each must be judged on the policy that it follows, and nothing made a second writer wait before it read that one.

## Decision

- **A row for each object.** The table `objects` keeps an object's generation and its manager, by organisation, collection and id. An object with no row is at generation 1 and managed by hand. Its spec stays in the policy's files. Its etag is worked out from its spec, its generation and its manager, and is kept nowhere.
- **One lock for each organisation.** Whoever keeps a policy, or anything of an object, takes it before any other lock of its order, and then reads the last policy. A policy or a row kept without it is refused. Whoever only reads takes no lock.
- **One statement reads both,** the last policy and what is kept of an object, so that they are of one moment.

The rule's home is law 59 of the board's page, [`docs/spec/board.md`](../spec/board.md).

## Alternatives

- **No lock: the second writer fails on the policy's number, and is run again** by one function that every writer shares. This was the store's way before, and it served a program's start. Refused for the write of an object: one number serves a whole organisation, so writers of unrelated objects would fail as a matter of course, each after its work was done, and be judged again from the beginning. Under the lock a writer waits first and is judged once. And a writer that forgets the lock is refused on every run, where one that forgot to run again would fail only in a race.
- **The database's serializable transactions, and no lock of our own.** Refused for the same reason: the database then refuses one of two writers when it commits, after its work, and every writer needs the shared function that runs it again.
- **Two statements, one for the policy and one for the row.** A write that finishes between them joins one policy to the row of another. With that fault put in on purpose, a test found such a pair.

## Consequences

- **A second unit waits, and is judged on what the first kept.** Past the time that the store gives a wait, it is refused as busy, which is safe to send again as it is. A unit that holds the lock and does nothing is ended by the database. Two organisations do not wait for each other, unless the keys of their two locks, of 64 bits each, are one. Held by `a_second_unit_that_locks_the_policy_waits_and_keeps_its_own_after_the_firsts` and `an_organisations_policy_and_objects_wait_for_its_own_lock_alone`.
- **A writer that forgets the lock is refused.** Held by `a_call_out_of_the_units_order_is_misused`.
- **A program that was built before this change takes no lock.** No release has been cut, so such a program is a build of the main branch from before it. Where one keeps a policy at the same moment as a program with the lock, and is first, the newer finds its number taken and is refused as busy; sent again, it is judged on the policy that the older kept. The newer keeps nothing in that moment: `a_policys_number_that_a_writer_with_no_lock_kept_first_is_busy` holds it, with a policy's row kept under no lock in the older program's place, since no test runs an older build.
- **A program's start leaves the rows alone.** It may keep files that change an object's spec, and the object's generation and manager then stay as they were, behind its spec: a row names no policy, so nothing shows it. Held by `the_settings_are_those_of_the_policy_kept_last`, which reads three specs at one generation under three etags. This ends with the change by which a start keeps its files only where its organisation has no policy.
- **The row comes before its first writer.** On the day of this record no program writes one, none removes an object, and no line of the log says who managed an object before. The change that brings each says what it does to the row: a generation never falls, and a manager does not pass to an object that is made again under the same id.
- **The one moment is held by a sure test,** `the_last_policy_and_an_object_are_read_by_one_statement`: a read that waits while another unit keeps both answers both as that unit left them. A race, `a_policy_and_an_object_are_read_at_one_moment`, stands beside it.
