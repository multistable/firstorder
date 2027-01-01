-- SPDX-License-Identifier: Apache-2.0
-- The agents' actors: one for each kind of session in each organisation, by which the
-- lines of its turns are signed, and as which its turns are shown a card.

-- An agent has no address, which `actors_a_person_has_an_address` says already, and says
-- the kind of session that it is for, which no other actor does. The kinds are those that
-- this release knows: one that adds a kind widens the check.
ALTER TABLE actors
    ADD COLUMN session_kind text CHECK (session_kind IN ('build', 'investigate')),
    DROP CONSTRAINT actors_kind_check,
    ADD CONSTRAINT actors_kind_check CHECK (kind IN ('person', 'platform', 'automation', 'agent')),
    ADD CONSTRAINT actors_an_agent_has_a_kind_of_session CHECK ((kind = 'agent') = (session_kind IS NOT NULL));

CREATE UNIQUE INDEX actors_one_agent_of_a_kind ON actors (org, session_kind) WHERE kind = 'agent';

-- An organisation is made with its agents from this release on, and those that are here are
-- given theirs. One that the release before makes while both run is given each as a turn
-- first asks for it. Both database roles keep and read actors already, so no grant is new.
INSERT INTO actors (org, id, kind, session_kind)
SELECT organisations.id, gen_random_uuid(), 'agent', kinds.session_kind
FROM organisations
CROSS JOIN (VALUES ('build'), ('investigate')) AS kinds (session_kind);
