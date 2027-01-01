// SPDX-License-Identifier: Apache-2.0
// Overview, held by its markup to its signed boards, as the list of departures has a page draw them, and
// what the page draws where no signed board says it.
import type { ReactElement } from "react";
import { expect, test, vi } from "vitest";

import {
  calm,
  firstDay,
  offline,
  paused,
  reading,
  today,
  unfolded,
} from "../../src/pages/overview/invented.ts";
import type { Asked, OverviewPort, Project, Today } from "../../src/pages/overview/port.ts";
import { Projects } from "../../src/pages/overview/projects.tsx";
import { boardAt, pageAs, partsAs, wordsOf } from "../helpers/markup.ts";
import { framed, still } from "../helpers/overview.tsx";
import { pressesOf } from "../helpers/presses.ts";

/** Each state that was signed at both widths, by its board, with what the page holds in it. */
const STATES = [
  ["overview-10-today", today, still()],
  ["overview-12-calm", calm, still()],
  ["overview-14-day-one", firstDay, still()],
  ["overview-18-today-open", today, still(unfolded)],
  ["overview-22-paused", paused, still()],
  ["overview-24-offline", offline, still()],
] as const;

/**
 * Each state of Overview is drawn as its signed board draws it, at both widths.
 *
 * Scenario: each of the six states that were signed at a desk and on a phone, and that the page draws whole,
 * is drawn from the data of its board, at both widths. The projects are given in another order than their
 * rows.
 *
 * Expected behavior:
 * - the page has every element and every text of the board, in its order, and no other.
 */
test.for(STATES)("%s is drawn as its signed board draws it", ([board, port, holding]) => {
  expect(pageAs(framed(port, "desk", holding))).toEqual(boardAt(board, 1440));
  expect(pageAs(framed(port, "phone", holding))).toEqual(boardAt(board, 390));
});

/**
 * Overview that is being read is drawn as its signed board draws it.
 *
 * Scenario: the state, which was signed at a desk alone, is drawn.
 *
 * Expected behavior:
 * - under the bar the page has the board's one word, and nothing else.
 */
test("the page that is being read is drawn as its signed board draws it", () => {
  expect(pageAs(framed(reading, "desk"))).toEqual(boardAt("overview-26-reading", 1440));
});

/**
 * A reader who is given nowhere to connect a repository is not told to, and has no press for it.
 *
 * Scenario: the first day is drawn for a reader whose port gives no address to connect one at.
 *
 * Expected behavior:
 * - the page is the board's, but for the press and the line that holds it, and but that its sentence ends before
 *   it says what to connect.
 */
test("the first day says no more than that nothing is at work where there is nowhere to connect", () => {
  const port: OverviewPort = { ...firstDay, stands: { kind: "first-day" } };
  const ends = [
    '"Nothing is at work yet: connect a repository, and Platform can take its first piece."',
    "p .row",
    "a .k-button",
    '"Connect a repository"',
  ];
  const board = boardAt("overview-14-day-one", 1440);

  expect(board.slice(-4)).toEqual(ends);
  expect(pageAs(framed(port, "desk"))).toEqual([
    ...board.slice(0, -4),
    '"Nothing is at work yet."',
  ]);
});

/** The asks of the ordinary day. */
const ASKS = today.stands.kind === "today" ? today.stands.asks : [];

/** A calm day with no project that has an open piece, as a port gives it, but for what is given of it. */
function dayOf(given: Partial<Today>): OverviewPort {
  return { ...calm, stands: { kind: "today", asks: [], projects: [], ...given } };
}

/**
 * The page says that nothing needs its reader only where that is so, and draws no table of nothing.
 *
 * Scenario: a day is drawn on which no project has an open piece: one with nothing that waits, and one where
 * something waits that the reader has no words of.
 *
 * Expected behavior:
 * - the first says that nothing needs the reader, and has no section Projects;
 * - the second says nothing of it, and its ground is lit, as where an ask stands.
 */
test("a day on which something waits without words never says that nothing does", () => {
  const [calmly, unsaid] = [dayOf({}), dayOf({ unsaid: true })].map((port) => framed(port, "desk"));

  expect([calmly, unsaid].map((page) => partsAs(page, "sheet"))).toEqual([
    [["main .sheet", "p .k-text-m .now", '"Nothing needs you."']],
    [["main .sheet"]],
  ]);
  expect([calmly, unsaid].map((page) => partsAs(page, "k-board")[0]?.[0])).toEqual([
    expect.stringContaining("data-lit=no"),
    expect.stringContaining("data-lit=yes"),
  ]);
});

/**
 * Where the server answered nothing from the first, the page says that it is offline, and nothing of a day.
 *
 * Scenario: the page is drawn as it is read for the first time, out of reach of the server, for a reader who is
 * not known yet.
 *
 * Expected behavior:
 * - the line under the bar says Offline, with no instant, and has its press; the page holds nothing beneath;
 * - the bar has no organisation's name and nobody's initials.
 */
test("a page that was never read says that it is offline, and no more", () => {
  const port: OverviewPort = {
    ...reading,
    organisation: undefined,
    reader: undefined,
    inForce: { kind: "out-of-reach", read: undefined, tryAgain: vi.fn<() => void>() },
  };
  const page = framed(port, "desk");

  expect(
    partsAs(page, "cell")
      .at(-1)
      ?.filter((one) => one.startsWith('"')),
  ).toEqual(['"·"', '"Offline"']);
  expect(partsAs(page, "sheet")).toEqual([["main .sheet"]]);
  expect(partsAs(page, "k-who")).toEqual([]);
  expect(partsAs(page, "k-mono-title")).toEqual([["span .k-mono-title"]]);
});

/**
 * The page that a reader has draws no press and no link that does nothing.
 *
 * Scenario: the ordinary day is drawn with what the app gives: the acts that a command is, no address of a page
 * that is not built, and nothing for Search.
 *
 * Expected behavior:
 * - the presses are those of the sign-off, the acceptance and the take-over, and the answers of both questions;
 * - the one link is that of Overview, and every other word of the page stands as its boards have it.
 */
test("the page of a reader has no press and no link that does nothing", () => {
  const { search: _search, leads: _leads, ...rest } = today;
  const { raise: _raise, passOn: _passOn, write: _write, ...acts } = today.acts;
  const asks = ASKS.map(({ thing, ...ask }) => ({ ...ask, thing: { ...thing, href: undefined } }));
  const { href: _href, ...platform } = project("Platform", 4, 3);
  const stands: Today = { kind: "today", asks, projects: [platform] };
  const port: OverviewPort = { ...rest, acts, stands };
  const page = framed(port, "desk", still(unfolded));
  const marks = pageAs(page).filter((line) => /^(?:a|button)\b/u.test(line));

  expect(pressesOf(page)).toEqual([
    "Sign off",
    "Accept",
    "Take over",
    "By the day they settled",
    "By the day they were made",
    "Link it",
    "Not this piece",
    "Show fewer",
  ]);
  expect(marks.filter((line) => line.startsWith("a "))).toEqual(["a .k-tab aria-current=page"]);
  expect(partsAs(page, "k-item")).toHaveLength(6);
  expect(partsAs(page, "k-item-acts")).toHaveLength(5);
});

/** Returns the page of a day with as many of the ordinary day's asks as are told. */
function asked(many: number): string {
  const port: OverviewPort = {
    ...today,
    stands: { kind: "today", asks: ASKS.slice(0, many), projects: [] },
  };
  return wordsOf(framed(port, "desk"));
}

/**
 * The page counts the asks that it leaves out, and offers to bring them in only where there are some.
 *
 * Scenario: Overview is drawn with three asks, with four and with six.
 *
 * Expected behavior:
 * - with three each is drawn, and no press offers more;
 * - with four and with six the press says how many stand behind the first three.
 */
test("the press under the asks counts those behind the first three", () => {
  expect([3, 4, 6].map((many) => /and \d+ more/u.exec(asked(many))?.[0])).toEqual([
    undefined,
    "and 1 more",
    "and 3 more",
  ]);
});

/** Returns a project, with how many of its pieces wait and how many need a person. */
function project(name: string, waiting: number, person: number): Project {
  const id = name.toLowerCase();
  return { project: id, name, href: `/${id}`, waiting, working: 0, person, landing: 0 };
}

/** Returns an ask that waits for the reader in a project. */
function askOf(name: string, at: number): Asked {
  return {
    ask: String(at),
    card: `c-${String(at)}`,
    project: name.toLowerCase(),
    thing: { kind: "piece", key: "SRC-1", title: "Find an order by its buyer", href: "/SRC-1" },
    wants: { kind: "sign-off" },
    asked: "2026-12-10T12:15:00Z",
    says: "Its checks passed.",
  };
}

/** Returns the last word of each part of a class that a page draws. */
function lastOf(page: ReactElement, part: string): (string | undefined)[] {
  return partsAs(page, part).map((lines) => lines.at(-1));
}

/**
 * The projects stand by how many asks of each wait for the reader, then by how many of their pieces are
 * open, then by their names; and the count of those that need a person is in amber where the project has
 * an ask for the reader.
 *
 * Scenario: five projects are given by their names: two asks wait in Search, one each in Billing and in
 * Orders, of which Orders has more open pieces and Billing none that needs a person, and none in Accounts
 * and in Refunds, which are alike in what is open.
 *
 * Expected behavior:
 * - Search leads, then Orders, Billing, Accounts and Refunds;
 * - the counts of Search and of Orders are in amber, and those of the last two, whom others need, are not.
 */
test("the projects that need the reader lead, in amber", () => {
  const day: Today = {
    kind: "today",
    asks: ["Search", "Orders", "Billing", "Search"].map((name, at) => askOf(name, at)),
    projects: [
      project("Accounts", 7, 2),
      project("Billing", 1, 0),
      project("Orders", 1, 4),
      project("Refunds", 6, 3),
      project("Search", 0, 1),
    ],
  };
  const table = Projects({ today: day, width: "desk" });

  expect(lastOf(table, "k-link")).toEqual([
    '"Search"',
    '"Orders"',
    '"Billing"',
    '"Accounts"',
    '"Refunds"',
  ]);
  expect(lastOf(table, "k-tone-person")).toEqual(['"1"', '"4"']);
});

/**
 * The line under the bar says the day of what began on another day.
 *
 * Scenario: the organisation was paused the day before, and the server was last reached the day before.
 *
 * Expected behavior:
 * - each line says the instant with its day.
 */
test("the line under the bar says the day where it is not today", () => {
  const at = "2026-12-09T15:06:00Z";
  const words = [
    framed({ ...calm, inForce: { kind: "paused", since: at, by: "Mira Okafor" } }, "desk"),
    framed(
      { ...calm, inForce: { kind: "out-of-reach", read: at, tryAgain: vi.fn<() => void>() } },
      "desk",
    ),
  ].map((page) => partsAs(page, "cell").flat().join(" "));

  expect(words[0]).toContain('"Paused since 9\u00A0Dec\u00A015:06 by Mira Okafor"');
  expect(words[1]).toContain('"showing 9\u00A0Dec\u00A015:06"');
});

/** The words of an answer's mark as its signed board writes them, and as the page does: with a space that does not break before the dot, as on the design system's own board of that mark. */
const ON_ITS_WAY = ['"sign-off · sending"', '"sign-off\u00A0· sending"'] as const;

/**
 * An answer on its way is drawn as its signed board draws it, but for a space that does not break.
 *
 * Scenario: the page is drawn at a desk while the sign-off, the first of its asks, is sending. No signed
 * board draws that on a phone.
 *
 * Expected behavior:
 * - the page has every element and every text of the board, in its order, and no other, but that the dot of
 *   the mark's words never opens a line.
 */
test("an answer on its way is drawn as its signed board draws it, but for a space that does not break", () => {
  const sending = still(undefined, { sending: { at: "limits-sign-off", act: "sign-off" } });
  const [signed, built] = ON_ITS_WAY;
  const board = boardAt("overview-40-sending", 1440);

  expect(pageAs(framed(today, "desk", sending))).toEqual(board.with(board.indexOf(signed), built));
});

/** The board of an answer that came too late, and the one sentence of it that no page draws: what to do next, which the server writes for a program. */
const TOO_LATE = ["overview-42-refused", '"Its question has changed."'] as const;

/**
 * An answer that came too late is drawn as its signed board draws it, but for one sentence.
 *
 * Scenario: the page is drawn at both widths where the sign-off, the first of its asks, was refused since the
 * piece moved on, and where it can be read again.
 *
 * Expected behavior:
 * - the page has every element and every text of the board, in its order, and no other, but for the sentence
 *   of what to do next, which it leaves out, and but that the refusal is read out as it comes.
 */
test("an answer that came too late is drawn as its signed board draws it, but for what to do next", () => {
  const refused = {
    message: "The piece moved on before your answer arrived.",
    code: "stale",
    class: "conflict",
  };
  const port: OverviewPort = { ...today, readAgain: vi.fn<() => void>() };
  const late = still(undefined, { refusal: { at: "limits-sign-off", refused } });
  const [name, next] = TOO_LATE;
  const boards = ([1440, 390] as const).map((width) => {
    const board = boardAt(name, width);
    const at = board.indexOf(next);
    return board.toSpliced(at, 1).with(at - 3, "p .k-text-s .now role=alert");
  });

  expect([pageAs(framed(port, "desk", late)), pageAs(framed(port, "phone", late))]).toEqual(boards);
});

/**
 * A refusal stands in the ask whose answer was refused, beneath its question where that may be answered
 * still, and says what the server wrote and no word of the page's.
 *
 * Scenario: the page is drawn with a refusal of the acceptance, which is the second of its asks.
 *
 * Expected behavior:
 * - the page is as it was without it, but for one line after that of the ask's own: the refusal's message in
 *   bold and its code, which is read out. Its answers stand, and the other asks are as they were.
 */
test("a refusal stands in the ask whose answer was refused", () => {
  const refused = { message: "The plan was revised since.", code: "stale_revision" };
  const refusal = { at: "postgres-revision-4", refused };
  const without = pageAs(framed(today, "desk"));
  const line = without.findIndex((one) => one.startsWith('"The suite ran clean on 17'));

  expect(pageAs(framed(today, "desk", still(undefined, { refusal })))).toEqual(
    without.toSpliced(
      line + 1,
      0,
      "p .k-text-s .now role=alert",
      "b",
      '"The plan was revised since."',
      "span .k-mono-s .note",
      '"stale_revision"',
    ),
  );
});
