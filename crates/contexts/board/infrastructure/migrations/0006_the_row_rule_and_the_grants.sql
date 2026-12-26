-- SPDX-License-Identifier: Apache-2.0
-- The row rule on every table of the board's, and what its two database roles, the
-- callers' and the platform's, may do with them: the run of migrations is told their
-- names, and no migration makes a role.

-- Each row is read and written, by either of the board's database roles, in its
-- organisation's transactions alone: those whose key is its organisation. A transaction
-- bound to none reaches none, but that the platform's database role reads every
-- organisation's head there, below. The rule is enabled and not forced, so that the
-- tables' owner, the migrations' role, reaches every row.
ALTER TABLE boards ENABLE ROW LEVEL SECURITY;
ALTER TABLE cards ENABLE ROW LEVEL SECURITY;
ALTER TABLE events ENABLE ROW LEVEL SECURITY;
ALTER TABLE head ENABLE ROW LEVEL SECURITY;
ALTER TABLE keys ENABLE ROW LEVEL SECURITY;
ALTER TABLE links ENABLE ROW LEVEL SECURITY;
ALTER TABLE policies ENABLE ROW LEVEL SECURITY;

-- The callers' database role serves every caller but the platform: it keeps the cards
-- that they create and the lines of their commands, a command's receipt, a card's links
-- and a policy with its boards, and reads all of these. Of the log it keeps the kinds of
-- the board's own commands alone, by a restrictive policy that lets through the kinds
-- that it names and no other, so that a kind that the program adds later is refused it
-- until a migration names it. The platform's database role is to serve the platform: that
-- the store serves each role as its own is designed and not built. It is granted what the
-- platform's calls use today: it locks a card and reads its lines, reads the policy in
-- force and follows the log, and keeps the lines of the platform's own commands and of the
-- engine's kinds on a card that it locks, with the card's revision and the head; it reads
-- no board, receipt or link, creates no card, keeps no receipt, link or policy, and changes
-- no board. Each role is granted a right when a call of its needs it, and no sooner, but
-- for one read, which is designed and which no call makes yet: the platform's of every
-- organisation's head, in a transaction bound to none, ids and numbers alone, so that one
-- read finds each organisation whose log has moved; bound to an organisation, it reads
-- that organisation's head alone, as anyone does. Neither deletes a row but a
-- card's link, nor reads the history of migrations, which the migrations' role alone
-- writes. A run that is not told both names, as one by hand is unless it sets them, is
-- refused, and keeps nothing: a run that granted nothing would be kept, and no later run
-- would grant again.
DO $$
DECLARE
    callers text := nullif(current_setting('firstorder.callers', true), '');
    platform text := nullif(current_setting('firstorder.platform', true), '');
    rule text := 'CREATE POLICY one_organisation ON %I TO %I, %I
        USING (org = nullif(current_setting(%L, true), %L))
        WITH CHECK (org = nullif(current_setting(%L, true), %L))';
    tables text[] := ARRAY['boards', 'cards', 'events', 'head', 'keys', 'links', 'policies'];
    ruled text;
    -- The kinds of the board's own commands, each a line that a caller's command writes.
    kinds text[] := ARRAY[
        'card.created', 'card.edited', 'card.moved', 'card.accepted', 'card.declined',
        'card.closed', 'card.reopened', 'card.split', 'card.taken', 'card.handed_back',
        'card.assigned', 'comment.added', 'comment.edited', 'comment.withdrawn', 'note.added',
        'tag.added', 'tag.removed', 'link.added', 'link.removed', 'file.attached', 'ask.put',
        'ask.shown', 'ask.answered', 'ask.withdrawn', 'check.set', 'check.waived'];
BEGIN
    IF callers IS NULL OR platform IS NULL THEN
        RAISE EXCEPTION 'The board''s migrations put a row rule on its tables and grant them to the callers'' database role and to the platform''s, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the board''s `migrate` sets from the database roles that it is given.';
    END IF;
    FOREACH ruled IN ARRAY tables LOOP
        EXECUTE format(rule, ruled, callers, platform, 'firstorder.key', '', 'firstorder.key', '');
    END LOOP;
    EXECUTE format(
        'CREATE POLICY the_callers_kinds ON events AS RESTRICTIVE FOR INSERT TO %I
            WITH CHECK (kind = ANY (%L::text[]))',
        callers, kinds
    );
    EXECUTE format(
        'CREATE POLICY the_platform_looks ON head FOR SELECT TO %I
            USING (nullif(current_setting(%L, true), %L) IS NULL)',
        platform, 'firstorder.key', ''
    );
    EXECUTE format('GRANT SELECT, INSERT, UPDATE ON boards, cards, head TO %I', callers);
    EXECUTE format('GRANT SELECT, INSERT ON events, keys, policies TO %I', callers);
    EXECUTE format('GRANT SELECT, INSERT, UPDATE, DELETE ON links TO %I', callers);
    EXECUTE format('GRANT SELECT ON policies TO %I', platform);
    EXECUTE format('GRANT SELECT, UPDATE ON cards TO %I', platform);
    EXECUTE format('GRANT SELECT, INSERT ON events TO %I', platform);
    EXECUTE format('GRANT SELECT, INSERT, UPDATE ON head TO %I', platform);
END
$$;
