// SPDX-License-Identifier: Apache-2.0
// The area `comment` of the kit, held to the signed boards by its markup.
import type { ReactElement } from "react";
import { expect, test } from "vitest";

import { Button, Sent } from "../src/action/index.ts";
import { Comment, CommentBox } from "../src/comment/index.ts";
import { boards, parts, changed, press, wired } from "./helpers/page.ts";
import { drawn as markup } from "./helpers/signed.ts";

/**
 * Every comment of the signed boards is the kit's.
 *
 * Scenario: the five comments that the boards draw are drawn: a question of the agent's, which has no
 * initials and reaches no agent, two answers, and two comments that answer nothing, one of which has not
 * reached the agent.
 *
 * Expected behavior:
 * - the kit's comments and the boards' are the same, and neither has one that the other lacks.
 */
test("every comment is drawn as the signed boards draw it", () => {
  const drawn = parts([
    <Comment key="asked" head="The agent asked Tomás Reyes" at="14:05">
      Count the refunds by the day they settled, or by the day they were made?
    </Comment>,
    <Comment
      key="settled"
      initials="TR"
      head="Tomás Reyes answered"
      at="15:03"
      reached="reached the agent at 15:03"
    >
      By the day they settled
    </Comment>,
    <Comment
      key="numbers"
      initials="JH"
      head="Jun Hale answered"
      at="13:51"
      reached="reached the agent at 13:51"
    >
      They must run on with no gap. Copy the last number exactly, while billing is read-only.
    </Comment>,
    <Comment
      key="note"
      initials="TR"
      head="Tomás Reyes"
      at="13:59"
      reached="reached the agent at 13:59"
    >
      {"Keep 15's last invoice number in the pull request's note, so the undo can set it back."}
    </Comment>,
    <Comment key="sent" initials="TR" head="Tomás Reyes" at="14:20" reached="not yet reached">
      {"Rehearse it at the peak hour's write rate, not the day's average."}
    </Comment>,
  ]);

  expect(drawn).toEqual(boards("k-comment"));
});

/** Each box that the boards draw at both widths: its piece, what it says of the agent, and Send's look; and why no comment can be written, where that is so. */
const BOXES: readonly (readonly [string, string, "primary" | "quiet", string?])[] = [
  ["INS-12", "Your words reach the agent when it next works.", "quiet"],
  ["INS-12", "", "primary"],
  ["PLT-30", "Your words reach the agent when it starts.", "primary"],
  ["STO-21", "Your words reach the agent when it starts.", "quiet"],
  ["PLT-28", "Your words reach the agent when it resumes.", "primary"],
  ["PLT-28", "Your words reach the agent before it acts again.", "primary"],
  ["PLT-28", "Your words reach the agent before it acts again.", "quiet"],
  ["STO-19", "Your words reach the agent when it is cleared.", "quiet"],
  ["STO-19", "Your words reach the agent when nothing holds it.", "primary"],
  ["PLT-28", "", "primary", "Your role, member, does not hold comment."],
];

/**
 * Every box of a comment that the signed boards draw is the kit's.
 *
 * Scenario: each box is drawn at a desk's size and at a phone's, and that of the piece taken over,
 * which was signed at a desk alone, at that size.
 *
 * Expected behavior:
 * - the kit's twenty-one boxes and the boards' are the same.
 */
test("every box of a comment is drawn as the signed boards draw it", () => {
  const sizes = ["small", "regular"] as const;
  const drawn = parts([
    ...BOXES.flatMap(([piece, help, send, off]) =>
      sizes.map((size) => (
        <CommentBox
          key={piece + help + send + size}
          piece={piece}
          help={help}
          send={send}
          off={off}
          size={size}
          value=""
          onChange={changed}
          onSend={press}
        />
      )),
    ),
    <CommentBox
      key="taken over"
      piece="PLT-32"
      help="Your words reach the agent when you hand it back."
      send="primary"
      size="small"
      value=""
      onChange={changed}
      onSend={press}
    />,
  ]);

  expect(drawn).toHaveLength(21);
  expect(drawn).toEqual(boards("k-comment-box"));
});

/** Returns a box that holds some words, which are on their way where they are called something. */
function written(sending?: string): ReactElement {
  return (
    <CommentBox
      piece="INS-12"
      help=""
      send="primary"
      sending={sending}
      size="small"
      value="By the day"
      onChange={changed}
      onSend={press}
    />
  );
}

/**
 * A comment's box holds its words, and tells of a change and of Send apart.
 *
 * Scenario: a box is given words, a function for a change and another for Send.
 *
 * Expected behavior:
 * - its field holds the words and is given the first function, and its button the second.
 */
test("a comment's box tells of a change and of Send", () => {
  const box = written();

  expect([wired(box, "value"), wired(box, "onChange"), wired(box, "onClick")]).toEqual([
    ["By the day"],
    [changed],
    [press],
  ]);
});

/**
 * While its words are on their way, a comment's box has the mark of that in Send's place.
 *
 * Scenario: the same box is drawn as its words are sent, and as they are not.
 *
 * Expected behavior:
 * - the two are the same but for the button, in whose place stands the mark, and the first has no press;
 * - its field is the reader's to write in still.
 */
test("a comment on its way has its mark in the place of Send", () => {
  const sending = written("comment");
  const send = (
    <Button size="small" onPress={press}>
      Send
    </Button>
  );

  expect(markup(sending)).toBe(
    markup(written()).replace(markup(send), markup(<Sent act="comment" />)),
  );
  expect([wired(sending, "onClick"), wired(sending, "onChange")]).toEqual([[], [changed]]);
});
