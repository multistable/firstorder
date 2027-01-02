// SPDX-License-Identifier: Apache-2.0
//! The list of what the flow's migrations grant to its two database roles, each with the calls that need it, which the tests of the roles hold the catalogue to.

use pg::TestDatabase;

/// What the flow's migrations grant to anyone but the tables' owner, each a database role, a table or a sequence, and a privilege, in their order: what each call of the store needs, the front's read of the fleet's row, and its read of what no line says of a card, and nothing else.
pub(crate) const GRANTED: [(&str, &str, &str); 68] = [
    // `lock_claims`, `queue` and `lock_offers`, which read what a pool claimed and what waits
    // for it;
    // `keep_claim`, which reads the work order, and what signed it; `keep_listed`, which finds
    // each attempt; and `share_attempt`, `lock_attempt`, `keep_report` and `mark_stopped`, which read one.
    (TestDatabase::ROLES.callers, "attempts", "SELECT"),
    // `keep_report`, which keeps what a turn does now, and since when it says so.
    (TestDatabase::ROLES.callers, "attempts.doing", "UPDATE"),
    (TestDatabase::ROLES.callers, "attempts.doing_at", "UPDATE"),
    // `keep_claim`, `keep_listed` and `keep_report`, which keep when a claim was last heard
    // of.
    (TestDatabase::ROLES.callers, "attempts.heard_at", "UPDATE"),
    // `keep_listed`, which keeps that a call listed an attempt.
    (TestDatabase::ROLES.callers, "attempts.listed", "UPDATE"),
    // `keep_report`, which keeps when an attempt last reported, as far as that counts as heard.
    (
        TestDatabase::ROLES.callers,
        "attempts.reported_at",
        "UPDATE",
    ),
    // `keep_claim`, which names the runner that claimed an attempt; and the locks of
    // `lock_claims`, `lock_offers`, `share_attempt` and `lock_attempt`, which ask one of the
    // nine.
    (TestDatabase::ROLES.callers, "attempts.runner", "UPDATE"),
    // `keep_report`, which keeps what an attempt has spent, and when it reported first.
    (TestDatabase::ROLES.callers, "attempts.spend", "UPDATE"),
    (TestDatabase::ROLES.callers, "attempts.started_at", "UPDATE"),
    // `mark_stopped`, which keeps when a report was first answered to stop.
    (TestDatabase::ROLES.callers, "attempts.stopped_at", "UPDATE"),
    // The front's read of how many of the engine's beats failed, `read` of `PostgresFleet`,
    // which is no call of a port.
    (TestDatabase::ROLES.callers, "fleet.failed_beats", "SELECT"),
    // The same read, of since when the card that has been due longest is due, over every
    // organisation, and since when the effect that has been is.
    (
        TestDatabase::ROLES.callers,
        "fleet.oldest_due_card",
        "SELECT",
    ),
    (
        TestDatabase::ROLES.callers,
        "fleet.oldest_due_effect",
        "SELECT",
    ),
    // The same read, of when the engine's lease runs out.
    (TestDatabase::ROLES.callers, "fleet.until", "SELECT"),
    // The program's start, which reads whether the tables fit its migrations.
    (TestDatabase::ROLES.callers, "flow_migrations", "SELECT"),
    // `keep_pool`, `lock_organisation` and `share_organisation`, which make the
    // organisation's row where there is none.
    (TestDatabase::ROLES.callers, "organisation_flow", "INSERT"),
    // `lock_organisation` and `share_organisation`, which read the pause.
    (TestDatabase::ROLES.callers, "organisation_flow", "SELECT"),
    // `keep_pause`, which keeps the four values of a pause, or clears them; and the two
    // locks of the row, which ask one of them.
    (
        TestDatabase::ROLES.callers,
        "organisation_flow.paused_by",
        "UPDATE",
    ),
    (
        TestDatabase::ROLES.callers,
        "organisation_flow.paused_line",
        "UPDATE",
    ),
    (
        TestDatabase::ROLES.callers,
        "organisation_flow.paused_since",
        "UPDATE",
    ),
    (
        TestDatabase::ROLES.callers,
        "organisation_flow.paused_why",
        "UPDATE",
    ),
    // The read of what the engine has taken, by its organisation: `taken`. No call of a
    // pool's makes it yet; and the number passes an arrival that was set aside too, so it
    // does not show by itself that what a call told was acted on.
    (TestDatabase::ROLES.callers, "places.org", "SELECT"),
    (TestDatabase::ROLES.callers, "places.taken", "SELECT"),
    // `keep_pool`, which says that the organisation has a pool, and when its first was made.
    (TestDatabase::ROLES.callers, "pooled", "INSERT"),
    // `keep_pool`, which makes a pool.
    (TestDatabase::ROLES.callers, "pools", "INSERT"),
    // `lock_pool`, which reads it.
    (TestDatabase::ROLES.callers, "pools", "SELECT"),
    // `keep_active` and `keep_none_active`, which move it; and `lock_pool`'s lock, which
    // asks it.
    (TestDatabase::ROLES.callers, "pools.active", "UPDATE"),
    // `keep_active`, which makes a runner's row as it first registers.
    (TestDatabase::ROLES.callers, "runners", "INSERT"),
    // `keep_active`, whose insert reads the row that it finds, and `keep_heard`, which
    // finds a runner's.
    (TestDatabase::ROLES.callers, "runners", "SELECT"),
    // `keep_active`, which keeps what a runner that registers again says, and
    // `keep_heard`, what one that is heard does.
    (TestDatabase::ROLES.callers, "runners.build", "UPDATE"),
    (TestDatabase::ROLES.callers, "runners.heard_at", "UPDATE"),
    (TestDatabase::ROLES.callers, "runners.version", "UPDATE"),
    // `unlogged`, which reads since when the program fails at a card. What else it reads,
    // of an attempt, a pool, a runner, a pause and the fleet, the grants before this one hold.
    (TestDatabase::ROLES.callers, "runs.card", "SELECT"),
    (TestDatabase::ROLES.callers, "runs.failing_since", "SELECT"),
    (TestDatabase::ROLES.callers, "runs.org", "SELECT"),
    // `remove_offer` and `remove_gone`, which remove an offer and an attempt that is gone.
    (TestDatabase::ROLES.platform, "attempts", "DELETE"),
    // `keep_offer`, which makes an attempt's row.
    (TestDatabase::ROLES.platform, "attempts", "INSERT"),
    // `lock_attempts`, which reads a card's; `offer_of`, which reads its offer whole; the
    // other seven that write, which find a turn's; and `make_attempted_due`, which reads
    // which cards have one.
    (TestDatabase::ROLES.platform, "attempts", "SELECT"),
    // `keep_lapsed`, which writes when a claim lapsed.
    (TestDatabase::ROLES.platform, "attempts.lapsed_at", "UPDATE"),
    // `keep_priority`, which writes the priority of a card whose offer waits.
    (TestDatabase::ROLES.platform, "attempts.priority", "UPDATE"),
    // `keep_signature`, which writes the signature of a work order, and which key made it.
    (TestDatabase::ROLES.platform, "attempts.signature", "UPDATE"),
    (TestDatabase::ROLES.platform, "attempts.signed_by", "UPDATE"),
    // `keep_stopped`, which writes it; and `lock_attempts`'s lock, which asks it.
    (
        TestDatabase::ROLES.platform,
        "attempts.stopped_at",
        "UPDATE",
    ),
    // `remove_effect`, which removes an effect that is owed no more.
    (TestDatabase::ROLES.platform, "effects", "DELETE"),
    // `owe`, which makes an effect's row.
    (TestDatabase::ROLES.platform, "effects", "INSERT"),
    // `effect`, `lock_effect` and `due_effects`, which read it; `keep_effect` and
    // `remove_effect`, which find it; and the cell's `organisations_due` and `renew`, which
    // read every organisation's.
    (TestDatabase::ROLES.platform, "effects", "SELECT"),
    // `keep_effect`, which writes what a try left; and `lock_effect`'s lock, which asks one
    // of the four.
    (TestDatabase::ROLES.platform, "effects.due_at", "UPDATE"),
    (
        TestDatabase::ROLES.platform,
        "effects.failing_since",
        "UPDATE",
    ),
    (TestDatabase::ROLES.platform, "effects.tries", "UPDATE"),
    (
        TestDatabase::ROLES.platform,
        "effects.try_ends_at",
        "UPDATE",
    ),
    // The cell's `claim`, `renew` and `give_back`, and `fence`, which read the fleet's row
    // under its lock.
    (TestDatabase::ROLES.platform, "fleet", "SELECT"),
    // The cell's `claim`, `renew` and `give_back`, which write the lease into it, `renew`
    // with since when the oldest work is due; and its lock, which asks it.
    (TestDatabase::ROLES.platform, "fleet", "UPDATE"),
    // The program's start, which reads whether the tables fit its migrations.
    (TestDatabase::ROLES.platform, "flow_migrations", "SELECT"),
    // The cell's `claim`, which draws the lease's number.
    (TestDatabase::ROLES.platform, "leases", "USAGE"),
    // `offer_to`, which reads whether the organisation is paused, and `pause_line`, which
    // reads the line by which it is.
    (
        TestDatabase::ROLES.platform,
        "organisation_flow.org",
        "SELECT",
    ),
    (
        TestDatabase::ROLES.platform,
        "organisation_flow.paused_line",
        "SELECT",
    ),
    (
        TestDatabase::ROLES.platform,
        "organisation_flow.paused_since",
        "SELECT",
    ),
    // `mark_due`, `take_to` and `count_failure`, which make an organisation's place where it
    // has none.
    (TestDatabase::ROLES.platform, "places", "INSERT"),
    // `place`, which reads it under its lock; `taken`, which reads what is taken;
    // `mark_due`, `take_to` and `count_failure`, which read each as they move it;
    // and the cell's `places`, which reads every organisation's.
    (TestDatabase::ROLES.platform, "places", "SELECT"),
    // `mark_due`, `take_to` and `count_failure`, which move it; and `place`'s lock, which
    // asks it.
    (TestDatabase::ROLES.platform, "places", "UPDATE"),
    // `due`, which reads whether the organisation has a pool; and the cell's
    // `organisations_due` and `renew`, which read which organisations have one, and the
    // last of the two when each one's first was made.
    (TestDatabase::ROLES.platform, "pooled", "SELECT"),
    // `offer_to`, which reads the organisation's first pool made, and its slots.
    (TestDatabase::ROLES.platform, "pools.id", "SELECT"),
    (TestDatabase::ROLES.platform, "pools.made", "SELECT"),
    (TestDatabase::ROLES.platform, "pools.org", "SELECT"),
    (TestDatabase::ROLES.platform, "pools.slots", "SELECT"),
    // `make_due`, `mark_due`, `make_attempted_due`, `keep_due`, `await_pool`, `await_resume`
    // and `keep_failing`, which make a card's due time where it has none.
    (TestDatabase::ROLES.platform, "runs", "INSERT"),
    // `due_at` and `due`, which read it; `failing_since`, which reads since when the card
    // has failed; `make_due`, `mark_due`, `make_attempted_due` and `make_resumed_due`, which
    // read the due time as they move it; and the cell's `organisations_due` and `renew`,
    // which read every organisation's.
    (TestDatabase::ROLES.platform, "runs", "SELECT"),
    // The four that move it as they read it; and `keep_due`, `await_pool`, `await_resume` and
    // `keep_failing`, which keep it with since when the card has failed, and whether it waits
    // for a pool or for its organisation to be resumed.
    (TestDatabase::ROLES.platform, "runs", "UPDATE"),
];
