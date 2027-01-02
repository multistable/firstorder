// SPDX-License-Identifier: Apache-2.0
// What takes the focus on a piece's page: what a press of its reader's opened, the ask that its address names, or what
// stands next once they answered one, and each of them once; and that a press keeps the focus while what stands beside
// it comes to be off. What React gives an element as it comes is given here by hand, and each time the page is drawn
// every element of it has just come: the page as the built app draws it is held in a browser too.
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { Body } from "../../src/pages/piece/body.tsx";
import { opening } from "../../src/pages/piece/drawn.ts";
import { answered, brief, paused, question, waiting } from "../../src/pages/piece/invented.ts";
import type { Piece, PiecePort } from "../../src/pages/piece/port.ts";
import { does } from "../helpers/hook.ts";
import { LATE, open, still, without } from "../helpers/piece.tsx";
import { pathsOf, takenIn } from "../helpers/presses.ts";

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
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
  const { now, give, takes } = await open(port);
  const taken = [takenIn(now())];
  await takes(word);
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
  const named = having(question, { opened: question.piece.asks });
  const { now, give } = await open(named, opening());
  const taken = [takenIn(now())];
  await give({ ...named });
  taken.push(takenIn(now()));
  const ever = await open(question, opening());
  taken.push(takenIn(ever.now()));

  expect(taken.map((all) => all.map((one) => one.endsWith(ASKS)))).toEqual([[true], [], []]);
});

/** What the page of the question says that the agent asks. */
const ASKS = "Count the refunds by the day they settled, or by the day they were made?";

/** Refuses an answer, since the piece moved on. */
function late(): Promise<typeof LATE> {
  return Promise.resolve(LATE);
}

/**
 * The words of an ask that its reader has read again take the focus as they come back, once.
 *
 * Scenario: an answer is refused, since the piece moved on. The press that stands in the answers' place, and that had
 * the focus then, is taken, and the page is given its next port, with the question still.
 *
 * Expected behavior:
 * - while the refusal stands in the place of the question nothing takes the focus;
 * - as the press is taken the question takes it, since the press is gone;
 * - with the next port nothing does.
 */
test("an ask that is read again takes the focus once", async () => {
  const acts = { ...question.acts, answer: late };
  const port = { ...question, acts, readAgain: vi.fn<() => void>() };
  const { now, give, takes } = await open(port);
  await takes("By the day they settled");
  const taken = [takenIn(now())];
  await takes("Read it again");
  taken.push(takenIn(now()));
  await give({ ...port });
  taken.push(takenIn(now()));

  expect(taken.map((all) => all.map((one) => one.endsWith(ASKS)))).toEqual([[], [true], []]);
});

/** How the page of the brief ends its reason to say yes to it. */
const WHY = "already carry a dark theme.";

/** An answer that takes its ask away: its act and its press, the port that has it, the port that stands once it is written, and the words that are next there. */
const LEAVES = [
  ["an answer, and then the next ask", "answer", "By the day they settled", question, brief, WHY],
  [
    "a wish for changes, and then the next ask",
    "askForChanges",
    "Ask for changes",
    brief,
    question,
    ASKS,
  ],
  ["a yes, and then where the piece stands", "accept", "Accept", brief, waiting, "Waiting"],
] as const;

/**
 * What stands next once an answer took its ask away takes the focus, once.
 *
 * Scenario: the reader answers a question, wishes for changes to a brief, or accepts one. While that is on its way the
 * page is given the port that has what it wrote, in which that ask is gone, and another has come, or none. Then the act
 * is done, and the page is read once more.
 *
 * Expected behavior:
 * - until the act is done nothing takes the focus;
 * - then the words of the next ask do, or where nothing is asked those that say where the piece stands;
 * - with the next port nothing does.
 */
test.for(LEAVES)("%s takes the focus", async ([, act, word, port, next, words]) => {
  const { promise, resolve } = Promise.withResolvers<"done">();
  const { now, give, takes } = await open({
    ...port,
    acts: { ...port.acts, [act]: () => promise },
  });
  await takes(word);
  await give(next);
  const taken = [takenIn(now())];
  await does(() => {
    resolve("done");
  });
  taken.push(takenIn(now()));
  await give({ ...next });
  taken.push(takenIn(now()));

  expect(taken.map((all) => all.map((one) => one.endsWith(words)))).toEqual([[], [true], []]);
});

/**
 * Accept in the head, and the press that reads the page again once that yes was refused, are one element, so that the
 * focus stands on it.
 *
 * Scenario: the piece that waits to start has none to ask for its yes, and takes one; it is drawn at a desk, and then as
 * that yes was refused, since the piece moved on.
 *
 * Expected behavior:
 * - the second press stands where the first did, and the first is gone.
 */
test("Accept in the head keeps its element as it was refused", () => {
  const acts = { accept: vi.fn<() => Promise<"done">>(), ...waiting.acts };
  const port = { ...waiting, acts, readAgain: vi.fn<() => void>() };
  const refusal = { at: "head", act: "accept", refused: LATE } as const;
  const words = ["Accept", "Read it again"];
  const [before, then] = [{}, { refusal }].map((last) =>
    pathsOf(Body({ port, width: "desk", holding: still({}, last) }), words),
  );

  expect(before).toHaveLength(1);
  expect(then).toEqual(before);
});

/** An act of the second step of Close, and one of the head, as each is on its way. */
const CLOSES = { at: "closing", act: "close", of: undefined } as const;
const PAUSES = { at: "head", act: "pause", of: undefined } as const;

/** What stands in the head while the piece is closed from the second step: who reads it, at which width, and each press that the head draws the whole time. */
const HEADS = [
  ["at a desk", waiting, "desk", ["Pause", "Take over", "More"]],
  [
    "at a desk, for whoever may not pause",
    without(waiting, "pause"),
    "desk",
    ["Take over", "More"],
  ],
  ["on a phone", waiting, "phone", ["More"]],
] as const;

/**
 * Each press of the head is one element for as long as the head draws it, so that it keeps the focus, and can be given
 * it back.
 *
 * Scenario: the second step of Close is open, whose press was More, and the piece is closed from it: the page is drawn
 * before, while that is on its way, and once it has ended.
 *
 * Expected behavior:
 * - each press of the head stands the second time where it stands the first and the third, though the acts are off then
 *   and say why.
 */
test.for(HEADS)("a press of the head is one element while an act goes out, %s", ([, ...given]) => {
  const [port, width, presses] = given;
  const held = { closing: true };
  const [before, meanwhile] = [{}, { sending: CLOSES }].map((last) =>
    pathsOf(Body({ port, width, holding: still(held, last) }), presses),
  );

  expect(before).toHaveLength(presses.length);
  expect(meanwhile).toEqual(before);
});

/** A press that can be taken, beside one that comes to be off: how the page is drawn before, and then. */
const BESIDE = [
  ["Cancel", "another act is on its way", [waiting, {}], [waiting, { sending: PAUSES }]],
  ["Cancel", "the reader may not close", [waiting, {}], [without(waiting, "close"), {}]],
  ["Ask for changes", "the reader may not accept", [brief, {}], [without(brief, "accept"), {}]],
] as const;

/**
 * A press that can be taken is one element, whichever of those beside it comes to be off.
 *
 * Scenario: a press is drawn beside one that can be taken, and then as that one is off: Cancel in the second step of
 * Close while the piece is paused from the head, and as a reading says that its reader may not close it; and the wish
 * for changes, as its reader may not accept.
 *
 * Expected behavior:
 * - it stands the second time where it stands the first.
 */
test.for(BESIDE)("%s is one element as %s", ([word, , ...drawings]) => {
  const [before, then] = drawings.map(([port, last]) =>
    pathsOf(Body({ port, width: "desk", holding: still({ closing: true }, last) }), [word]),
  );

  expect(before).toHaveLength(1);
  expect(then).toEqual(before);
});
