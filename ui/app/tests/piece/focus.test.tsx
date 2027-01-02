// SPDX-License-Identifier: Apache-2.0
// What takes the focus on a piece's page: what a press of its reader's opened, or the ask that its address names,
// and each of them once. What React gives an element as it comes is given here by hand, and each time the page is
// drawn every element of it has just come: the page as the built app draws it is held in a browser too.
import { afterEach, expect, test, vi } from "vitest";

import { opening } from "../../src/pages/piece/drawn.ts";
import { answered, paused, question } from "../../src/pages/piece/invented.ts";
import type { Piece, PiecePort } from "../../src/pages/piece/port.ts";
import { does } from "../helpers/hook.ts";
import { open } from "../helpers/piece.tsx";
import { press, takenIn } from "../helpers/presses.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** Returns the port of a piece with other facts in the place of its own. */
function having(port: PiecePort, facts: Partial<Piece>): PiecePort {
  return { ...port, piece: { ...port.piece, ...facts } };
}

/** Returns the port of a piece whose brief has three paragraphs, the second of which is given. */
function briefed(second: string): PiecePort {
  return having(paused, {
    brief: { opens: "Move the writes.", rest: [second, "Write the undo."] },
  });
}

/** The line that came before those of the board, and the piece that has it, with a line more than a desk draws at first. */
const FIRST = { kind: "note", at: "2026-12-10T13:52:00Z", says: "Reading the report" } as const;
const longer = having(answered, {
  activity: [FIRST, ...answered.piece.activity],
  earlier: false,
});

/** What happened to it last, which the page is given as it is read again. */
const LAST = { kind: "note", at: "2026-12-10T15:14:00Z", says: "Ending the report" } as const;

/** What a press brings onto the page: the press, the port that the page has as it is taken, the one that it is given next, and the words that take the focus. */
const BROUGHT = [
  [
    "the rest of a brief",
    "more",
    briefed("Keep the last number."),
    briefed("Keep the last number, exactly."),
    "Keep the last number.",
  ],
  [
    "the earlier lines",
    "earlier",
    longer,
    having(longer, { activity: [...longer.piece.activity, LAST] }),
    FIRST.says,
  ],
] as const;

/**
 * What a press brings onto the page takes the focus once, and never because the page was read again.
 *
 * Scenario: a brief of three paragraphs is unfolded, and then somebody writes its second paragraph anew; and the
 * lines are brought in that a desk leaves out at first, and then something more happens. Each time the page is
 * given the port of the next reading.
 *
 * Expected behavior:
 * - as the page opens nothing takes the focus;
 * - as the press is taken the second paragraph takes it, or the first of the lines;
 * - with the next port nothing does, so that the focus stands where its reader has it by then.
 */
test.for(BROUGHT)("%s takes the focus once", async ([, word, port, next, words]) => {
  const { now, give } = await open(port);
  const taken = [takenIn(now())];
  await does(() => {
    press(now(), word);
  });
  taken.push(takenIn(now()));
  await give(next);
  taken.push(takenIn(now()));

  expect(taken.map((all) => all.map((one) => one.startsWith(words)))).toEqual([[], [true], []]);
});

/**
 * The ask that an address names takes the focus as the page is opened at it, and never again.
 *
 * Scenario: a page is opened at a question, and is given its next port, with the question still; and a page whose
 * address names no ask that waits is drawn with the same question.
 *
 * Expected behavior:
 * - the words of the first take the focus once, with the first port;
 * - those of the second do not.
 */
test("the ask that an address names takes the focus once", async () => {
  const words = "Count the refunds by the day they settled, or by the day they were made?";
  const named = having(question, { opened: question.piece.asks });
  const { now, give } = await open(named, opening());
  const taken = [takenIn(now())];
  await give({ ...named });
  taken.push(takenIn(now()));
  const ever = await open(question, opening());
  taken.push(takenIn(ever.now()));

  expect(taken.map((all) => all.map((one) => one.endsWith(words)))).toEqual([[true], [], []]);
});
