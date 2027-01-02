// SPDX-License-Identifier: Apache-2.0
// What the page of a piece says of the characters that hide in its texts, before a yes is given to it: how many the
// brief holds, and the name of each in its place, by a press of the ask or, where no ask says so, from the start.
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { Body } from "../../src/pages/piece/body.tsx";
import { atWork, brief, hiding, question } from "../../src/pages/piece/invented.ts";
import type { PiecePort } from "../../src/pages/piece/port.ts";
import { CARD, comment, CREATED, PEOPLE, type Why } from "../helpers/card.ts";
import { boardAt, pageAs } from "../helpers/markup.ts";
import { framed, open, recorded, still } from "../helpers/piece.tsx";
import { pathsOf, pressesOf } from "../helpers/presses.ts";
import { read } from "../helpers/read.ts";

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

/** Returns the text of a page as it is read, with nothing between its parts. */
function textOf(page: ReturnType<typeof Body>): string {
  return renderToStaticMarkup(page).replaceAll(/<[^>]*>/gu, "");
}

/** The two states of a brief that hides something, each by its board, with what the page holds then. */
const SIGNED = [
  ["piece-46-hidden", {}],
  ["piece-48-hidden-shown", { hidden: true }],
] as const;

/**
 * A brief that hides characters is drawn, with the ask for a yes to it, as its signed boards draw it, at both widths.
 *
 * Scenario: the brief of the boards, which holds three of them, is drawn as the page is opened, and as its reader has
 * them shown.
 *
 * Expected behavior:
 * - the page has every element and every text of the board, in its order, and no other.
 */
test.for(SIGNED)("%s is drawn as its signed board draws it", ([board, held]) => {
  expect(pageAs(framed(hiding, "desk", still(held)))).toEqual(boardAt(board, 1440));
  expect(pageAs(framed(hiding, "phone", still(held)))).toEqual(boardAt(board, 390));
});

/**
 * The press of the ask names the characters in the brief, and takes the names away again.
 *
 * Scenario: the reader opens the piece, has the characters shown, and hides them again.
 *
 * Expected behavior:
 * - the page is what the boards draw of each, and as it was opened after the second press;
 * - both presses are one element, which so keeps the focus;
 * - nothing is asked of the port.
 */
test("the press of the ask names what the brief hides, and takes the names away", async () => {
  const { port, calls } = recorded(hiding);
  const page = await open(port);
  const first = page.now();

  expect(textOf(first)).toContain("The brief holds 3 characters that do not show. Show them");
  expect(textOf(first)).not.toContain("U+");

  await page.takes("Show them");
  const shown = page.now();
  await page.takes("Hide them");

  expect(textOf(shown)).toBe(
    textOf(Body({ port, width: "desk", holding: still({ hidden: true }) })),
  );
  expect(textOf(page.now())).toBe(textOf(first));
  expect(pathsOf(first, ["Show them"])).toHaveLength(1);
  expect(pathsOf(shown, ["Hide them"])).toEqual(pathsOf(first, ["Show them"]));
  expect(calls).toEqual([]);
});

/** Returns the port of the brief that waits for a yes, with these paragraphs. */
function briefed(opens: string, ...rest: readonly string[]): PiecePort {
  return { ...brief, piece: { ...brief.piece, brief: { opens, rest } } };
}

/**
 * The ask counts the characters of the whole brief, and says one in the singular.
 *
 * Scenario: a brief hides one character; and one hides three, one in each of its three paragraphs.
 *
 * Expected behavior:
 * - the first ask says that the brief holds 1 character that does not show, and its press shows or hides it;
 * - the second says 3, while no paragraph names any, and once they are shown each names its own.
 */
test("the ask counts what the whole brief hides, and one in the singular", () => {
  const one = briefed("Move\u200B it.");
  const three = briefed("Move\u200B it.", "Undo\u2066 it.", "Keep\u{E0041} it.");
  const [shut, shown] = [still(), still({ hidden: true })];

  expect(textOf(framed(one, "phone", shut))).toContain(
    "The brief holds 1 character that does not show. Show it",
  );
  expect(textOf(framed(one, "phone", shown))).toContain("does not show. Hide it");
  const unnamed = textOf(framed(three, "phone", shut));
  expect(unnamed).toContain("The brief holds 3 characters that do not show. Show them");
  expect(unnamed).toContain("Move it.Undo it.Keep it.");
  expect(textOf(framed(three, "phone", shown))).toContain(
    "MoveU+200B it.UndoU+2066 it.KeepU+E0041 it.",
  );
});

/** What the server says of a card that waits for a yes to its brief, and of one that was let go on with none. */
const AWAITS: Why = { code: "awaits_yes", says: "The card waits for a yes to its brief." };
const NONE: Why = { code: "no_yes", says: "The card was let go on with no yes to its brief." };

/** A card whose brief opens and ends with a byte-order mark, and holds a third on a line by itself. */
const MARKED: typeof CARD = {
  ...CARD,
  comments: [
    comment("m-brief", PEOPLE.agent, "\uFEFFMove the writes.\n\nKeep\n\uFEFF\nthe number.\uFEFF\n"),
  ],
};

/**
 * Where a yes stands in the head, no ask says what the brief hides, so the brief names it from the start.
 *
 * Scenario: a card with no open ask waits for a yes to its brief, or was let go on with none, and the server tells of
 * it. Its brief hides three byte-order marks, which JavaScript takes for white space. The page is drawn at both
 * widths as it is opened, with its menu open, which on a phone holds the yes.
 *
 * Expected behavior:
 * - the page has Accept, and the brief names the three in their places;
 * - it says no line of them, and no press takes the names away.
 */
test.for([
  ["that waits for one", { ...MARKED, role: "waiting_for_yes" }, AWAITS],
  ["that was let go on with none", { ...MARKED, role: "working" }, NONE],
] as const)("a yes in the head, of a piece %s, is beside a named brief", async ([, card, why]) => {
  const { port } = await read(card, [CREATED], { why });
  for (const width of ["desk", "phone"] as const) {
    const page = Body({ port, width, holding: still({ menu: true }) });
    const presses = pressesOf(page);

    expect(presses).toContain("Accept");
    expect(textOf(page)).toContain("U+FEFFMove the writes.Keep\nU+FEFF\nthe number.U+FEFF");
    expect(textOf(page)).not.toContain("The brief holds");
    expect(presses.filter((word) => /^(?:Show|Hide) /u.test(word))).toEqual([]);
  }
});

/**
 * A title, and the words of an ask, name what they hide from the start.
 *
 * Scenario: a piece whose title hides a character asks a question that hides one; and another asks for a yes to its
 * brief, for a reason that hides one.
 *
 * Expected behavior:
 * - each is named in its place, in the quiet ink of the boards;
 * - the page has no press that it has not where nothing hides.
 */
test("a title and the words of an ask name what they hide, with no press", () => {
  const put = { ask: "k-1", asked: "2026-12-10T14:05:00Z" };
  const why = { kind: "brief", ...put, why: "Small\u2060 and safe." } as const;
  const asked = { kind: "question", ...put, question: "By\u202E day?", options: [] } as const;
  const title = "Count\u200B the refunds";
  const asks = { ...question, piece: { ...question.piece, title, asks: asked } };
  const wants = { ...brief, piece: { ...brief.piece, title, asks: why } };
  const [asking, wanting] = [asks, wants].map((port) => framed(port, "desk"));

  for (const page of [asking, wanting]) {
    expect(renderToStaticMarkup(page)).toContain(
      'Count<span class="k-mono-s note">U+200B</span> the refunds</h1>',
    );
  }
  expect(renderToStaticMarkup(asking)).toContain(
    'By<span class="k-mono-s note">U+202E</span> day?</p>',
  );
  expect(renderToStaticMarkup(wanting)).toContain(
    'Small<span class="k-mono-s note">U+2060</span> and safe.</p>',
  );
  expect(pressesOf(Body({ port: wants, width: "desk", holding: still() }))).toEqual(
    pressesOf(Body({ port: brief, width: "desk", holding: still() })),
  );
});

/**
 * A brief that no yes is given to is drawn as it was written.
 *
 * Scenario: an agent is at work on a piece whose brief hides a character, and the reader unfolds the brief.
 *
 * Expected behavior:
 * - the brief stands with that character in it, and nothing is said of it.
 */
test("a brief that no yes is given to is drawn as it was written", () => {
  const port = { ...atWork, piece: { ...atWork.piece, brief: hiding.piece.brief } };
  const words = textOf(framed(port, "desk", still({ brief: true })));

  expect(words).toContain("keeps its light theme. \u200B\u2060\u200B Done when");
  expect(words).not.toContain("The brief holds");
});
