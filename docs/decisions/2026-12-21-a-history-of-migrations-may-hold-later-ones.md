# A history of migrations may hold later ones than a program's

Status: accepted

## Context

- **Two releases at once.** A release rolls out while the one before it still runs, and a release that goes wrong is rolled back. Either way, a program starts against a database whose history of migrations a newer program wrote, and that holds migrations that the program does not.
- **What the driver does with them.** `sqlx` refuses such a history by default: its run checks each migration that the history holds against the program's, and answers `migration <n> was previously applied but is missing in the resolved migrations`, unless the migrator is told to ignore what is missing (outside this repository: `sqlx-core` 0.9.1, `src/migrate/migrator.rs`, `validate_applied_migrations` and `Migrator::set_ignore_missing`; the words in `src/migrate/error.rs`).
- **What the runner did.** The runner of each context's migrations, [`crates/utils/pg/src/migrations.rs`](../../crates/utils/pg/src/migrations.rs), kept the default, and answered such a history `Unfit`, so that a program rolled back would not start.

## Decision

The runner lets a history hold later migrations than the program's: it leaves them as they are, and runs those of the program's that the history lacks. A migration of the program's that has changed since it ran is still `Unfit`. Every migration leaves the schema readable by the release before it: what a release adds, it adds in one migration, and the old form goes in a migration of the next release. The migrations that key a context's tables by organisation are an exception: access's, the board's and flow's each replace, in the same release, the keys by which the release before kept its rows, since a key without the organisation cannot stand beside a second organisation. No database exists outside tests when they land, so no release before one of them ever runs on a database that it migrated. A table kept beside the log asks more, since a program that does not keep it writes the lines and no rows: the release before keeps the table already, or the release that adds it fills it from the log.

## Alternatives

- **Refuse a history that holds a migration that the program does not.** A release rolled back would not start, though the schema that it finds was made to be read by it.
- **Tell apart, now, a schema that a program cannot read.** Only the migrations that key a context's tables by organisation change what a release before them reads, and no release before one of them ever runs on a database that it migrated, so there is nothing yet to tell apart, and no case to test it on.

## Consequences

- That each migration leaves the schema readable by the release before it is held by review.
- Held by `a_history_that_holds_a_later_migration_runs_nothing_again_and_a_changed_one_is_unfit`, in [`crates/utils/pg/tests/pg/migrate.rs`](../../crates/utils/pg/tests/pg/migrate.rs).
