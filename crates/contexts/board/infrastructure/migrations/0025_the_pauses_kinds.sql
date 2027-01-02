-- SPDX-License-Identifier: Apache-2.0
-- The callers' database role keeps the two lines of an organisation's pause too: a person
-- pauses an organisation and resumes it, and the front, which runs as that role, keeps the
-- line in the unit that keeps the pause. The condition of the policy that names the callers'
-- kinds is written again whole, with these two.
ALTER POLICY the_callers_kinds ON events WITH CHECK (kind = ANY (ARRAY[
    'card.created', 'card.edited', 'card.moved', 'card.accepted', 'card.declined',
    'card.closed', 'card.reopened', 'card.split', 'card.taken', 'card.handed_back',
    'card.assigned', 'card.owner_set', 'comment.added', 'comment.edited',
    'comment.withdrawn', 'note.added', 'tag.added', 'tag.removed', 'link.added',
    'link.removed', 'file.attached', 'ask.put', 'ask.shown', 'ask.answered',
    'ask.withdrawn', 'check.set', 'check.waived', 'proof.given', 'consult.asked',
    'grant.given', 'grant.revoked', 'policy.changed', 'identity.bound',
    'identity.unbound', 'token.ended', 'org.paused', 'org.resumed']));
