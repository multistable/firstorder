-- SPDX-License-Identifier: Apache-2.0
-- An investigation answers a build's question by a command of the board's own, so the
-- callers' database role keeps its line, `handover.given`, in the unit that keeps the
-- comment which holds the answer. The condition of the policy that names the callers' kinds
-- is written again whole, with this one added.
ALTER POLICY the_callers_kinds ON events WITH CHECK (kind = ANY (ARRAY[
    'card.created', 'card.edited', 'card.moved', 'card.accepted', 'card.declined',
    'card.closed', 'card.reopened', 'card.split', 'card.taken', 'card.handed_back',
    'card.assigned', 'card.owner_set', 'comment.added', 'comment.edited',
    'comment.withdrawn', 'note.added', 'tag.added', 'tag.removed', 'link.added',
    'link.removed', 'file.attached', 'ask.put', 'ask.shown', 'ask.answered',
    'ask.withdrawn', 'check.set', 'check.waived', 'proof.given', 'consult.asked',
    'handover.given', 'grant.given', 'grant.revoked', 'policy.changed', 'identity.bound',
    'identity.unbound', 'token.ended', 'org.paused', 'org.resumed']));
