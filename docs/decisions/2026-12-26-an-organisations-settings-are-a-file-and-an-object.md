# An organisation's settings are a file of their own, and are read as an object

Status: accepted

## Context

- **Where they stood.** The file `people.toml` of the policy held two tables that say nothing of a person: `[working]`, the days that are worked and their time zone, and `[reminders]`, whose one key, `unseen_after_hours`, counted the hours after which a session that no one touches is reminded of. Both were required, so an organisation that wanted one more person in the file had to state its week.
- **What obeys them.** No program. They were read, checked and kept, and nothing asked them.
- **What an object needs.** The published language gives every configured thing one shape: what was written of it, the `spec`; each value in force that the spec leaves out, with its source, the `defaults`; an etag; a generation. None was read over HTTP. A value that is required has no default to tell, and a table of the people's file is no object of its own.

## Decision

The settings leave `people.toml` for a file of their own, `settings.toml`, and an organisation reads them as one object, at `GET /v1/orgs/{org}/settings`.

- There are four, each of which may be left out: `name`, `working_days`, `zone` and `unseen_ask_after_hours`. The program's own value of each is a value of its type, in one place, and `default_policy` holds no `settings.toml`: values written there would read as the organisation's.
- The hours' meaning changes: they are those after which an ask that nobody was shown passes to its card's engineer. The key says so by its name.
- The two tables have no reader at the old place. A `people.toml` that holds one is refused.
- The `spec` is read from the policy kept last. Their generation and their manager are what the store keeps of them beside that policy, as law 59 of the board's page says.
- The etag is worked out at each read, from the object's collection, id, generation, manager and spec, and kept nowhere, so that it never says another state than the one kept.
- The endpoint declares the permission `settings.read`. It is not asked yet, as no endpoint's is: whoever shows a live token of the organisation reads four values, none of them a secret.
- This changes what the record `2026-12-20-a-wait-on-a-person-is-a-fact-and-no-timer.md` says stays in `people.toml`: `unseen_after_hours` and the table `[working]`. The rest of that record stands: no ladder reminds a person, and an ask that passes on is one that nobody was shown, and not one that a person leaves unanswered.
- The rule's home is the board's page, `docs/spec/board.md`.

## Alternatives

- **Keep the two tables where they are, and build the object from them.** The object would read from a file that is named for something else, and a write of the settings would rewrite the people's.
- **Read the old place too, for a time.** Two places would hold one fact, and one would win in silence. Nobody outside runs the program yet.
- **State the values in the default policy's own `settings.toml`.** A default would then be told as something that somebody wrote, and an organisation could not tell its own choice from the program's.
- **Keep the etag in a column.** It would be a second copy of the object, which a write by hand leaves false.
- **Ask the permission in the same change.** Access's check is asked by access's own use cases alone, and no endpoint can call it yet.

## Consequences

- A `people.toml` of the older shape is refused `bad_policy`, one of its two tables at a check, at that table's line, and whoever wrote it moves the values to `settings.toml` under their new names. Held by `a_people_file_of_the_older_shape_is_refused_one_table_at_a_check`.
- A program that starts on a store whose last policy is of the older shape keeps the policy that it starts with, which is another, before it serves. An older program, started again on a store whose last policy holds a `settings.toml`, does not know that file: it keeps its own policy as the next.
- The next collection copies the pattern, which `.agents/patterns/the-file-to-copy.md` names.
- An empty `name` is taken. A `zone` that no time zone database holds was not refused on the day of this record; law 18 of the board's page says how it is judged.
