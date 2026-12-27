---
covers:
  - ui/design-system/components/additions.css
---

# A comment, and held words

Holds how a comment on a piece or a plan is drawn, an agent's held words, and a planner's summary. An addition of this product's, by kinegraph's rule for additions; drawn on the board `13-comments`.

### DS-COMMENT-001 A comment says who, when, its words, and whether it reached its agent

A comment (`k-comment`) shows who wrote it, their instant and its words. Under its words it says, quiet and with no mark, "not yet reached" until its agent reads it, then when it did, "reached the agent at 13:59" (`k-comment-reaches`); it stays in its stream. The comment box is docked under the stream and says where its words go: "Your words reach the agent before it acts again", "Your words reach the planner before its next revision" (`k-comment-box`); on a closed piece, which no agent reads, it says nothing and its Send is filled. A comment is never said to be held: held is DS-COMMENT-003's.
**Why:** words for an agent wait for its next step; a person who wrote them sees that they have not arrived yet.
**Held by:** a reader.

### DS-COMMENT-002 A planner's summary is marked as one

A planner's summary is a comment of its own, on no panel: its writer is "The planner", with its mark, a letter on ink; under its words the press "worked 35 min" opens what it worked beneath, its notes and their calls as a piece's trace draws them (DS-TRACE-001).
**Why:** a summary that an agent wrote is never read as a person's words.
**Held by:** the test "the committed boards hold the rules that a reader held" in `ui/tools/tests/canvas.test.ts`, that no agent's mark stands alone; the rest, a reader.

### DS-COMMENT-003 An agent's held words wait for a member to pass them on

An agent's words that the board holds, on a piece that someone outside the organisation reads or after its session reached confidential data, stand as a comment private to the piece's engineers (`k-comment--held`): its agent's mark under its engineer, the amber diamond and "held for PB", whom they were meant for, why they are held, then Pass on, in amber, and Edit, then pass on (`k-comment-acts`). Passing on cannot be undone, so it previews, then confirms (DS-KIT-006); the passed words are the member's own comment, which names the held one. Held words are also an item of each engineer's Needs you.
**Why:** nothing an agent writes is refused or lost; a person decides what leaves, and is asked where they look.
**Held by:** a reader, until the scenario `held-words-pass-on` in the product.
