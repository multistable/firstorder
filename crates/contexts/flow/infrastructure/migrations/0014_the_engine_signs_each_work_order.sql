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

-- The release before this one signs none, and its engines may still work while this runs and
-- after it: what they left before, and what they leave yet, is an offer with neither. So no
-- row of `runs` is written here. An engine of this release looks for such offers under each
-- lease that it claims, and no engine of an earlier lease keeps anything from then on.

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
