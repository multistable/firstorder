-- SPDX-License-Identifier: Apache-2.0
-- What makes due the cards that wait for their organisation's first pool: when the offer of a
-- card's turn last found no pool, and which organisations have one. A card is due for its pool
-- where both are there, whichever was kept first, so the unit that makes the pool finds no
-- card and waits for none, and a card whose offer finds no pool while one is being made is
-- due once both units are kept.

-- When the offer of the card's turn last found no pool, null where the card waits for none. A
-- time, since the platform's database role reads the table across organisations, and a table
-- so read holds ids, numbers and times alone.
ALTER TABLE runs ADD COLUMN no_pool_at timestamptz;

-- The cards that wait for a pool, which the engine looks for at each beat.
CREATE INDEX runs_with_no_pool ON runs (org, card) WHERE no_pool_at IS NOT NULL;

-- Each organisation that has a pool, and when its first was made, both said by the unit that
-- made that one. A card that waited for it is due from then at the earliest, so that what is
-- told of how late the engine is holds nothing of the wait for a pool. The table of the pools
-- holds words, so it is not read across organisations, and this one is. Nothing removes a pool
-- yet, so nothing removes a row: what comes to remove an organisation's last pool is to remove
-- its row here too.
CREATE TABLE pooled (
    org text PRIMARY KEY,
    made_at timestamptz NOT NULL
);

-- No row of a pool says when it was made. So a pool that is there already counts from this run,
-- as the marks below do, which are no older.
INSERT INTO pooled (org, made_at) SELECT DISTINCT org, now() FROM pools;

-- The row of a card that a release before this one kept does not say whether it waits for a
-- pool. So each card that is due at no time is marked as if it did, and so is each card of an
-- organisation that has no pool, until an engine of this release next takes a step of it. One
-- that waits for something else is so looked at once more than it needs. Where the
-- organisation has a pool already, that is at the first beats of such an engine, since no
-- release before this one made a card due for a pool that was made; else it is once the
-- organisation has its first pool, where that comes sooner than the card's next step. A card
-- is marked and not made due: an engine of the release before may have the lease still, and
-- would take up a card that is due, and leave it at no time and unmarked. No statement of that
-- release takes a mark away.
UPDATE runs SET no_pool_at = now()
WHERE due_at IS NULL OR NOT EXISTS (SELECT FROM pooled WHERE pooled.org = runs.org);

ALTER TABLE pooled ENABLE ROW LEVEL SECURITY;

-- The callers' database role, as which a pool is made, makes a row, and reads none. The
-- platform's reads them: an organisation's in that organisation's transactions, and every one's
-- in a transaction bound to none. A run that is not told both names is refused, and keeps
-- nothing.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations put a row rule on the table of the organisations that have a pool for the callers'' database role and for the platform''s, and grant to each, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('CREATE POLICY one_organisation ON pooled TO %I, %I
        USING (org = nullif(current_setting(%L, true), %L))
        WITH CHECK (org = nullif(current_setting(%L, true), %L))',
        callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    EXECUTE format('CREATE POLICY every_organisation ON pooled FOR SELECT TO %I
        USING (nullif(current_setting(%L, true), %L) IS NULL)', platform, 'firstorder.key', '');
    EXECUTE format('GRANT INSERT ON pooled TO %I', callers);
    EXECUTE format('GRANT SELECT ON pooled TO %I', platform);
END
$$;
