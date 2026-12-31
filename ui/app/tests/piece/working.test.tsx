// SPDX-License-Identifier: Apache-2.0
// What a piece's page says of an agent at work, however its turn stands: most of these ways are drawn by no
// signed board yet, so this holds the page's own sentences.
import { expect, test } from "vitest";

import { Body } from "../../src/pages/piece/body.tsx";
import { type ActPlace, AT_FIRST, type Held } from "../../src/pages/piece/drawn.ts";
import { atWork } from "../../src/pages/piece/invented.ts";
import type { Entry, PiecePort, Turn } from "../../src/pages/piece/port.ts";
import { withNow } from "../../src/pages/piece/working/now.ts";
import { partsAs } from "../helpers/markup.ts";
import { told } from "../helpers/page.tsx";
import { framed, recorded } from "../helpers/piece.tsx";
import { press } from "../helpers/presses.ts";

/** What the agent does, and since when. */
const DOES = { says: "Rehearsing the lock plan on staging", since: "2026-12-10T14:02:00Z" };

/** Returns how a piece stands whose agent's turn stands so. */
function working(
  turn: Turn,
): Extract<PiecePort["piece"]["standing"], { readonly kind: "working" }> {
  return { kind: "working", turn, checklist: undefined };
}

/** Returns an instant of the boards' day, at 14 o'clock and the minutes and seconds given. */
function at(minutes: string): string {
  return `2026-12-10T14:${minutes}Z`;
}

/** Each way that a turn stands, read at 14:20: what the page says of it, on how many lines the lamp stands, and when the page says that a comment reaches the agent. */
const TURNS: readonly (readonly [string, Turn, string, number, string])[] = [
  [
    "was taken, and is not heard to run yet",
    { stands: "claimed", at: at("19:00") },
    "Starting since 14:19",
    0,
    "when it starts",
  ],
  [
    "runs, and has not said what it does",
    { stands: "running", heard: at("19:30"), does: undefined },
    "Working",
    1,
    "before it acts again",
  ],
  [
    "runs, and was heard of a moment less than two minutes ago",
    { stands: "running", heard: at("18:00.001"), does: DOES },
    "Working\u00A0· Rehearsing the lock plan on staging",
    2,
    "before it acts again",
  ],
  [
    "runs, and was heard of two minutes ago",
    { stands: "running", heard: at("18:00"), does: DOES },
    "Not heard since 14:18",
    0,
    "before it acts again",
  ],
  [
    "was asked to stop, and is still heard of",
    { stands: "stopping", at: at("19:00"), heard: at("19:30"), does: DOES },
    "Stopping since 14:19",
    2,
    "when it next works",
  ],
  [
    "was asked to stop, and is not heard of any more",
    { stands: "stopping", at: at("10:00"), heard: at("09:30"), does: DOES },
    "Stopping since 14:10",
    0,
    "when it next works",
  ],
  [
    "was lost",
    { stands: "lost", at: at("12:00") },
    "Lost at 14:12, waits for another try",
    0,
    "when it next works",
  ],
];

/**
 * The page says how an agent's turn stands in one sentence, and draws the lamp only while the agent is
 * heard of.
 *
 * Scenario: the piece at work is read at 14:20 with its turn in each way that one stands: taken and not
 * heard to run; running with no word of what it does; running, and heard of a moment less than two minutes
 * ago, then two minutes ago; asked to stop, and heard of still, then not any more; and lost.
 *
 * Expected behavior:
 * - each is said under the title in its own sentence, with its instant where it has one;
 * - the lamp stands there, and before what the agent does now, where it was heard of less than two minutes
 *   ago, and nowhere else;
 * - what the comment's box says of the agent is true of that turn.
 */
test.for(TURNS)("an agent whose turn %s", ([, turn, says, lamps, reaches]) => {
  const page = framed({ ...atWork, piece: { ...atWork.piece, standing: working(turn) } }, "desk");

  expect(partsAs(page, "k-inline")[0]?.at(-1)).toBe(`"${says}"`);
  expect(partsAs(page, "k-tone-running")).toHaveLength(lamps);
  expect(partsAs(page, "k-field-help")[0]?.at(-1)).toBe(`"Your words reach the agent ${reaches}."`);
});

/** A note of the agent's. */
function note(minutes: string, says: string): Entry {
  return { kind: "note", at: at(minutes), says };
}

/** What the agent's newest note may be, what happened beside it, and what the page lists for them. */
const LISTED: readonly (readonly [string, readonly Entry[], readonly object[]])[] = [
  [
    "nothing but that the piece was made",
    [{ kind: "created", at: at("00:00"), by: "Mira Okafor" }],
    [
      { kind: "created", at: at("00:00"), by: "Mira Okafor" },
      { kind: "now", at: DOES.since, says: DOES.says },
    ],
  ],
  [
    "a note of the same words, and an act after it",
    [note("01:58", DOES.says), { kind: "paused", at: at("03:00"), by: "Jun Hale" }],
    [
      { kind: "now", at: at("01:58"), says: DOES.says },
      { kind: "paused", at: at("03:00"), by: "Jun Hale" },
    ],
  ],
  [
    "a note of the same words, and one of others after it",
    [note("00:00", DOES.says), note("01:00", "Ending a write")],
    [
      note("00:00", DOES.says),
      note("01:00", "Ending a write"),
      { kind: "now", at: DOES.since, says: DOES.says },
    ],
  ],
];

/**
 * What an agent does now stands once among what happened, in its place by time.
 *
 * Scenario: an agent that does something since 14:02 has written no note; then its newest note has the
 * same words, with an act after it; then an older note has them, and its newest has others.
 *
 * Expected behavior:
 * - with no note, the line stands after what happened before 14:02;
 * - the newest note of the same words is the line itself, at the note's own instant, so that the words are
 *   not said twice;
 * - an older note of the same words stays a note, since the agent did something else after it.
 */
test.for(LISTED)("what an agent does now is listed after %s", ([, activity, lines]) => {
  const turn: Turn = { stands: "running", heard: at("19:30"), does: DOES };

  expect(withNow(activity, working(turn), at("20:00"))).toEqual(lines);
});

/**
 * The press that shows an agent's checklist does nothing yet, since no signed board of this repository
 * draws it open; and Pause is an act of a piece at work.
 *
 * Scenario: the piece at work is drawn at a desk, the press that holds a chevron and no words is taken,
 * and then Pause is.
 *
 * Expected behavior:
 * - the first changes nothing that the page holds and calls nothing of its port, and the second calls the
 *   port's act.
 */
test("the press that shows the steps does nothing yet", () => {
  const { port, calls } = recorded(atWork);
  const { holding, changes } = told<Held, ActPlace>(AT_FIRST);
  const page = Body({ port, width: "desk", holding });

  press(page, "");
  expect([calls, changes]).toEqual([[], []]);
  press(page, "Pause");
  expect(calls).toEqual([["pause"]]);
});
