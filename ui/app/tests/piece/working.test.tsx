// SPDX-License-Identifier: Apache-2.0
// What a piece's page says of an agent at work, however its turn stands: most of these ways are drawn by no
// signed board yet, so this holds the page's own sentences.
import { expect, test } from "vitest";

import { Body } from "../../src/pages/piece/body.tsx";
import { type ActPlace, AT_FIRST, type Held } from "../../src/pages/piece/drawn.ts";
import { atWork } from "../../src/pages/piece/invented.ts";
import type { Entry, PiecePort, Turn } from "../../src/pages/piece/port.ts";
import { saysOf, withNow } from "../../src/pages/piece/working/now.ts";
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

/** When the agent's turn began. */
const began = at("00:00");

/** When the server answered, which is the page's own instant too but where a row says otherwise. */
const asOf = at("20:00");

/** Each way that a turn stands, on a page of 14:20: what the page says of it, on how many lines the lamp stands, and when the page says that a comment reaches the agent. */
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
    { stands: "running", heard: at("19:30"), began, asOf, does: undefined },
    "Working",
    1,
    "before it acts again",
  ],
  [
    "runs, and was heard of a moment less than two minutes ago",
    { stands: "running", heard: at("18:00.001"), began, asOf, does: DOES },
    "Working\u00A0· Rehearsing the lock plan on staging",
    2,
    "before it acts again",
  ],
  [
    "runs, and was heard of a minute before the server's answer, which is older than the page",
    { stands: "running", heard: at("14:00"), began, asOf: at("15:00"), does: DOES },
    "Working\u00A0· Rehearsing the lock plan on staging",
    2,
    "before it acts again",
  ],
  [
    "runs, and was heard of two minutes ago",
    { stands: "running", heard: at("18:00"), began, asOf, does: DOES },
    "Not heard since 14:18",
    0,
    "before it acts again",
  ],
  [
    "was asked to stop, and is still heard of",
    { stands: "stopping", at: at("19:00"), heard: at("19:30"), began, asOf, does: DOES },
    "Stopping since 14:19",
    2,
    "when it next works",
  ],
  [
    "was asked to stop, and is not heard of any more",
    { stands: "stopping", at: at("10:00"), heard: at("09:30"), began, asOf, does: DOES },
    "Stopping since 14:10, not heard since 14:09",
    0,
    "when it next works",
  ],
  [
    "was asked to stop, and was never heard to run",
    { stands: "stopping", at: at("19:20"), heard: undefined, began, asOf, does: undefined },
    "Stopping since 14:19",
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
 * The page says how an agent's turn stands in one sentence, and draws the lamp only where the agent's turn
 * host reported less than two minutes before the server answered.
 *
 * Scenario: the piece at work is drawn at 14:20 with its turn in each way that one stands: taken and not
 * heard to run; running with no word of what it does; running, and heard of a moment less than two minutes
 * ago, then a minute before an answer that is five minutes old, then two minutes ago; asked to stop, and
 * heard of still, then not any more, then never; and lost.
 *
 * Expected behavior:
 * - each is said under the title in its own sentence, with its instant where it has one, and a turn that
 *   was asked to stop and is not heard of any more says both, since the lamp alone says nothing in words;
 * - the lamp stands there, and before what the agent does now, by the instant of the server's answer and
 *   never by the page's own, and nowhere else;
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

/** What the agent of a session on Jun Hale's laptop noted, after the piece's own agent noted anything. */
const LAPTOPS: Entry = { kind: "note", at: at("05:00"), says: "Reading the plan", of: "Jun Hale" };

/** What the piece's own agent noted in an earlier turn, in the words that it is reported to do now. */
const EARLIER: Entry = { kind: "note", at: "2026-12-10T11:00:00Z", says: DOES.says };

/** That the piece was made, before anything else. */
const MADE: Entry = { kind: "created", at: at("00:00"), by: "Mira Okafor" };

/** That someone paused the piece, after everything else. */
const PAUSED: Entry = { kind: "paused", at: at("06:00"), by: "Jun Hale" };

/** What the agent does, as its note says it whole and its turn host's report says it cut. */
const WHOLE = `${DOES.says}, at the rate of writes of the peak hour`;

/** When the agent was last heard of, where its lamp is lit and where it is out. */
const LIT = at("19:30");
const OUT = at("18:00");

/** What happened to a piece whose agent was reported to do something since 14:02, and when that agent was last heard of: what the page lists, and what it says under the title. */
const LISTED: readonly (readonly [string, readonly Entry[], string, readonly object[], string])[] =
  [
    [
      "no note, and an act since",
      [MADE, PAUSED],
      LIT,
      [MADE, { kind: "now", at: DOES.since, says: DOES.says }, PAUSED],
      `Working\u00A0· ${DOES.says}`,
    ],
    [
      "a note of the same words, and an act after it",
      [note("01:58", DOES.says), PAUSED],
      LIT,
      [{ kind: "now", at: at("01:58"), says: DOES.says }, PAUSED],
      `Working\u00A0· ${DOES.says}`,
    ],
    [
      "a note of the same words, and an older one of others after it",
      [note("00:00", DOES.says), note("01:00", "Ending a write")],
      LIT,
      [
        note("00:00", DOES.says),
        note("01:00", "Ending a write"),
        { kind: "now", at: DOES.since, says: DOES.says },
      ],
      `Working\u00A0· ${DOES.says}`,
    ],
    [
      "a note of the same words, and one of others that no report told yet",
      [note("02:00", DOES.says), note("05:00", "Ending a write"), PAUSED],
      LIT,
      [note("02:00", DOES.says), { kind: "now", at: at("05:00"), says: "Ending a write" }, PAUSED],
      "Working\u00A0· Ending a write",
    ],
    [
      "a note whose words were reported cut",
      [MADE, note("01:58", WHOLE)],
      LIT,
      [MADE, { kind: "now", at: at("01:58"), says: WHOLE }],
      `Working\u00A0· ${WHOLE}`,
    ],
    [
      "a note of the same words, and one from a laptop after it",
      [note("02:00", DOES.says), LAPTOPS],
      LIT,
      [{ kind: "now", at: at("02:00"), says: DOES.says }, LAPTOPS],
      `Working\u00A0· ${DOES.says}`,
    ],
    [
      "a note of the same words from an earlier turn",
      [EARLIER, PAUSED],
      LIT,
      [EARLIER, { kind: "now", at: DOES.since, says: DOES.says }, PAUSED],
      `Working\u00A0· ${DOES.says}`,
    ],
    ["no note, once its lamp is out", [MADE], OUT, [MADE], "Not heard since 14:18"],
    [
      "a note of the same words, once its lamp is out",
      [note("01:58", DOES.says)],
      OUT,
      [note("01:58", DOES.says)],
      "Not heard since 14:18",
    ],
  ];

/**
 * What an agent does now stands once among what happened, in its place by time, and under the title in the
 * same words.
 *
 * Scenario: an agent that was reported to do something since 14:02 has written no note, and someone did
 * something since; then its newest note has the same words, with an act after it; then an older note has
 * them, and its newest, still from before 14:02, has others; then its newest is from after 14:02 and has
 * others; then its newest begins with the words that were reported, and says more. Then its newest has the
 * same words, and the session on a person's laptop noted something after it; and the only note of the same
 * words is of an earlier turn. Then it is not heard of any more, with no note, and with one of the same words.
 *
 * Expected behavior:
 * - with no note, the line stands after what happened before 14:02, and before what happened since;
 * - the newest note is the line itself, at the note's own instant and in its words, where it has the words
 *   that were reported or begins with them, and where it came after them: nothing is said twice, and what
 *   the agent does now is never an older step;
 * - an older note of the same words stays a note, since the agent did something else after it;
 * - a note from a laptop stays a note, however new, and so does one of an earlier turn, whatever its words:
 *   neither says what this turn's agent does;
 * - once the lamp is out a note stays a note, and what no note says is not listed, since no line of the
 *   log says it.
 */
test.for(LISTED)(
  "what an agent does now is listed after %s",
  ([, activity, heard, lines, says]) => {
    const turn: Turn = { stands: "running", heard, began, asOf, does: DOES };

    expect(withNow(activity, working(turn))).toEqual(lines);
    expect(saysOf(turn, activity, atWork)).toBe(says);
  },
);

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
