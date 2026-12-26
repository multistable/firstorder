-- SPDX-License-Identifier: Apache-2.0
-- The callers' database role keeps a grant's two lines too, beside the kinds of the
-- board's own commands. A restrictive policy only narrows, so a second one could let
-- nothing more through: the condition of the first is written again whole, with the two.
ALTER POLICY the_callers_kinds ON events WITH CHECK (kind = ANY (ARRAY[
    'card.created', 'card.edited', 'card.moved', 'card.accepted', 'card.declined',
    'card.closed', 'card.reopened', 'card.split', 'card.taken', 'card.handed_back',
    'card.assigned', 'comment.added', 'comment.edited', 'comment.withdrawn', 'note.added',
    'tag.added', 'tag.removed', 'link.added', 'link.removed', 'file.attached', 'ask.put',
    'ask.shown', 'ask.answered', 'ask.withdrawn', 'check.set', 'check.waived',
    'grant.given', 'grant.revoked']));
