// SPDX-License-Identifier: Apache-2.0
// An act that its reader may not take: off, in its place, with the reason beneath it (DS-KIT-002). A signed
// board draws two buttons so. None draws an act of a menu, which takes the same part, nor a comment's box,
// which says the reason in the place of its help.
import { expect, test, vi } from "vitest";

import { Button, MenuAct, Off } from "../src/action/index.ts";
import { CommentBox } from "../src/comment/index.ts";
import { changed, onPage, parts, press, pressed, wired } from "./helpers/page.ts";
import { drawn, signed } from "./helpers/signed.ts";

/** Why none of these acts can be taken. */
const WHY = "Your role, member, does not hold comment.";

/**
 * Acts that their reader may not take are drawn as the signed boards draw them, with one reason for them all.
 *
 * Scenario: two answers that are for another person alone are drawn, small as at a desk and regular as on a
 * phone, the first of them amber where its reader may give it. One is out of reach of the server besides.
 *
 * Expected behavior:
 * - the kit's and the boards' are the same: both answers quiet and off, and the reason once beneath them;
 * - none is hatched, and the page is told of no press.
 */
test("acts that are off are drawn as the signed boards draw them, and take no press", () => {
  const off = (["small", "regular"] as const).map((size) => (
    <Off key={size} why="Only Jo Tan answers it.">
      <Button look="person" size={size} off onPress={press}>
        Sign off
      </Button>
      <Button look="quiet" size={size} off out onPress={press}>
        Ask for changes
      </Button>
    </Off>
  ));
  const board = signed("k-off", "additions")
    .map(({ markup }) => markup)
    .filter((markup) => markup.includes("Only Jo Tan answers it."));

  expect(parts(off)).toEqual(onPage(board));
  expect(new Set(wired(off, "onClick"))).toEqual(new Set([undefined]));
});

/**
 * Acts that stand in one line stay in it where they are off.
 *
 * Scenario: two acts that are off for one reason are drawn across, and as the boards draw two.
 *
 * Expected behavior:
 * - the two are the same but that the acts stand in a row of their own, over the reason of them both.
 */
test("acts that are off in one line have a row of their own", () => {
  const acts = ["Pause", "Take over"].map((word) => (
    <Button key={word} look="quiet" size="small" off onPress={press}>
      {word}
    </Button>
  ));
  const buttons = drawn(acts);

  expect(
    drawn(
      <Off why={WHY} across>
        {acts}
      </Off>,
    ),
  ).toBe(
    drawn(<Off why={WHY}>{acts}</Off>).replace(buttons, `<span class="row">${buttons}</span>`),
  );
});

/**
 * An act of a menu that its reader may not take stays in the menu, off, and says why.
 *
 * Scenario: an act of a menu is drawn off, and as it can be taken; then the first is pressed.
 *
 * Expected behavior:
 * - the two are the same but that the first is said to be off, and holds the reason beneath its word;
 * - the press goes nowhere, not even to the address of the link, and the page is not told of it.
 */
test("an act of a menu that is off says why, and takes no press", () => {
  const off = (
    <MenuAct at={1} off={WHY} onPress={press}>
      Take over
    </MenuAct>
  );
  const on = (
    <MenuAct at={1} onPress={press}>
      Take over
    </MenuAct>
  );
  const word = '<span class="k-text-s">Take over</span>';
  const preventDefault = vi.fn<() => void>();
  const told = pressed(off, "onClick", { preventDefault });

  expect(drawn(off)).toBe(
    drawn(on)
      .replace('role="menuitem"', 'role="menuitem" aria-disabled="true"')
      .replace(word, `<span class="k-off">${word}<span class="k-off-why">${WHY}</span></span>`),
  );
  expect(told).toEqual([false]);
  expect(preventDefault).toHaveBeenCalledTimes(1);
});

/**
 * Whoever may not comment is not asked to write: the field is off as Send is, and the box says why.
 *
 * Scenario: a comment's box is drawn for a reader who may not comment, and for one who may, whose Send is the
 * page's filled button.
 *
 * Expected behavior:
 * - the first is the second but that its field is off, and its Send, quiet and in its own place, and that the
 *   reason stands where the second says when its words arrive;
 * - its Send takes no press.
 */
test("a comment that its reader may not write has its field off, and says why", () => {
  const help = "Your words reach the agent when it starts.";
  const [closed, open] = [WHY, undefined].map((off) => (
    <CommentBox
      key={String(off)}
      piece="INS-12"
      help={help}
      send="primary"
      off={off}
      size="small"
      value=""
      onChange={changed}
      onSend={press}
    />
  ));
  const [sendOff, send] = [true, false].map((off) =>
    drawn(
      <Button size="small" off={off} onPress={press}>
        Send
      </Button>,
    ),
  );
  const name = 'aria-label="Comment on INS-12"';

  expect(drawn(closed)).toBe(
    drawn(open)
      .replace(name, `${name} disabled=""`)
      .replace(help, WHY)
      .replace(String(send), String(sendOff)),
  );
  expect(wired(closed, "onClick")).toEqual([undefined]);
});
