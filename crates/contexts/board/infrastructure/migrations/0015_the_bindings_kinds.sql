-- SPDX-License-Identifier: Apache-2.0
-- The callers' database role keeps the two lines of a member's binding to an identity too, a
-- member bound and a member unbound: a member first signs in, and is unbound, in a unit of
-- that role's. A restrictive policy only narrows, so the condition of the one that names the
-- kinds is written again whole, with these two.
ALTER POLICY the_callers_kinds ON events WITH CHECK (kind = ANY (ARRAY[
    'card.created', 'card.edited', 'card.moved', 'card.accepted', 'card.declined',
    'card.closed', 'card.reopened', 'card.split', 'card.taken', 'card.handed_back',
    'card.assigned', 'card.owner_set', 'comment.added', 'comment.edited',
    'comment.withdrawn', 'note.added', 'tag.added', 'tag.removed', 'link.added',
    'link.removed', 'file.attached', 'ask.put', 'ask.shown', 'ask.answered',
    'ask.withdrawn', 'check.set', 'check.waived', 'grant.given', 'grant.revoked',
    'policy.changed', 'identity.linked', 'identity.unlinked']));
