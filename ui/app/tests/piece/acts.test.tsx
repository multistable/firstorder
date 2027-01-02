// SPDX-License-Identifier: Apache-2.0
// What each press of a piece's page does: one call of its port, or something that opens on the page; and that a
// page whose port gives no act has no press for one.
import type { Width } from "firstorder-kit/text";
import { expect, test, vi } from "vitest";

import { Body } from "../../src/pages/piece/body.tsx";
import { type ActPlace, AT_FIRST, type Held } from "../../src/pages/piece/drawn.ts";
import {
  answered,
  atWork,
  brief,
  held as heldByATag,
  paused,
  question,
  takenOver,
  waiting,
} from "../../src/pages/piece/invented.ts";
import type { PiecePort } from "../../src/pages/piece/port.ts";
import { less, pageAs, partsAs, wordsOf } from "../helpers/markup.ts";
import { type Told, told } from "../helpers/page.tsx";
import { framed, headActs, recorded, still } from "../helpers/piece.tsx";
import { press, pressesOf } from "../helpers/presses.ts";

/** What a press did, with the calls that it made of the port. */
interface Did extends Pick<Told<Held, ActPlace>, "taken" | "changes"> {
  readonly calls: unknown[][];
}

/** Takes a press of a page that holds these things. */
function take(port: PiecePort, width: Width, words: string, held: Partial<Held> = {}): Did {
  const { port: kept, calls } = recorded(port);
  const { holding, taken, changes } = told<Held, ActPlace>({ ...AT_FIRST, ...held });
  press(Body({ port: kept, width, holding }), words);
  return { calls, taken, changes };
}

/** Returns what a press leaves the page to hold of what it brought in, beside that this stands open. */
function brings(what: string): object {
  return { brought: { what, follows: expect.any(Function) as unknown } };
}

/**
 * Each act of the page is one call of its port, its own, taken where the page draws it.
 *
 * Scenario: each press that acts is taken once, in a state that offers it: at a desk, and those of a
 * phone's menu there; with words in the comment's box, and a reason in the second step of Close.
 *
 * Expected behavior:
 * - each makes one call, of the act that its word names, with the option or the words that it takes;
 * - each says where it was taken, an answer at its own ask, what its mark is to call it, which of an answer is its
 *   own words, and what it uses up once it is done: the words that it sent, or the second step;
 * - each that an ask takes leaves what gives the focus to what stands next, and no other does.
 */
test("each act is its own call of the port", () => {
  const words = "By the ledger's day";
  const acts = [
    take(question, "desk", "Pause"),
    take(question, "desk", "Take over"),
    take(question, "desk", "By the day they settled"),
    take(question, "desk", "By the day they were made"),
    take(question, "desk", "Send", { words }),
    take(question, "phone", "Pause", { menu: true }),
    take(question, "phone", "Take over", { menu: true }),
    take(brief, "desk", "Accept"),
    take(brief, "desk", "Ask for changes", { words }),
    take(paused, "desk", "Resume"),
    take(takenOver, "desk", "Hand back"),
    take(waiting, "desk", "Close", { closing: true, why: "Not needed" }),
  ].map(({ calls, taken }) => calls.concat(taken));

  expect(acts).toEqual([
    [["pause"], ["head", "pause", undefined]],
    [["takeOver"], ["head", "take over", undefined]],
    [
      ["answer", "settled"],
      ["ask refunds-day", "By the day they settled", brings("next")],
    ],
    [
      ["answer", "made"],
      ["ask refunds-day", "By the day they were made", brings("next")],
    ],
    [
      ["comment", words],
      ["comment", "comment", { words: "" }],
    ],
    [["pause"], ["head", "pause", undefined]],
    [["takeOver"], ["head", "take over", undefined]],
    [["accept"], ["ask dark-theme-brief", "accept", brings("next")]],
    [
      ["askForChanges", words],
      ["ask dark-theme-brief", "ask for changes", { words: "", ...brings("next") }],
    ],
    [["resume"], ["head", "resume", undefined]],
    [["handBack"], ["head", "hand back", undefined]],
    [
      ["close", "Not needed"],
      ["closing", "close", { closing: false, why: "" }],
    ],
  ]);
});

/** The two answers of the question. */
const DAYS = ["By the day they settled", "By the day they were made"] as const;

/** Each place where an act is taken, with a piece that takes one there and what the act is of; the presses of that place; the acts of the other places, which are off meanwhile; and the presses of that place on a phone, where they differ. */
const PLACES: readonly (readonly [
  ActPlace,
  PiecePort,
  string | undefined,
  readonly string[],
  readonly string[],
  (readonly string[])?,
])[] = [
  ["head", question, undefined, ["Pause", "Take over", "More"], [...DAYS, "Close"], ["More"]],
  ["ask refunds-day", question, undefined, DAYS, ["Pause", "Take over", "Close"]],
  ["closing", waiting, undefined, ["Close", "Cancel"], ["Pause", "Take over"]],
  ["comment", question, "comment", ["Send"], []],
];

/** The cause by which the acts of a page are off while another is on its way. */
const MEANWHILE = "Another act on this piece is on its way. Once it has ended you can";

/**
 * While an act is sending, its mark stands in the place of its presses, and no other act on the piece is taken.
 *
 * Scenario: a piece is drawn with the second step of Close open and words in the comment's box, at a desk and
 * on a phone, while an act that was taken at each place of the page is sending, and while none is.
 *
 * Expected behavior:
 * - the presses of that one place are gone, so that the same act is not pressed twice; the page says the act and
 *   that it is sending, once, in their place, and says nothing of an answer;
 * - every other act on the piece that the page draws stands in its place, off, and says that another is on its way;
 *   but a comment is sent beside them, and holds none of them up;
 * - what is no act has its press.
 */
test.for(PLACES)(
  "while an act of the %s is sending, its mark takes the place of its presses",
  ([at, port, of, atDesk, others, onPhone = atDesk]) => {
    const held = { closing: true, words: "By the ledger's day" };
    const sending = { at, act: "close", of };
    for (const [width, presses] of [["desk", atDesk] as const, ["phone", onPhone] as const]) {
      const ready = Body({ port, width, holding: still(held) });
      const page = Body({ port, width, holding: still(held, { sending }) });
      const [before, left] = [pressesOf(ready), pressesOf(page)];
      const off = others.filter((word) => before.includes(word));
      const gone = before.filter((word) => !left.includes(word));
      const says = partsAs(page, "k-off").flat();

      expect(gone.toSorted()).toEqual([...presses, ...off].toSorted());
      expect(before).toHaveLength(left.length + gone.length);
      expect(says).toEqual(expect.arrayContaining(off.map((word) => `"${word}"`)));
      expect(says.some((line) => line.includes(MEANWHILE))).toBe(off.length > 0);
      expect(partsAs(page, "k-sent").map((lines) => lines.at(-1))).toEqual([
        '"close\u00A0· sending"',
      ]);
      expect(partsAs(ready, "k-sent")).toEqual([]);
    }
  },
);

/**
 * A press that opens something on the page calls nothing.
 *
 * Scenario: each press that opens or shuts is taken once: the menu, both ways; Close in the menu, and the
 * way back from it; the rest of a brief; and, on a phone, the earlier lines, and the checks both ways.
 *
 * Expected behavior:
 * - none makes a call of the port;
 * - each changes what the page holds, and nothing else of it: the rest of the brief, and the earlier lines, come
 *   with what gives them the focus;
 * - what opens or shuts the second step of Close says so, by the place where that step takes its act.
 */
test("a press that opens something calls nothing", () => {
  const opened = [
    take(paused, "desk", "More"),
    take(paused, "desk", "More", { menu: true }),
    take(paused, "desk", "Close", { menu: true }),
    take(paused, "desk", "Cancel", { closing: true }),
    take(paused, "desk", "more"),
    take(paused, "phone", "earlier"),
    take(paused, "phone", "Checks"),
    take(paused, "phone", "Checks", { proof: true }),
  ];

  expect(opened.flatMap(({ calls, taken }) => [...calls, ...taken])).toEqual([]);
  expect(opened.map(({ changes }) => changes)).toEqual([
    [[{ menu: true }]],
    [[{ menu: false }]],
    [[{ menu: false }], [{ closing: true }, "closing"]],
    [[{ closing: false }, "closing"]],
    [[{ brief: true, ...brings("brief") }]],
    [[{ earlier: true, ...brings("earlier") }]],
    [[{ proof: true }]],
    [[{ proof: false }]],
  ]);
});

/**
 * A piece that was put aside offers nothing that lets it go on, since no act of the page's does that.
 *
 * Scenario: one that a tag holds is drawn with its menu open, and with the menu shut, at a desk and on a phone.
 *
 * Expected behavior:
 * - its presses are those of its board: it can be taken over, closed and commented on, and none of them takes the
 *   tag off or resumes it, nor pauses it beside the tag.
 */
test("a piece that was put aside offers no press that lets it go on", () => {
  const port = { ...heldByATag, piece: { ...heldByATag.piece, traced: false } };
  const presses = (width: Width, menu: boolean): string[] =>
    pressesOf(Body({ port, width, holding: still({ menu }) }));

  const rest = ["more", "earlier", "Send"];
  const [acts, menu] = [["Take over"], ["Restart", "Close"]];
  expect(presses("desk", false)).toEqual([...acts, "More", ...rest]);
  expect(presses("desk", true)).toEqual([...acts, "More", ...menu, ...rest]);
  expect(presses("phone", false)).toEqual(["More", ...rest]);
  expect(presses("phone", true)).toEqual(["More", ...acts, ...menu, ...rest]);
});

/**
 * A press whose next step no signed board draws does nothing: Restart, which cannot be undone, Reopen, whose reason
 * is written nowhere, and Trace.
 *
 * Scenario: Restart is taken in an open menu, at a desk and on a phone, from a port that gives it; then Reopen, of a
 * closed piece with words in the comment's box, and each side of the control of Activity and Trace. An act of a
 * phone's menu is taken beside them.
 *
 * Expected behavior:
 * - Restart shuts the menu, as an act of it does, and calls nothing of the port;
 * - neither Reopen nor a side of the control changes what the page holds, the words of the box least of all, nor calls
 *   anything.
 */
test("Restart, Reopen and Trace do nothing yet", () => {
  const shuts = [[{ menu: false }]];
  expect([
    take(paused, "desk", "Restart", { menu: true }),
    take(paused, "phone", "Restart", { menu: true }),
    take(paused, "phone", "Take over", { menu: true }),
  ]).toEqual([
    { calls: [], taken: [], changes: shuts },
    { calls: [], taken: [], changes: shuts },
    { calls: [["takeOver"]], taken: [["head", "take over", undefined]], changes: shuts },
  ]);
  const nothing = { calls: [], taken: [], changes: [] };
  expect([
    take(answered, "desk", "Reopen", { words: "By the ledger's day" }),
    take(answered, "phone", "Reopen", { words: "By the ledger's day" }),
    take(paused, "desk", "Activity"),
    take(paused, "desk", "Trace"),
  ]).toEqual([nothing, nothing, nothing, nothing]);
});

/** What the page of a question says of the server while that is out of reach. */
const AWAY = { kind: "out-of-reach", read: question.now, tryAgain: vi.fn<() => void>() } as const;

/**
 * While the server is out of reach no act can be sent, and each says so in its place.
 *
 * Scenario: the page of a question is drawn with its menu and the second step of Close open, at a desk and on a phone,
 * while the server is out of reach and while it is not.
 *
 * Expected behavior:
 * - the acts of the head, the answers, the step's own Close and Send are hatched, each on its own box, in their places;
 * - what opens or shuts something has its press still, and none of these is hatched: More, Close and Restart in the
 *   menu, and Cancel; the comment's box can be written in;
 * - while the server is in reach nothing is hatched, and the page says the same words.
 */
test.for(["desk", "phone"] as const)("out of reach, no act can be sent, on a %s", (width) => {
  const holding = still({ menu: true, closing: true });
  const [ready, away] = [question, { ...question, inForce: AWAY }].map((port) =>
    Body({ port, width, holding }),
  );
  const out = partsAs(away, "k-out").map((lines) => lines.at(-1));

  expect(out).toEqual([
    '"Pause"',
    '"Take over"',
    ...DAYS.map((day) => `"${day}"`),
    '"Close"',
    '"Send"',
  ]);
  expect(partsAs(ready, "k-out")).toEqual([]);
  expect(wordsOf(away)).toBe(wordsOf(ready));
  expect(pressesOf(away)).toEqual(expect.arrayContaining(["More", "Restart", "Close", "Cancel"]));
  expect(
    partsAs(away, "k-comment-box")
      .flat()
      .filter((line) => / disabled=/u.test(line)),
  ).toHaveLength(1);
});

/**
 * An act of the menu that cannot be sent takes no press.
 *
 * Scenario: Pause is taken in the open menu of a phone while the server is out of reach.
 *
 * Expected behavior:
 * - nothing is called, and the menu stands open.
 */
test("out of reach, a press of a menu's act sends nothing", () => {
  expect(take({ ...question, inForce: AWAY }, "phone", "Pause", { menu: true })).toEqual({
    calls: [],
    taken: [],
    changes: [],
  });
});

/**
 * A page whose port gives no restart and no trace draws neither.
 *
 * Scenario: the paused piece is drawn with its menu open, from a port that has no `restart` and whose
 * work cannot be read as a trace.
 *
 * Expected behavior:
 * - its presses are those of its board, but Restart, Activity and Trace.
 */
test("a page stands without Restart and Trace", () => {
  const { restart: _restart, ...acts } = paused.acts;
  const port = { ...paused, acts, piece: { ...paused.piece, traced: false } };

  expect(pressesOf(Body({ port, width: "desk", holding: still({ menu: true }) }))).toEqual([
    "Resume",
    "Take over",
    "More",
    "Close",
    "more",
    "earlier",
    "Send",
  ]);
});

/** A piece in each state that the page draws, what it asks, and the presses of its page that open what it has to read. */
const READ = [
  [atWork, 0, ["", "more", "Activity", "Trace", "earlier"]],
  [question, 1, ["more", "Activity", "Trace"]],
  [waiting, 0, ["more"]],
  [brief, 1, []],
  [paused, 0, ["more", "Activity", "Trace", "earlier"]],
  [takenOver, 0, ["more", "Activity", "Trace", "earlier"]],
  [heldByATag, 0, ["more", "Activity", "Trace", "earlier"]],
  [answered, 0, ["more", "Activity", "Trace", "earlier"]],
] as const;

/**
 * A page whose port gives no act is to be read: it has no press that acts, and no empty place for one.
 *
 * Scenario: a piece in each state is drawn at a desk from a port that gives every act, and from one that gives none,
 * with the second step of Close held open.
 *
 * Expected behavior:
 * - the presses of the second, under the bar, are those that open what it has to read, and no other;
 * - it has every element and every text of the first, but for the acts of the head and of the ask, each with what
 *   holds it, and the comment's box;
 * - what the piece asks stands with its words.
 */
test.for(READ)("a page that is given no act has no press for one", ([port, asks, presses]) => {
  const acting = framed(port, "desk");
  const unacted = { ...port, acts: {} };
  const holding = still({ closing: true });
  const page = framed(unacted, "desk", holding);
  const acts = ["k-item-acts", "k-comment-box"].flatMap((part) => partsAs(acting, part));

  expect(pressesOf(Body({ port: unacted, width: "desk", holding }))).toEqual(presses);
  expect(pageAs(page)).toEqual(less(pageAs(acting), headActs(partsAs(acting, "row")), ...acts));
  expect(partsAs(page, "k-item-body")).toHaveLength(asks);
});

/**
 * At a desk too, the press that stands over the last lines brings in those before them.
 *
 * Scenario: the piece that was answered, with a line that came before those of its board, is drawn at a desk, as it
 * opens and once the press was taken.
 *
 * Expected behavior:
 * - at first it has the board's six lines, and the press;
 * - then it has the seventh before them, and no press, since no line is left out.
 */
test("a desk's earlier lines come in by a press", () => {
  const first = { kind: "note", at: "2026-12-10T13:52:00Z", says: "Reading the report" } as const;
  const activity = [first, ...answered.piece.activity];
  const port = { ...answered, piece: { ...answered.piece, activity, earlier: false } };
  const lines = [false, true].map((earlier) => {
    const page = Body({ port, width: "desk", holding: still({ earlier }) });
    return [
      wordsOf(page).includes(first.says),
      pressesOf(page).includes("earlier"),
      partsAs(page, "k-event").length + partsAs(page, "k-comment").length,
    ];
  });

  expect(lines).toEqual([
    [false, true, 6],
    [true, false, 7],
  ]);
});
