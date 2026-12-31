-- SPDX-License-Identifier: Apache-2.0
-- The two lines of a member's binding to an identity are named by the words that access has
-- for them, a member bound and a member unbound. The condition of the policy that names the
-- callers' kinds is written again whole, with these two in the place of the two words that
-- the migration of their kinds gave it. No line of either older word is there to be renamed:
-- no program that writes one was ever released.
ALTER POLICY the_callers_kinds ON events WITH CHECK (kind = ANY (ARRAY[
    'card.created', 'card.edited', 'card.moved', 'card.accepted', 'card.declined',
    'card.closed', 'card.reopened', 'card.split', 'card.taken', 'card.handed_back',
    'card.assigned', 'card.owner_set', 'comment.added', 'comment.edited',
    'comment.withdrawn', 'note.added', 'tag.added', 'tag.removed', 'link.added',
    'link.removed', 'file.attached', 'ask.put', 'ask.shown', 'ask.answered',
    'ask.withdrawn', 'check.set', 'check.waived', 'grant.given', 'grant.revoked',
    'policy.changed', 'identity.bound', 'identity.unbound']));
