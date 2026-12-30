-- SPDX-License-Identifier: Apache-2.0
-- The signature of an attempt's work order by the engine that offered it, and what the
-- platform's database role does with it.

-- The id of the key that signed the work order, and the signature, each as a text; neither
-- until the engine has signed it, and no claim finds an offer until then. The signature is of
-- the bytes of `work_order` as it was written, so a row's order never changes: one that the
-- engine writes anew is a row made anew, with neither.
ALTER TABLE attempts
    ADD COLUMN signed_by text,
    ADD COLUMN signature text,
    ADD CHECK ((signed_by IS NULL) = (signature IS NULL));

-- The release before this one signs none, and nothing else would have the engine look at the
-- card of an offer that it left: each such card is due now, so that the engine signs its offer.
-- One that is due sooner stays so, and since when each has failed is left as it was.
INSERT INTO runs (org, card, due_at)
    SELECT DISTINCT org, card, now() FROM attempts WHERE runner IS NULL
    ON CONFLICT (org, card) DO UPDATE SET due_at = LEAST(runs.due_at, EXCLUDED.due_at);

-- The platform's database role, which runs the engine, writes both columns, and the callers'
-- reads them by what it holds on the whole table, to hand both to a pool. A run that is not
-- told the name is refused, and keeps nothing.
DO $$
DECLARE
    platform text := nullif(current_setting('firstorder.platform', true), '');
BEGIN
    IF platform IS NULL THEN
        RAISE EXCEPTION 'The flow''s migrations grant the platform''s database role the write of a work order''s signature, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT UPDATE (signed_by, signature) ON attempts TO %I', platform);
END
$$;
