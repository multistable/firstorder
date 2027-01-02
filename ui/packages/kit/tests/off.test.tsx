// SPDX-License-Identifier: Apache-2.0
// An act that its reader may not take: off, in its place, with the reason beneath it (DS-KIT-002). The signed
// boards draw the answers of an ask so, the acts of a head, those of a menu, which takes the same part, and a
// comment's box, which says the reason in the place of its help. And the two parts that no board draws as what
// cannot be sent, since the server is out of reach: an act of a menu, and the Send of a comment (DS-COND-001).
import type { ReactElement } from "react";
import { expect, test, vi } from "vitest";

import { ActLine, Button, MenuAct, Off } from "../src/action/index.ts";
import { CommentBox } from "../src/comment/index.ts";
import { boards, changed, onPage, parts, press, pressed, wired } from "./helpers/page.ts";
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
 * Scenario: the two acts of a head that are off for one reason are drawn across, with More after them.
 *
 * Expected behavior:
 * - it is what a signed board draws: the three in a row of their own, which stays one line, over the reason of the
 *   two, which asks for no room of its own.
 */
test("acts that are off in one line have a row of their own", () => {
  const head = (
    <Off why="Your role, member, does not hold pause or take over." across>
      {["Pause", "Take over"].map((word) => (
        <Button key={word} look="quiet" size="small" off onPress={press}>
          {word}
        </Button>
      ))}
      <Button look="quiet" size="small" menu="shut" onPress={press}>
        More
      </Button>
    </Off>
  );

  expect(boards("k-off")).toEqual(expect.arrayContaining(parts([head])));
});

/**
 * The acts of a head stand in one line, and each stays in its element while they are off for a time.
 *
 * Scenario: a head's two acts are drawn with More after them: as they can be taken, and with what keeps them waiting.
 *
 * Expected behavior:
 * - the first is what a signed board draws;
 * - the second is the first but for the class and the style of the one element that holds the three, and the reason,
 *   which comes after them in it.
 */
test("the acts of a head stay in their element while they are off for a time", () => {
  const why = "Another act is on its way.";
  const [ready, meanwhile] = [undefined, why].map((one) => (
    <ActLine key={String(one)} many={3} why={one}>
      {["Pause", "Take over"].map((word) => (
        <Button key={word} look="quiet" size="small" onPress={press}>
          {word}
        </Button>
      ))}
      <Button look="quiet" size="small" menu="shut" onPress={press}>
        More
      </Button>
    </ActLine>
  ));
  const columns = "grid-template-columns:repeat(3, max-content)";
  const over = `flex:none;display:grid;${columns};gap:var(--space-8) var(--space-12)`;
  const reason = `<span class="k-off-why" style="grid-column:1 / -1;contain:inline-size">${why}</span>`;

  expect(boards("row")).toEqual(expect.arrayContaining(parts([ready])));
  expect(drawn(meanwhile)).toBe(
    drawn(ready)
      .replace('class="row" style="flex:none;flex-wrap:nowrap"', `class="k-off" style="${over}"`)
      .replace("</button></div>", `</button>${reason}</div>`),
  );
});

/**
 * An act of a menu that its reader may not take stays in the menu, off, and says why.
 *
 * Scenario: an act of a menu is drawn off, and as it can be taken; then the first is pressed.
 *
 * Expected behavior:
 * - the two are the same but that the first is said to be off, and holds the reason beneath its word, with room
 *   round the two;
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
      .replace(
        'role="menuitem"',
        'role="menuitem" aria-disabled="true" style="padding-block:var(--space-8)"',
      )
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
 * - the first is the second but that its field is off, and its Send, quiet and in its own place, that the field
 *   has the look of a button that is off, and that the reason stands where the second says when its words arrive;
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
  const look =
    "color:var(--ink-muted);background:transparent;border:var(--line-regular) dashed var(--frame)";

  expect(drawn(closed)).toBe(
    drawn(open)
      .replace(name, `${name} disabled="" style="${look}"`)
      .replace(help, WHY)
      .replace(String(send), String(sendOff)),
  );
  expect(wired(closed, "onClick")).toEqual([undefined]);
});

/** Returns an act of a menu, while the server is out of reach or not, and off for a reason where one is given. */
function inMenu(out: boolean, off?: string): ReactElement {
  return (
    <MenuAct at={1} out={out} off={off} onPress={press}>
      Take over
    </MenuAct>
  );
}

/**
 * An act of a menu that cannot be sent is hatched as a button is, and stays in the menu.
 *
 * Scenario: an act of a menu is drawn while the server is out of reach, and while it is not; then the first is
 * pressed. One is drawn that its reader may not take besides.
 *
 * Expected behavior:
 * - the two are the same but that the first is said to be off, and that its word stands in the box that is hatched,
 *   as that of a button does, with room round it;
 * - the press goes nowhere, and the page is not told of it;
 * - the one that its reader may not take says why, and is not hatched, as a button is not.
 */
test("an act of a menu that is out of reach is hatched, and takes no press", () => {
  const word = '<span class="k-text-s">Take over</span>';
  const preventDefault = vi.fn<() => void>();
  const told = pressed(inMenu(true), "onClick", { preventDefault });

  expect(drawn(inMenu(true))).toBe(
    drawn(inMenu(false))
      .replace(
        'role="menuitem"',
        'role="menuitem" aria-disabled="true" style="padding-block:var(--space-8)"',
      )
      .replace(word, `<span class="k-out">${word}</span>`),
  );
  expect(told).toEqual([false]);
  expect(preventDefault).toHaveBeenCalledTimes(1);
  expect(drawn(inMenu(true, WHY))).toBe(drawn(inMenu(false, WHY)));
});

/**
 * While the server is out of reach a comment is written and not sent.
 *
 * Scenario: a comment's box is drawn while the server is out of reach, and while it is not.
 *
 * Expected behavior:
 * - the two are the same but for Send, which is the button that is out of reach, as the signed boards draw an answer;
 * - its field can be written in, and its Send takes no press.
 */
test("a comment out of reach is written, and its Send is hatched", () => {
  const [away, ready] = [true, false].map((out) => (
    <CommentBox
      key={String(out)}
      piece="INS-12"
      help="Your words reach the agent when it starts."
      send="primary"
      out={out}
      size="small"
      value=""
      onChange={changed}
      onSend={press}
    />
  ));
  const [sendOut, send] = [true, false].map((out) =>
    drawn(
      <Button size="small" out={out} onPress={press}>
        Send
      </Button>,
    ),
  );

  expect(drawn(away)).toBe(drawn(ready).replace(String(send), String(sendOut)));
  expect(wired(away, "onChange")).toEqual([changed]);
  expect(wired(away, "onClick")).toEqual([undefined]);
});
