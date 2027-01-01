// SPDX-License-Identifier: Apache-2.0
// The adapter of Overview: who it says reads the page, how the page stands by what the server says of a day,
// how it counts the open cards by the server's own counts, and where it says that the log stood.
import type { ListedCard } from "firstorder/contracts/cards-page";
import { afterEach, expect, test, vi } from "vitest";

import { type Facts, overviewOf } from "../../src/pages/overview/adapter/adapter.ts";
import type { Asked, Stands } from "../../src/pages/overview/port.ts";
import type { Read } from "../../src/shell/again.ts";
import { sender } from "../../src/shell/calls.ts";
import { type Answers, CALLER } from "../helpers/card.ts";
import { CREDENTIALS } from "../helpers/read.ts";
import { serve } from "../helpers/serve.ts";
import { askedCard, boardOf, LINES, listed, waiting, type Work, working } from "../helpers/work.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** Where the server answers of the reader's organisation. */
const ORG = "GET /v1/orgs/quillmoor";

/** What a reading of a page gave, what it gave early, and what was asked for it. */
interface Was {
  readonly reading: Read<Facts>;
  readonly early: readonly Facts[];
  readonly asked: readonly string[];
}

/** Reads the whole page from a server that answers so. */
async function read(answers: Answers): Promise<Was> {
  const asked = serve(answers);
  const early: Facts[] = [];
  const { calls } = overviewOf(CREDENTIALS, sender(), vi.fn<() => void>());
  const reading = await calls.whole((facts) => {
    early.push(facts);
  });
  return { reading, early, asked: asked.map(({ to }) => to) };
}

/** Returns how the page of a reading stands, or the kind of a reading that gives no page. */
function standsOf(reading: Read<Facts>): Stands | string {
  return reading.kind === "read" ? reading.facts.stands : reading.kind;
}

/** An ask that waits for the reader's sign-off, on the card of this number, as the page is to draw it. */
function signOff(number: number, project: string): Asked {
  return {
    ask: String(number),
    card: `c-${String(number)}`,
    project,
    thing: { kind: "piece", key: `QUI-${String(number)}`, title: "Move the billing store" },
    wants: { kind: "sign-off" },
    asked: "2026-12-10T12:15:00Z",
    says: "Its checks passed.",
  };
}

/** Seven open cards of two projects, the oldest first. */
const CARDS: readonly ListedCard[] = [
  listed(1, "platform", "intake"),
  listed(2, "storefront", "working"),
  listed(3, "platform", "waiting_to_start"),
  listed(4, "platform", "landing"),
  listed(5, "storefront", "working"),
  listed(6, "storefront", "awaiting_signoff"),
  listed(7, "platform", "needs_person"),
];

/** The two projects of those cards, with how many stand where. */
const PLATFORM = {
  project: "platform",
  name: "Platform",
  waiting: 2,
  working: 0,
  person: 1,
  landing: 1,
};
const STOREFRONT = {
  project: "storefront",
  name: "Storefront",
  waiting: 0,
  working: 2,
  person: 1,
  landing: 0,
};
const COUNTED = [PLATFORM, STOREFRONT];

/**
 * The open cards are counted by the server, and none is read to be counted.
 *
 * Scenario: an organisation has seven open cards on two boards. The reader may read a third, on which no card
 * is open. The server lists the boards two to a page.
 *
 * Expected behavior:
 * - who reads is asked first, then what waits for them, then the boards, and then one page of a single card
 *   for each board, and nothing else;
 * - each card is counted once, in its own project and its own column;
 * - the project with no open card is none of those that the page is given.
 */
test("the open cards are counted by the server, by project and by column", async () => {
  const { reading, asked } = await read(working({ cards: CARDS, most: 2 }));

  expect(asked).toEqual([
    "GET /v1/caller",
    `${ORG}/asks`,
    `${ORG}/boards`,
    `${ORG}/boards?after=storefront`,
    `${ORG}/cards?board=platform&limit=1`,
    `${ORG}/cards?board=storefront&limit=1`,
    `${ORG}/cards?board=payroll&limit=1`,
  ]);
  expect(standsOf(reading)).toEqual({ kind: "today", asks: [], projects: COUNTED });
});

/** The column that a piece in each role is counted in, by the design system's words, and a role that the page does not know. */
const COLUMNS = [
  ["intake", [1, 0, 0, 0]],
  ["waiting_to_start", [1, 0, 0, 0]],
  ["working", [0, 1, 0, 0]],
  ["waiting_for_yes", [0, 0, 1, 0]],
  ["needs_person", [0, 0, 1, 0]],
  ["awaiting_signoff", [0, 0, 1, 0]],
  ["landing", [0, 0, 0, 1]],
  ["proving", [0, 0, 0, 0]],
] as const;

/**
 * A piece is counted in the one column that the design system gives its role.
 *
 * Scenario: one card is open, in each role that an open card stands in, by the rule DS-LIST-001; and in
 * one that a newer server may know.
 *
 * Expected behavior:
 * - intake and waiting to start count as waiting, working as working, landing as landing, and the three
 *   that wait for a yes, for a person and for a sign-off as needing a person;
 * - the role that the page does not know is in no count, and the project has its row all the same.
 */
test.for(COLUMNS)("a piece in the role %s is counted in its column", async ([role, counts]) => {
  const { reading } = await read(working({ cards: [listed(1, "platform", role)] }));
  const [waits, works, person, landing] = counts;
  const row = { waiting: waits, working: works, person, landing };

  expect(standsOf(reading)).toEqual({
    kind: "today",
    asks: [],
    projects: [{ project: "platform", name: "Platform", ...row }],
  });
});

/** How the page stands: what the server has, and what the adapter is to say. */
const STANDS: readonly (readonly [string, Work, Stands])[] = [
  ["nothing open and nothing that ever was", { lines: [LINES.made] }, { kind: "first-day" }],
  [
    "nothing open and a piece once at work",
    { lines: [LINES.made, LINES.work] },
    { kind: "today", asks: [], projects: [] },
  ],
  [
    "nothing open and an ask that waits",
    { asks: [waiting(1, "signoff")] },
    { kind: "today", asks: [signOff(1, "platform")], projects: [] },
  ],
  [
    "an ask that waits and pieces open",
    { cards: CARDS, asks: [waiting(6, "signoff", { card: askedCard(6, "storefront") })] },
    { kind: "today", asks: [signOff(6, "storefront")], projects: COUNTED },
  ],
  [
    "a piece open on a board that nobody gave a name",
    { cards: [listed(8, "b-7", "working")], boards: [boardOf("b-7", {})] },
    {
      kind: "today",
      asks: [],
      projects: [{ project: "b-7", name: "b-7", waiting: 0, working: 1, person: 0, landing: 0 }],
    },
  ],
  [
    "a board that is closed to the reader",
    { cards: [...CARDS, listed(8, "payroll", "working")], closed: "payroll" },
    { kind: "today", asks: [], projects: COUNTED },
  ],
  [
    "a board that the policy hides, and an ask on it",
    {
      cards: CARDS,
      boards: [boardOf("platform", { name: "Platform" }), boardOf("storefront", { hidden: true })],
      asks: [waiting(6, "signoff", { card: askedCard(6, "storefront") })],
    },
    { kind: "today", asks: [signOff(6, "storefront")], projects: [PLATFORM] },
  ],
  [
    "a board that the default board's word hides, and one that its own word shows",
    {
      cards: CARDS,
      boards: [
        boardOf("platform", { name: "Platform" }, true),
        boardOf("storefront", { name: "Storefront", hidden: false }, true),
      ],
    },
    { kind: "today", asks: [], projects: [STOREFRONT] },
  ],
  [
    "a piece open on a hidden board alone",
    {
      cards: [listed(1, "platform", "working")],
      boards: [boardOf("platform", { hidden: true })],
      lines: [LINES.work],
    },
    { kind: "today", asks: [], projects: [] },
  ],
];

/**
 * The page stands by what the server says of the day.
 *
 * Scenario: the day is read with nothing open, where no card ever was, where one was and where an ask waits;
 * with pieces open and an ask that waits; with a piece on a board that has no name; and with pieces on a board
 * that is closed to the reader, that the policy hides by the board's own word or by the default board's, and
 * that alone holds what is open.
 *
 * Expected behavior:
 * - it is the first day only where nothing waits, nothing is open and no card ever was;
 * - a board has its row by its name, or by its id where it has none;
 * - a board that is closed to the reader, or hidden, has no row, and an ask that waits on it is told with its
 *   project all the same;
 * - a piece on a hidden board keeps the day from being the first.
 */
test.for(STANDS)("a day with %s stands so", async ([, work, stands]) => {
  const { reading } = await read(working(work));

  expect(standsOf(reading)).toEqual(stands);
});

/**
 * Whether there ever was a card is asked only where nothing tells it, and no further than the first line that does.
 *
 * Scenario: a day is read with nothing open, whose feed the server gives two lines to a page: first the
 * organisation's own, then that of a card, and then more than a page of others. A day with an ask that waits is
 * read, and one with a piece open.
 *
 * Expected behavior:
 * - the first asks for two pages of the feed, and for no third;
 * - the two others ask for none.
 */
test("whether a card ever was is asked only where nothing is open and nothing waits", async () => {
  const lines = [LINES.made, LINES.made, LINES.work, LINES.made, LINES.made];
  const days = [
    await read(working({ lines, most: 2 })),
    await read(working({ lines, asks: [waiting(1, "signoff")] })),
    await read(working({ lines, cards: CARDS })),
  ];

  expect(days.map(({ asked }) => asked.filter((to) => to.includes("/feed")))).toEqual([
    [`${ORG}/feed`, `${ORG}/feed?after=2`],
    [],
    [],
  ]);
});

/** Who may read the page, and what its bar is to say of them. */
const READERS = [
  [
    "a name, in an organisation that has one and a zone",
    { ...CALLER, organisation: { id: "quillmoor", name: "Quillmoor", zone: "Europe/Lisbon" } },
    { organisation: "Quillmoor", reader: "Jun Hale", zone: "Europe/Lisbon" },
  ],
  [
    "no name, in an organisation that has none",
    {
      organisation: { id: "quillmoor", zone: "UTC" },
      sort: CALLER.sort,
      actor: CALLER.actor,
      address: "jun@quillmoor.example",
      ends: CALLER.ends,
    },
    { organisation: "quillmoor", reader: "jun@quillmoor.example", zone: "UTC" },
  ],
] as const;

/**
 * The page says who reads it as the server knows them, before the day is read.
 *
 * Scenario: the page is read by somebody whom the policy gives a name, in an organisation that has a name and a
 * zone; and by somebody who has an address alone, in one that goes by its id.
 *
 * Expected behavior:
 * - the facts that are known early have the organisation and the person, each by its name, or else by its id and
 *   by their address, and the day as one that is being read;
 * - the facts of the day have the same, with the place that the log had as the asks were read.
 */
test.for(READERS)("a reader with %s is told so, and early", async ([, caller, frame]) => {
  const { reading, early } = await read(working({ caller, cards: CARDS, place: 41 }));

  expect(early).toEqual([
    { ...frame, stands: { kind: "reading" }, acts: expect.any(Object) as unknown },
  ]);
  expect(reading).toEqual({
    kind: "read",
    facts: {
      ...frame,
      stands: { kind: "today", asks: [], projects: COUNTED },
      acts: expect.any(Object) as unknown,
    },
    place: 41,
  });
});

/** The refusal of a list whose store went, as the server writes it. */
const WENT = {
  ok: false,
  command: "cards",
  error: {
    code: "busy",
    class: "transient",
    message: "The connection to the store went.",
    retryable: true,
  },
  fix: "Ask again once the store answers.",
  next_actions: [],
};

/** What may answer a call in place of what it asks for, and what the reading is then refused with. */
const FAILS = [
  [
    "refuses",
    WENT,
    {
      message: "The connection to the store went.",
      code: "busy",
      class: "transient",
      retryable: true,
    },
  ],
  ["does not answer", "nothing", { message: "Nothing answered the call." }],
] as const;

/** A day whose every call is one of those below. */
const DAY: Work = {
  cards: CARDS,
  boards: [
    boardOf("platform", { name: "Platform" }),
    boardOf("storefront", { name: "Storefront" }),
  ],
  asks: [waiting(1, "signoff"), waiting(2, "acceptance")],
  most: 1,
};

/** The calls that a reading of that day makes, in the order in which it gives the refusal of one: who reads; the first page of the asks and the next; the two pages of the boards, and their counts; and the card of an ask to accept its brief. */
const CALLS = [
  "GET /v1/caller",
  `${ORG}/asks`,
  `${ORG}/asks?after=1`,
  `${ORG}/boards`,
  `${ORG}/boards?after=platform`,
  `${ORG}/cards?board=platform&limit=1`,
  `${ORG}/cards?board=storefront&limit=1`,
  `${ORG}/cards/c-2`,
];

/** Returns what answers one call with this, and every other as it did. */
function brokenAt(call: string, answer: ReturnType<Answers>, answers: Answers): Answers {
  return (asked) => (asked.to === call ? answer : answers(asked));
}

/**
 * A call that is refused, or that nothing answers, is the end of the reading, and no part of the day is
 * given as the whole of it.
 *
 * Scenario: two asks wait, one to a page, and seven cards are open. The server refuses one call of the
 * reading, each in its turn, and answers every other; and so where nothing answers that one. A day with nothing
 * open is read so too, whose feed is refused.
 *
 * Expected behavior:
 * - each reading is refused, with the server's words as it wrote them, or with the TypeScript client's
 *   where nothing answered;
 * - none gives the asks or the counts that were read.
 */
test.for(FAILS)("a server that %s gives no day", async ([, answer, refused]) => {
  const readings: unknown[] = [];
  for (const call of CALLS) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each reading has a server of its own
    const { reading } = await read(brokenAt(call, answer, working(DAY)));
    readings.push(reading);
  }
  const { reading } = await read(brokenAt(`${ORG}/feed`, answer, working({})));
  readings.push(reading);

  expect(readings).toEqual([...CALLS, "the feed"].map(() => ({ kind: "refused", refused })));
});

/** Returns what refuses each of these calls, with the call as the refusal's words, and answers every other as it did. */
function refusing(calls: readonly string[], answers: Answers): Answers {
  return (asked) =>
    calls.includes(asked.to)
      ? { ...WENT, error: { ...WENT.error, message: asked.to } }
      : answers(asked);
}

/**
 * Where several calls are refused, the refusal that is given is the first of them in the reading's order.
 *
 * Scenario: two asks wait, one to a page, and seven cards are open. The server refuses every call of the
 * reading, then every one but the first, then every one but the first two, and so on to the last alone.
 *
 * Expected behavior:
 * - each reading is refused with the words of the first call that was refused: who reads before what waits, a
 *   page of the asks before the boards, the boards before a count, the counts in the boards' order, and a brief
 *   last.
 */
test("of several calls that are refused the first is the refusal", async () => {
  const readings: unknown[] = [];
  for (const from of CALLS.keys()) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each reading has a server of its own
    const { reading } = await read(refusing(CALLS.slice(from), working(DAY)));
    readings.push(reading);
  }

  expect(readings).toMatchObject(
    CALLS.map((call) => ({ kind: "refused", refused: { message: call } })),
  );
});

/**
 * Where the log stands is asked for by one call, in the organisation that the page was read of.
 *
 * Scenario: a page is read, and its place is asked for three times: as the server answers, as it refuses and as
 * nothing answers. Then the sign-in is over; and so for a page that was never read.
 *
 * Expected behavior:
 * - the first is the number of the log's last line, by one call for a page of one ask, and the others the
 *   refusal, in the server's words or the client's;
 * - the reader of the page is brought to the sign-in of their organisation, and the other to the sign-in.
 */
test("where the log stands is asked for by one call, and the sign-in is that of the page's organisation", async () => {
  const leave = vi.fn<(organisation: string | undefined) => void>();
  const { calls } = overviewOf(CREDENTIALS, sender(), leave);
  serve(working({ place: 41 }));
  await calls.whole(vi.fn<() => void>());
  const asked = serve(working({ place: 42, asks: [waiting(1, "signoff"), waiting(2, "signoff")] }));
  const places = [await calls.place()];
  serve(() => WENT);
  places.push(await calls.place());
  serve(() => "nothing");
  places.push(await calls.place());
  calls.signedOut();
  overviewOf(CREDENTIALS, sender(), leave).calls.signedOut();

  expect(places).toEqual([42, ...FAILS.map(([, , refused]) => refused)]);
  expect(asked.map(({ to }) => to)).toEqual([`${ORG}/asks?limit=1`]);
  expect(leave.mock.calls).toEqual([["quillmoor"], [undefined]]);
});
