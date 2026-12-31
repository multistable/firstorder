// SPDX-License-Identifier: Apache-2.0
// The adapter of Overview: what it reads of the server's list of the open cards, how it counts them, and
// what it passes on as its caller gave it.
import type { ListedCard } from "firstorder/contracts/cards-page";
import { afterEach, expect, test, vi } from "vitest";

import { overviewOf } from "../../src/pages/overview/adapter/adapter.ts";
import type { Lacking } from "../../src/pages/overview/adapter/lacking.ts";
import type { Asked, OverviewPort, Stands } from "../../src/pages/overview/port.ts";
import type { Reading } from "../../src/shell/calls.ts";
import type { Answers } from "../helpers/card.ts";
import { CREDENTIALS } from "../helpers/read.ts";
import { serve } from "../helpers/serve.ts";
import { lacking, listed, listing } from "../helpers/work.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** The organisation whose work the tests read, and when. */
const AT = { org: "quillmoor", now: "2026-12-10T14:20:00Z" };

/** Reads the work of a server that answers so, with what the adapter lacks, and returns what the reading gives and what was asked. */
async function read(
  answers: Answers,
  given: Partial<Lacking> = {},
): Promise<{ reading: Reading<OverviewPort>; asked: string[] }> {
  const asked = serve(answers);
  const reading = await overviewOf(CREDENTIALS, AT, lacking(given));
  return { reading, asked: asked.map(({ to }) => to) };
}

/** Returns how the page of a reading stands, or the kind of a reading that gives no page. */
function standsOf(reading: Reading<OverviewPort>): Stands | string {
  return reading.kind === "drawn" ? reading.port.stands : reading.kind;
}

/** An ask that waits for the reader. */
const ASK: Asked = {
  ask: "k-1",
  project: "platform",
  thing: { kind: "piece", key: "QUI-1", title: "Move the billing store", href: "#QUI-1" },
  wants: { kind: "sign-off" },
  asked: "2026-12-10T12:15:00Z",
  says: "Its checks passed.",
};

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
 * The open cards are read to the end of their list, and counted by project and by column.
 *
 * Scenario: an organisation has seven open cards on two boards, which the server lists three to a page. The
 * reader has a third project, on whose board no card is open.
 *
 * Expected behavior:
 * - three pages are asked for, each but the first by the `after` of the page before;
 * - each card is counted once, in its own project and its own column;
 * - the project with no open card is none of those that the page is given.
 */
test("the open cards are counted by project and by column, over every page", async () => {
  const { reading, asked } = await read(listing(CARDS, { most: 3 }));

  expect(asked).toEqual([
    "GET /v1/orgs/quillmoor/cards",
    "GET /v1/orgs/quillmoor/cards?after=5",
    "GET /v1/orgs/quillmoor/cards?after=2",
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
  const { reading } = await read(listing([listed(1, "platform", role)]));
  const [waiting, working, person, landing] = counts;

  expect(standsOf(reading)).toEqual({
    kind: "today",
    asks: [],
    projects: [
      {
        project: "platform",
        name: "Platform",
        href: "#platform",
        waiting,
        working,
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
  const { reading } = await read(listing([...CARDS, ...payroll], { closed: "payroll" }));

  expect(standsOf(reading)).toEqual({ kind: "today", asks: [], projects: COUNTED });
});

/** How the page stands: what is open, what the caller gives, and what the adapter is to say. */
const STANDS: readonly (readonly [string, readonly ListedCard[], Partial<Lacking>, unknown])[] = [
  [
    "nothing open and no repository connected",
    [],
    { connected: false, connect: "#settings" },
    { kind: "first-day", project: "Platform", connect: "#settings" },
  ],
  [
    "nothing open, for a reader who may not connect a repository",
    [],
    { connected: false },
    { kind: "first-day", project: "Platform", connect: undefined },
  ],
  ["nothing open and a repository connected", [], {}, "undrawn"],
  ["nothing open and no project", [], { connected: false, projects: [] }, "undrawn"],
  [
    "nothing open, no repository connected and a piece once at work",
    [],
    { connected: false, everAtWork: true },
    "undrawn",
  ],
  [
    "nothing open, no repository connected and an ask that waits",
    [],
    { connected: false, asks: [ASK] },
    "undrawn",
  ],
  [
    "a piece open and no repository connected",
    CARDS,
    { connected: false },
    { kind: "today", asks: [], projects: COUNTED },
  ],
  ["an ask that waits", CARDS, { asks: [ASK] }, { kind: "today", asks: [ASK], projects: COUNTED }],
  [
    "a piece open on a board that has no name",
    [...CARDS, listed(8, "b-7", "working")],
    {},
    "undrawn",
  ],
];

/**
 * The page stands as a signed board draws it, or is said to be undrawn.
 *
 * Scenario: the work is read with nothing open, before a repository is connected, for a reader who may
 * connect one and for one who may not; then so once one is connected, where the reader has no project,
 * where a piece was at work before the repository was taken away, and where an ask waits on a card that
 * is hidden from the reader. It is read with pieces open though no repository is connected; with an ask
 * that waits; and with a piece on a board that the caller gives no name for.
 *
 * Expected behavior:
 * - with nothing open, no repository, no piece ever at work and no ask it is the first day, which names the
 *   reader's first project and has the address to connect one at only where the caller gives it;
 * - with pieces open it is a day, with their counts, and the asks as the caller gave them;
 * - every other day with nothing open is said to be undrawn, so that no ask is left out in silence;
 * - so is a day with a piece on a board that has no name: no id stands in its place, and the piece is not
 *   left out in silence either.
 */
test.for(STANDS)("a day with %s stands so", async ([, cards, given, stands]) => {
  const { reading } = await read(listing(cards), given);

  expect(standsOf(reading)).toEqual(stands);
});

/**
 * What the server does not answer is what the caller gave, not a word of it the adapter's.
 *
 * Scenario: the work is read of an organisation that Mira Okafor paused, then of one that nobody did.
 *
 * Expected behavior:
 * - the frame's facts, the search and the six acts are the caller's, each in its own place, at the instant
 *   that was given;
 * - the first says the pause as it was given, and the second says nothing of one.
 */
test("what the server does not answer is what the caller gave", async () => {
  const paused = { kind: "paused", since: "2026-12-10T14:06:00Z", by: "Mira Okafor" } as const;
  const given = lacking({ paused });
  const { answers, raise, passOn, search } = given;
  const stopped = await read(listing(CARDS), given);
  const running = await read(listing(CARDS));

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
        signOff: answers.signOff,
        accept: answers.accept,
        takeOver: answers.takeOver,
        answer: answers.answer,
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

/** What may answer a page of the list in place of the page, and what the reading is then refused with. */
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

/** Returns what answers the first page of a list as it stands, and each page after it with this. */
function brokenOff(list: Answers, answer: ReturnType<Answers>): Answers {
  return (asked) => (asked.to.includes("after=") ? answer : list(asked));
}

/**
 * A page of the list that is refused, or that nothing answers, is the end of the reading, and no part of
 * the work is given as the whole of it.
 *
 * Scenario: the server refuses the first page of the list, then the second after it answered the first; and
 * so where it is out of reach.
 *
 * Expected behavior:
 * - each reading is refused, with the server's words as it wrote them, or with the TypeScript client's
 *   where nothing answered;
 * - none gives the counts of the page that was read.
 */
test.for(FAILS)("a server that %s gives no counts", async ([, answer, refused]) => {
  const first = await read(() => answer);
  const second = await read(brokenOff(listing(CARDS, { most: 3 }), answer));

  expect([first.reading, second.reading]).toEqual([
    { kind: "refused", refused },
    { kind: "refused", refused },
  ]);
  expect([first.asked.length, second.asked.length]).toEqual([1, 2]);
});
