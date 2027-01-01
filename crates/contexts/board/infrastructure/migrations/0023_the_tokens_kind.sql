-- SPDX-License-Identifier: Apache-2.0
-- A token is ended before its time by whoever asks the front for it, so the callers'
-- database role keeps the line of its end, `token.ended`. The condition of the policy that
-- names the callers' kinds is written again whole, with this one added.
ALTER POLICY the_callers_kinds ON events WITH CHECK (kind = ANY (ARRAY[
    'card.created', 'card.edited', 'card.moved', 'card.accepted', 'card.declined',
    'card.closed', 'card.reopened', 'card.split', 'card.taken', 'card.handed_back',
    'card.assigned', 'card.owner_set', 'comment.added', 'comment.edited',
    'comment.withdrawn', 'note.added', 'tag.added', 'tag.removed', 'link.added',
    'link.removed', 'file.attached', 'ask.put', 'ask.shown', 'ask.answered',
    'ask.withdrawn', 'check.set', 'check.waived', 'proof.given', 'grant.given',
    'grant.revoked', 'policy.changed', 'identity.bound', 'identity.unbound',
    'token.ended']));
