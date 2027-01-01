// SPDX-License-Identifier: Apache-2.0
// How far Overview's adapter asks: whether there ever was a card, where nothing tells it; and for how long it waits
// for a call.
import { afterEach, expect, test, vi } from "vitest";

import { type Facts, overviewOf } from "../../src/pages/overview/adapter/adapter.ts";
import type { Read } from "../../src/shell/again.ts";
import { PATIENCE, sender } from "../../src/shell/calls.ts";
import { CREDENTIALS } from "../helpers/read.ts";
import { serve } from "../helpers/serve.ts";
import { LINES, listed, waiting, type Work, working } from "../helpers/work.ts";

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

/** Where the server answers of the reader's organisation. */
const ORG = "GET /v1/orgs/quillmoor";

/** A page that is read as often as the test says, of a server that holds what it says each time. */
interface Page {
  /** Reads the whole page, and returns what that gives and what was asked for it. */
  readonly reads: (work: Work) => Promise<{ reading: Read<Facts>; asked: readonly string[] }>;
}

/** Opens a page of one reader, which nothing was read of yet. */
function opened(): Page {
  const { calls } = overviewOf(CREDENTIALS, sender(), vi.fn<() => void>());
  return {
    reads: async (work) => {
      const asked = serve(working(work));
      await calls.who();
      const reading = await calls.whole();
      return { reading, asked: asked.map(({ to }) => to) };
    },
  };
}

/** Returns how the page of a reading stands, or the kind of a reading that gives no page. */
function standsOf(reading: Read<Facts>): string {
  return reading.kind === "read" ? reading.facts.stands.kind : reading.kind;
}

/** Returns what was asked of the two that tell whether there ever was a card: the list of every card, and the feed. */
function ofAny(asked: readonly string[]): string[] {
  return asked.filter((to) => to.startsWith(`${ORG}/cards?limit`) || to.includes("/feed"));
}

/**
 * Whether there ever was a card is asked only where nothing tells it, and no further than the first line that does.
 *
 * Scenario: a day is read with nothing open, whose feed the server gives two lines to a page: first the
 * organisation's own, then that of a card, and then more than a page of others. A day with an ask that waits is
 * read, and one with a piece open.
 *
 * Expected behavior:
 * - the first asks for one card of every board's, and then for two pages of the feed, and for no third;
 * - the two others ask for none of these.
 */
test("whether a card ever was is asked only where nothing is open and nothing waits", async () => {
  const lines = [LINES.made, LINES.made, LINES.work, LINES.made, LINES.made];
  const days = [
    await opened().reads({ lines, most: 2 }),
    await opened().reads({ lines, asks: [waiting(1, "signoff")] }),
    await opened().reads({ lines, cards: [listed(2, "storefront", "working")] }),
  ];

  expect(days.map(({ asked }) => ofAny(asked))).toEqual([
    [`${ORG}/cards?limit=1`, `${ORG}/feed`, `${ORG}/feed?after=2`],
    [],
    [],
  ]);
});

/**
 * What of the feed was looked through once is not looked through again while the page lives.
 *
 * Scenario: a page is read four times, with nothing open: of a feed of two lines of the organisation's own, two to
 * a page; then with a third; then with that of a card, which was closed since; and then with one more.
 *
 * Expected behavior:
 * - the feed is read from its first line once, and each later time from where the last one ended;
 * - once the line of a card was seen the feed is read no more;
 * - the first two are the first day, and the others are not.
 */
test("the feed is not read from its first line again", async () => {
  const { reads } = opened();
  const { made, work } = LINES;
  const days = [
    await reads({ lines: [made, made], most: 2 }),
    await reads({ lines: [made, made, made], most: 2 }),
    await reads({ lines: [made, made, made, work], most: 2 }),
    await reads({ lines: [made, made, made, work, made], most: 2 }),
  ];

  expect(days.map(({ asked }) => asked.filter((to) => to.includes("/feed")))).toEqual([
    [`${ORG}/feed`],
    [`${ORG}/feed?after=2`],
    [`${ORG}/feed?after=3`],
    [],
  ]);
  expect(days.map(({ reading }) => standsOf(reading))).toEqual([
    "first-day",
    "first-day",
    "today",
    "today",
  ]);
});

/**
 * A guest is never told that nothing is at work where a piece of theirs is, or where nothing can tell.
 *
 * Scenario: a guest reads the page, who is listed no board and no line of the log, and for whom no ask waits: once
 * while a piece that they reported is being worked, which the list of every card gives; and once after it was closed.
 *
 * Expected behavior:
 * - neither is the first day, and neither has an ask or a project.
 */
test("a guest is not told that it is the first day", async () => {
  const guest: Work = { boards: [], lines: [] };
  const days = [
    await opened().reads({ ...guest, cards: [listed(7, "platform", "working")] }),
    await opened().reads(guest),
  ];

  const stands = { kind: "today", asks: [], projects: [] };
  expect(days.map(({ reading }) => reading)).toMatchObject([
    { kind: "read", facts: { stands } },
    { kind: "read", facts: { stands } },
  ]);
});

/** Has the server take its time over each call, as many milliseconds as this says. */
function slowly(after: (to: string) => number): void {
  const { fetch } = globalThis;
  vi.stubGlobal("fetch", async (request: Request) => {
    await new Promise((resolve) => {
      setTimeout(resolve, after(request.url));
    });
    return fetch(request);
  });
}

/** Reads a day of one open card once it is known whose it is, of a server that takes its time, for as long as this says; and returns what it gave by then, and what was asked. */
async function readFor(
  milliseconds: number,
  after: (to: string) => number,
): Promise<{ given: unknown; asked: string[] }> {
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
  const asked = serve(working({ cards: [listed(7, "platform", "working")] }));
  const { calls } = overviewOf(CREDENTIALS, sender(), vi.fn<() => void>());
  await calls.who();
  slowly(after);
  const given = vi.fn<(reading: unknown) => void>();
  void calls.whole().then(given);
  for (let passed = 0; passed < milliseconds; passed += 1000) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each second follows the one before it
    await vi.advanceTimersByTimeAsync(1000);
  }
  return { given: given.mock.calls.flat()[0], asked: asked.map(({ to }) => to) };
}

/**
 * A server that answers each call in its time is read to the end, however long that takes in all.
 *
 * Scenario: each call is answered after twelve seconds: what waits, then the boards, then their counts, one after
 * the other.
 *
 * Expected behavior:
 * - the day is given, though that took longer than one call may.
 */
test("a server that is slow to answer each call is read to the end", async () => {
  const { given } = await readFor(40_000, () => 12_000);

  expect(40_000).toBeGreaterThan(PATIENCE);
  expect(given).toMatchObject({ kind: "read", facts: { stands: { kind: "today" } } });
});

/** Returns how long the server takes where it answers the list of the boards after a minute, and every other call at once. */
function boardsLate(to: string): number {
  return to.includes("/boards") ? 60_000 : 0;
}

/**
 * A call that is not answered in its time is the end of its reading, which asks nothing more, whatever comes later.
 *
 * Scenario: the list of the boards is answered after a minute, and every other call at once.
 *
 * Expected behavior:
 * - once the call took its time the reading is refused, in the words of one that nothing answered in time;
 * - though the boards come a minute later, no count of any is asked for.
 */
test("a call that took its time ends its reading, and no call follows it", async () => {
  const { given, asked } = await readFor(90_000, boardsLate);

  expect(given).toEqual({ kind: "refused", refused: { message: "Nothing answered in time." } });
  expect(asked.filter((to) => to.includes("/cards"))).toEqual([]);
  expect(asked.at(-1)).toMatch(/\/boards$/u);
});
