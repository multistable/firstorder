-- SPDX-License-Identifier: Apache-2.0
-- Which organisation each installation of an app of the program's belongs to: its route.

-- What an outside service sends to an app names, where it says whose it is, an
-- installation, by the service's own id, and never an organisation. So a route is read
-- before any organisation is known, in a transaction bound to none, and the table is the
-- cell's: it carries no row rule, and its column is `organisation`, not the key `org`,
-- which a row rule compares. Whoever may read it reads all of it, so it holds ids alone:
-- the app's word, the service's id for the installation, as text, since not every
-- service's is a number, and the organisation. The app and the service's id are its key,
-- so that two organisations never have one installation, and two apps may each have an
-- installation of one id.
CREATE TABLE routes (
    app text NOT NULL,
    installation text NOT NULL,
    organisation org_id NOT NULL REFERENCES organisations (id),
    PRIMARY KEY (app, installation)
);

-- The callers' database role reads the routes, since what a service sends is answered as
-- that role. Neither role writes one, since nothing that runs keeps a route, and the
-- platform's is granted nothing. A run that is not told the callers' name is refused, and
-- keeps nothing, as the migrations that grant before this one are.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
BEGIN
    IF callers IS NULL THEN
        RAISE EXCEPTION 'Access''s migrations let the callers'' database role read the routes of the installations, and were not told its name: tell the run it, as the setting `firstorder.callers`, which access''s `migrate` sets from its `DatabaseRoles`.';
    END IF;
    EXECUTE format('GRANT SELECT ON routes TO %I', callers);
END
$$;
