// SPDX-License-Identifier: Apache-2.0
// The adapter of Overview: how it stands by what the server says of a day, how it counts the open cards by
// the server's own counts, and what it passes on as its caller gave it.
import type { ListedCard } from "firstorder/contracts/cards-page";
import { afterEach, expect, test, vi } from "vitest";

import { overviewOf } from "../../src/pages/overview/adapter/adapter.ts";
import type { Lacking } from "../../src/pages/overview/adapter/lacking.ts";
import type { Asked, OverviewPort, Stands } from "../../src/pages/overview/port.ts";
import { type Reading, sender } from "../../src/shell/calls.ts";
import type { Answers } from "../helpers/card.ts";
import { CREDENTIALS } from "../helpers/read.ts";
import { serve } from "../helpers/serve.ts";
import { askedCard, lacking, listed, waiting, type Work, working } from "../helpers/work.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** The organisation whose work the tests read, and when. */
const AT = { org: "quillmoor", now: "2026-12-10T14:20:00Z" };

/** Where the server answers of that organisation. */
const ORG = "GET /v1/orgs/quillmoor";

/** Reads the work of a server that answers so, with what the adapter lacks, and returns what the reading gives and what was asked. */
async function read(
  answers: Answers,
  given: Partial<Lacking> = {},
): Promise<{ reading: Reading<OverviewPort>; asked: string[] }> {
  const asked = serve(answers);
  const reading = await overviewOf(CREDENTIALS, AT, sender(), lacking(given));
  return { reading, asked: asked.map(({ to }) => to) };
}

/** Returns how the page of a reading stands, or the kind of a reading that gives no page. */
function standsOf(reading: Reading<OverviewPort>): Stands | string {
  return reading.kind === "drawn" ? reading.port.stands : reading.kind;
}

/** An ask that waits for the reader's sign-off, on the card of this number, as the page is to draw it. */
function signOff(number: number, project: string): Asked {
  return {
    ask: String(number),
    project,
    thing: {
      kind: "piece",
      key: `QUI-${String(number)}`,
      title: "Move the billing store",
      href: `#QUI-${String(number)}`,
    },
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
const COUNTED = [
  {
    project: "platform",
    name: "Platform",
    href: "#platform",
    waiting: 2,
    working: 0,
    person: 1,
    landing: 1,
  },
  {
    project: "storefront",
    name: "Storefront",
    href: "#storefront",
    waiting: 0,
    working: 2,
    person: 1,
    landing: 0,
  },
];

/**
 * The open cards are counted by the server, and none is read to be counted.
 *
 * Scenario: an organisation has seven open cards on two boards. The reader has a third project, on whose
 * board no card is open.
 *
 * Expected behavior:
 * - beside the list of the asks one page of a single card is asked for over every board, and one of each
 *   project's board, and nothing else;
 * - each card is counted once, in its own project and its own column;
 * - the project with no open card is none of those that the page is given.
 */
test("the open cards are counted by the server, by project and by column", async () => {
  const { reading, asked } = await read(working({ cards: CARDS }));

  expect(asked.toSorted()).toEqual([
    `${ORG}/asks`,
    `${ORG}/cards?board=payroll&limit=1`,
    `${ORG}/cards?board=platform&limit=1`,
    `${ORG}/cards?board=storefront&limit=1`,
    `${ORG}/cards?limit=1`,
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

  expect(standsOf(reading)).toEqual({
    kind: "today",
    asks: [],
    projects: [
      {
        project: "platform",
        name: "Platform",
        href: "#platform",
        waiting: waits,
        working: works,
        person,
        landing,
      },
    ],
  });
});

/**
 * No count of a board that the reader does not read reaches the page.
 *
 * Scenario: beside the seven cards three stand on Payroll, a board that is closed to the reader, so that
 * the server leaves them out of the list and of its counts. The caller names Payroll among the reader's
 * projects, as one would that had read them before it was closed.
 *
 * Expected behavior:
 * - Payroll has no row, with a count or with none;
 * - the counts of the two other projects are those that they have without it.
 */
test("a board that is closed to the reader has no row and is in no count", async () => {
  const payroll = [8, 9, 10].map((created) => listed(created, "payroll", "working"));
  const { reading } = await read(working({ cards: [...CARDS, ...payroll], closed: "payroll" }));

  expect(standsOf(reading)).toEqual({ kind: "today", asks: [], projects: COUNTED });
});

/** The seven cards, and one on a board that the caller names nowhere. */
const UNNAMED: Work = { cards: [...CARDS, listed(8, "b-7", "working")] };

/** How the page stands: what the server has, what the caller gives, and what the adapter is to say. */
const STANDS: readonly (readonly [string, Work, Partial<Lacking>, unknown])[] = [
  [
    "nothing open and no repository connected",
    {},
    { connected: false, connect: "#settings" },
    { kind: "first-day", project: "Platform", connect: "#settings" },
  ],
  [
    "nothing open, for a reader who may not connect a repository",
    {},
    { connected: false },
    { kind: "first-day", project: "Platform", connect: undefined },
  ],
  ["nothing open and a repository connected", {}, {}, "undrawn"],
  ["nothing open and no project", {}, { connected: false, projects: [] }, "undrawn"],
  [
    "nothing open, no repository connected and a piece once at work",
    {},
    { connected: false, everAtWork: true },
    "undrawn",
  ],
  [
    "nothing open, no repository connected and an ask that waits",
    { asks: [waiting(1, "signoff")] },
    { connected: false },
    "undrawn",
  ],
  [
    "a piece open and no repository connected",
    { cards: CARDS },
    { connected: false },
    { kind: "today", asks: [], projects: COUNTED },
  ],
  [
    "an ask that waits",
    { cards: CARDS, asks: [waiting(6, "signoff", { card: askedCard(6, "storefront") })] },
    {},
    { kind: "today", asks: [signOff(6, "storefront")], projects: COUNTED },
  ],
  ["a piece open on a board that has no name", UNNAMED, {}, "undrawn"],
  [
    "an ask on a hidden board that has no name",
    {
      ...UNNAMED,
      hidden: "b-7",
      asks: [waiting(8, "signoff", { card: askedCard(8, "b-7") })],
    },
    {},
    { kind: "today", asks: [signOff(8, "b-7")], projects: COUNTED },
  ],
  ["a project whose board the policy hides", { cards: CARDS, hidden: "storefront" }, {}, "undrawn"],
  [
    "a project on a hidden board that has nothing open",
    { cards: CARDS, hidden: "payroll" },
    {},
    { kind: "today", asks: [], projects: COUNTED },
  ],
  [
    "a project on a hidden board, and as many pieces in other roles on a board that has no name",
    {
      cards: [...CARDS, ...[8, 9, 10].map((created) => listed(created, "b-7", "intake"))],
      hidden: "storefront",
    },
    {},
    "undrawn",
  ],
  [
    "a piece open on a hidden board alone and no repository connected",
    { cards: [listed(1, "platform", "working")], hidden: "platform" },
    { connected: false },
    "undrawn",
  ],
];

/**
 * The page stands as a signed board draws it, or is said to be undrawn.
 *
 * Scenario: the work is read with nothing open, before a repository is connected, for a reader who may
 * connect one and for one who may not; then so once one is connected, where the reader has no project,
 * where a piece was at work before the repository was taken away, and where an ask waits on a card of a
 * board that the policy hides. It is read with pieces open though no repository is connected; with an ask
 * that waits; with a piece on a board that the caller gives no name for; with an ask on such a board, which
 * the policy hides; and with a project of the caller's on a board that it hides: where pieces are open on
 * it, where none is, where as many are open in other roles on a board that the caller does not name, and
 * where the only open piece is on it and no repository is connected.
 *
 * Expected behavior:
 * - with nothing open, no repository, no piece ever at work and no ask it is the first day, which names the
 *   reader's first project and has the address to connect one at only where the caller gives it;
 * - with pieces open it is a day, with their counts, and each ask of the reader's with the project that it
 *   is of, whether the caller names that project or not;
 * - every other day with nothing open is said to be undrawn, so that no ask is left out in silence;
 * - so is a day with a piece on a board that has no name: no id stands in its place, and the piece is not
 *   left out in silence either;
 * - so is a day with a piece open on the hidden board of a project: the server counts it where it is named,
 *   and not over every board, so that the two do not agree in each role, and the day is never the first one;
 *   where nothing is open on that board they agree, and the day is drawn.
 */
test.for(STANDS)("a day with %s stands so", async ([, work, given, stands]) => {
  const { reading } = await read(working(work), given);

  expect(standsOf(reading)).toEqual(stands);
});

/**
 * What the server does not answer is what the caller gave, not a word of it the adapter's.
 *
 * Scenario: the work is read of an organisation that Mira Okafor paused, then of one that nobody did.
 *
 * Expected behavior:
 * - the frame's facts, the search and the two acts that no command is are the caller's, each in its own
 *   place, at the instant that was given, beside the four acts that the adapter sends;
 * - the first says the pause as it was given, and the second says nothing of one.
 */
test("what the server does not answer is what the caller gave", async () => {
  const paused = { kind: "paused", since: "2026-12-10T14:06:00Z", by: "Mira Okafor" } as const;
  const given = lacking({ paused });
  const { raise, passOn, search } = given;
  const stopped = await read(working({ cards: CARDS }), given);
  const running = await read(working({ cards: CARDS }));

  expect(stopped.reading).toEqual({
    kind: "drawn",
    port: {
      organisation: "Quillmoor",
      reader: "Jun Hale",
      zone: "Europe/Lisbon",
      now: "2026-12-10T14:20:00Z",
      search,
      inForce: paused,
      stands: { kind: "today", asks: [], projects: COUNTED },
      acts: {
        signOff: expect.any(Function) as unknown,
        accept: expect.any(Function) as unknown,
        takeOver: expect.any(Function) as unknown,
        answer: expect.any(Function) as unknown,
        raise,
        passOn,
      },
    },
  });
  expect(running.reading).toMatchObject({ kind: "drawn" });
  expect(running.reading).not.toHaveProperty("port.inForce");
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
      fix: "Ask again once the store answers.",
    },
  ],
  ["does not answer", "nothing", { message: "Nothing answered the call." }],
] as const;

/** The calls that a reading makes, in the order in which it gives the refusal of one: the first page of the asks and the next, the counts over every board and of one after the other, and the card of an ask to accept its brief. */
const CALLS = [
  `${ORG}/asks`,
  `${ORG}/asks?after=1`,
  `${ORG}/cards?limit=1`,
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
 * reading, each in its turn, and answers every other; and so where nothing answers that one.
 *
 * Expected behavior:
 * - each reading is refused, with the server's words as it wrote them, or with the TypeScript client's
 *   where nothing answered;
 * - none gives the asks or the counts that were read.
 */
test.for(FAILS)("a server that %s gives no counts", async ([, answer, refused]) => {
  const answers = working({
    cards: CARDS,
    asks: [waiting(1, "signoff"), waiting(2, "acceptance")],
    most: 1,
  });
  const readings: unknown[] = [];
  for (const call of CALLS) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each reading has a server of its own
    const { reading } = await read(brokenAt(call, answer, answers));
    readings.push(reading);
  }

  expect(readings).toEqual(CALLS.map(() => ({ kind: "refused", refused })));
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
 * - each reading is refused with the words of the first call that was refused: a page of the asks before a
 *   count, the count over every board before a board's own, the boards in the caller's order, and a brief last.
 */
test("of several calls that are refused the first is the refusal", async () => {
  const answers = working({
    cards: CARDS,
    asks: [waiting(1, "signoff"), waiting(2, "acceptance")],
    most: 1,
  });
  const readings: unknown[] = [];
  for (const from of CALLS.keys()) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each reading has a server of its own
    const { reading } = await read(refusing(CALLS.slice(from), answers));
    readings.push(reading);
  }

  expect(readings).toMatchObject(
    CALLS.map((call) => ({ kind: "refused", refused: { message: call } })),
  );
});
