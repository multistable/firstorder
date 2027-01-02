// SPDX-License-Identifier: Apache-2.0
// How a page that stands open is kept right: when it asks, and what; what it shows while the server does not
// answer; and how an act waits until the page shows what it wrote. The clock is the test's, and so is the
// window, as far as such a page asks anything of one.
import type { RefusalDrawn } from "firstorder-kit/refusal";
import { act } from "react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import {
  Again,
  type Calls,
  EVERY,
  LONGEST,
  OLDEST,
  type Read,
  useAgain,
  type Who,
} from "../src/shell/server/again.ts";
import { running } from "./helpers/hook.ts";
import { ADA, gone, open, type Page, passes, stands, START } from "./helpers/open.ts";

let page: Page;
let network: EventTarget;

beforeEach(() => {
  ({ page, network } = stands());
});

afterEach(() => {
  gone();
});

/**
 * A page that is shown asks every ten seconds whether the log moved, and reads everything as it did.
 *
 * Scenario: a page is opened. Ten seconds pass, in which nothing is written, and ten more, in which a line is.
 *
 * Expected behavior:
 * - it is read whole at once, and ten seconds later one call asks for the place of the log;
 * - as the log moved, that call is followed by a whole reading, and the page shows what it gives;
 * - each time that anything answered, the page's instant is that of the answer.
 */
test("a page that is shown asks every ten seconds, and reads everything where the log moved", async () => {
  const { asked, server, again } = open();
  await passes(0);
  const stood = [[asked(), again.shown()]];
  await passes(EVERY);
  stood.push([asked(), again.shown()]);
  server.place = 2;
  await passes(EVERY - 1);
  stood.push([asked(), again.shown()]);
  await passes(1);
  stood.push([asked(), again.shown()]);

  const [ten, twenty] = ["2026-12-10T14:20:10.000Z", "2026-12-10T14:20:20.000Z"];
  expect(stood).toEqual([
    [["whole"], { facts: "day 1", now: START }],
    [["place"], { facts: "day 1", now: ten }],
    [[], { facts: "day 1", now: ten }],
    [["place", "whole"], { facts: "day 2", now: twenty }],
  ]);
});

/**
 * A page is read whole once what it shows is a minute old, though the log stands, and not before.
 *
 * Scenario: a page is opened, and nothing is written for two minutes. Then its window is hidden for two more.
 *
 * Expected behavior:
 * - every ten seconds one call asks for the place of the log, and nothing else is read before the minute is over;
 * - at the end of each of the two minutes the page is read whole, once, with no call before it;
 * - nothing is read while the window is hidden.
 */
test("a page is read whole once a minute, though the log stands", async () => {
  const { asked } = open();
  await passes(0);
  asked();
  const each: string[][] = [];
  while (each.length < 12) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each ten seconds follow the ones before them
    await passes(EVERY);
    each.push(asked());
  }
  page.turns("hidden");
  await passes(2 * OLDEST);
  const hidden = asked();

  const minute = [["place"], ["place"], ["place"], ["place"], ["place"], ["whole"]];
  expect(each).toEqual([...minute, ...minute]);
  expect(hidden).toEqual([]);
});

/**
 * A page whose window is hidden asks nothing, and reads everything as it is shown again.
 *
 * Scenario: the window of an open page is hidden for an hour, in which the log moves. Then it is shown; and it
 * is hidden once more while that reading is under way.
 *
 * Expected behavior:
 * - nothing is asked while the window is hidden, and the page shows what it did;
 * - as it is shown the page is read whole at once, with no call before it, since somebody else may have signed
 *   in meanwhile;
 * - a reading that is under way as the window is hidden ends, and none follows it.
 */
test("a hidden page asks nothing, and is read whole as it is shown again", async () => {
  const { asked, server, again } = open();
  await passes(0);
  asked();
  page.turns("hidden");
  server.place = 2;
  await passes(360 * EVERY);
  expect([asked(), again.shown().facts]).toEqual([[], "day 1"]);
  page.turns("visible");
  await passes(0);
  expect([asked(), again.shown().facts]).toEqual([["whole"], "day 2"]);
  page.turns("visible");
  vi.advanceTimersToNextTimer();
  page.turns("hidden");
  await passes(360 * EVERY);
  expect(asked()).toEqual(["whole"]);
});

/**
 * A page asks at once as its browser is online again, and asks nothing once nobody follows it.
 *
 * Scenario: a browser says that it is online, a second after the page was read. Then the page is left.
 *
 * Expected behavior:
 * - the page is read whole at once;
 * - after it is left nothing is asked, as time passes, as the browser is online and as the window is shown.
 */
test("a page asks as its browser is online again, and nothing once it is left", async () => {
  const { asked, leave } = open();
  await passes(1000);
  asked();
  network.dispatchEvent(new Event("online"));
  await passes(0);
  expect(asked()).toEqual(["whole"]);
  leave();
  network.dispatchEvent(new Event("online"));
  page.turns("visible");
  await passes(LONGEST);
  expect(asked()).toEqual([]);
});

/**
 * One asking is under way at a time.
 *
 * Scenario: a page is told three times to read again while a reading is under way, which ends half a minute later.
 *
 * Expected behavior:
 * - nothing is asked until the first ended, and one whole reading follows it at once.
 */
test("a page that is told to read again while it reads does so once, after it", async () => {
  const { asked, server, again } = open();
  const { promise, resolve } = Promise.withResolvers<void>();
  server.until = promise;
  await passes(0);
  again.now();
  again.now();
  again.now();
  await passes(LONGEST);
  expect(asked()).toEqual(["whole"]);
  server.until = undefined;
  resolve();
  await passes(1);
  expect(asked()).toEqual(["whole"]);
  await passes(EVERY - 2);
  expect(asked()).toEqual([]);
});

/**
 * An act waits until the page shows the line that it wrote.
 *
 * Scenario: an act wrote the line 3, while two readings that follow it give the log as it stood before: at 1, and
 * then at 2, which another wrote. Then the log is at 3. Afterwards a second act is told to have written the line 3.
 *
 * Expected behavior:
 * - the page is read at once, and then asks each second, since the line is still to come;
 * - the act waits through both, though the second brought something new, and ends with the third;
 * - the second act waits for nothing, and nothing is asked for it.
 */
test("an act waits until a reading holds its line", async () => {
  const { asked, server, again } = open();
  await passes(0);
  asked();
  const told = vi.fn<() => void>();
  void again.holds(3).then(told);
  const stood = [];
  await passes(0);
  stood.push([asked(), again.shown().facts, told.mock.calls.length]);
  server.place = 2;
  await passes(1000);
  stood.push([asked(), again.shown().facts, told.mock.calls.length]);
  server.place = 3;
  await passes(1000);
  stood.push([asked(), again.shown().facts, told.mock.calls.length]);

  expect(stood).toEqual([
    [["whole"], "day 1", 0],
    [["place", "whole"], "day 2", 0],
    [["place", "whole"], "day 3", 1],
  ]);
  await again.holds(3);
  expect([asked(), again.shown().facts]).toEqual([[], "day 3"]);
});

/** What the server answers where its store went. */
const BUSY = { message: "The connection to the store went.", code: "busy" };

/**
 * Where the server does not answer, or refuses, the page keeps what it read and asks at growing gaps.
 *
 * Scenario: a page was read, and then every call is refused, for a minute and a half. An act waits from then on.
 * Then the server answers again.
 *
 * Expected behavior:
 * - the page shows what it read, and since when that is so, with the instant of the last asking;
 * - it asks again 2 seconds after the first refusal, 4 after that, then 8, 16, and then every 30;
 * - the act waits for as long, and ends with the first reading that is answered, after which nothing is said
 *   to be away, and the page asks every ten seconds.
 */
test("a page that is refused keeps what it read, and asks at growing gaps", async () => {
  const { asked, server, again } = open();
  await passes(0);
  asked();
  server.ends = BUSY;
  await passes(EVERY);
  asked();
  const each: { readonly second: number; readonly calls: number }[] = [];
  while (each.length < 90) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each second follows the one before it
    await passes(1000);
    each.push({ second: each.length + 1, calls: asked().length });
  }
  const told = vi.fn<() => void>();
  void again.holds(2).then(told);
  await passes(0);

  expect(each.filter(({ calls }) => calls > 0).map(({ second }) => second)).toEqual([
    2, 6, 14, 30, 60, 90,
  ]);
  expect(again.shown()).toEqual({
    facts: "day 1",
    now: "2026-12-10T14:21:40.000Z",
    away: { read: START },
  });
  expect(told).not.toHaveBeenCalled();
  server.place = 2;
  server.ends = undefined;
  await passes(LONGEST);
  expect(told).toHaveBeenCalledTimes(1);
  expect(again.shown()).not.toHaveProperty("away");
  asked();
  await passes(EVERY);
  expect(asked()).toEqual(["place"]);
});

/**
 * A page that was never read says so, and shows what is known of it all the same.
 *
 * Scenario: the first reading is refused once it knows who reads; then the server answers; and then a later one is
 * refused in the same way.
 *
 * Expected behavior:
 * - the page shows who reads it, and that it was never right;
 * - after a reading it shows what that gave, and what a later one knows early takes the place of nothing.
 */
test("a page shows what is known of it early until it was read once", async () => {
  const { server, again } = open();
  expect(again.shown()).toEqual({ facts: "nothing", now: START });
  server.ends = BUSY;
  await passes(0);
  expect(again.shown()).toEqual({ facts: "who", now: START, away: { read: undefined } });
  server.ends = undefined;
  await passes(LONGEST);
  expect(again.shown()).toMatchObject({ facts: "day 1" });
  server.ends = BUSY;
  again.now();
  await passes(0);
  expect(again.shown()).toMatchObject({ facts: "day 1", away: {} });
});

/**
 * An asking that a fault of the code's own ends is one that failed, and the page asks again after it.
 *
 * Scenario: a page was read. Then the call that asks where the log stands ends by a fault; and then the server
 * answers again.
 *
 * Expected behavior:
 * - the page says at once since when it is not known to be right, and the fault is told to the browser, as any
 *   that nobody caught is;
 * - once the server answers the page is right again.
 */
test("an asking that fails by a fault of the code's own is one that failed", async () => {
  const reported = vi.fn<(error: unknown) => void>();
  vi.stubGlobal("reportError", reported);
  const { server, again } = open();
  await passes(0);
  const fault = new TypeError("no such field");
  server.ends = fault;
  await passes(EVERY - 1);
  expect(again.shown()).not.toHaveProperty("away");
  await passes(1);
  expect(again.shown()).toMatchObject({ facts: "day 1", away: { read: START } });
  expect(reported.mock.calls).toEqual([[fault]]);
  server.ends = undefined;
  await passes(2000);
  expect(again.shown()).not.toHaveProperty("away");
});

/**
 * Where the sign-in is over the reader is brought to the sign-in, and is never told that the server is away.
 *
 * Scenario: a page was read, and then the server says that nobody is signed in, to the call that asks for the
 * place of the log; and so to the first reading of another page.
 *
 * Expected behavior:
 * - each is brought to the sign-in once, and shows what it did;
 * - nothing is asked after it, as time passes and as the window is shown again.
 */
test("a page whose sign-in is over brings its reader to the sign-in, and asks nothing more", async () => {
  const over = { message: "Nobody is signed in.", code: "not_signed_in" };
  const [first, later] = [open(), open()];
  first.server.ends = over;
  await passes(0);
  later.server.ends = over;
  await passes(EVERY);
  const stood = [first, later].map(({ again, signedOut }) => [
    again.shown().facts,
    "away" in again.shown(),
    signedOut.mock.calls.length,
  ]);
  const asked = [first.asked(), later.asked()];
  page.turns("visible");
  await passes(LONGEST);

  expect(stood).toEqual([
    ["who", false, 1],
    ["day 1", false, 1],
  ]);
  expect(asked).toEqual([["whole"], ["whole", "place"]]);
  expect([first.asked(), later.asked()]).toEqual([[], []]);
  expect(first.signedOut).toHaveBeenCalledTimes(1);
});

/**
 * Where the page's organisation is the reader's no more, whose the page is is read at once.
 *
 * Scenario: a page was read. To the next call the server says that the reader has no such organisation, since they
 * signed in to another; and so where they are in it again by the call after it.
 *
 * Expected behavior:
 * - the first page is over, with nothing of the other organisation's read for it, and a new one is asked for;
 * - the second is read whole at once, shows what that gave, and is said to be away nowhere.
 */
test("a page whose organisation is the reader's no more asks whose it is", async () => {
  const [left, back] = [open(), open()];
  await passes(0);
  for (const { asked, server } of [left, back]) {
    asked();
    server.ends = { message: "There is no such organisation.", code: "no_organisation" };
  }
  vi.advanceTimersByTime(EVERY);
  left.server.whose = { ...ADA, organisation: "marrow" };
  for (const { server } of [left, back]) {
    server.ends = undefined;
    server.place = 9;
  }
  await passes(0);

  expect([left.asked(), back.asked()]).toEqual([["place"], ["place", "whole"]]);
  expect([left.another.mock.calls.length, back.another.mock.calls.length]).toEqual([1, 0]);
  expect(back.again.shown()).toEqual({ facts: "day 9", now: "2026-12-10T14:20:10.000Z" });
});

/** The facts of a page that React draws. */
interface Day {
  readonly day: string;
}

/** Whose that page is. */
const ADAS: Who<Day> = { whose: ADA, facts: { day: "none" } };

/** Says whose it is. */
function who(): Promise<Who<Day>> {
  return Promise.resolve(ADAS);
}

/** Returns the calls of a page, which are refused while the test says so. */
function refusing(): { readonly server: { refuses: boolean }; readonly calls: Calls<Day> } {
  const server = { refuses: false };
  const whole = (): Promise<Read<Day>> =>
    Promise.resolve(
      server.refuses
        ? { kind: "refused", refused: BUSY }
        : { kind: "read", facts: { day: "1" }, place: 1 },
    );
  const place = (): Promise<number | RefusalDrawn> => Promise.resolve(server.refuses ? BUSY : 1);
  const nothing = vi.fn<() => void>();
  return {
    server,
    calls: { who, whole, place, looksAgain: nothing, signedOut: nothing, another: nothing },
  };
}

/** Lets time pass, and draws what changed in it. */
async function draws(milliseconds: number): Promise<void> {
  await act(async () => {
    await passes(milliseconds);
  });
}

/**
 * A page that is drawn is kept right, and its port says what the frame is to say of that.
 *
 * Scenario: a page is drawn as React runs it; the server answers, then refuses, and the reader presses what the
 * port gives to try again once it answers.
 *
 * Expected behavior:
 * - the page has its facts, its instant and what reads it again, and nothing in force while the server answers;
 * - where it does not, the port says since when, and its press reads the page at once;
 * - whoever reads the page is told before it where the reader asked to read it again.
 */
test("a page that is drawn has what its frame says of its being read again", async () => {
  const { server, calls } = refusing();
  const again = new Again<Day>(calls, { day: "none" });
  const { now } = await running(() => useAgain(again), {});
  await draws(0);
  const stood = [now()];
  server.refuses = true;
  await draws(EVERY);
  stood.push(now());
  server.refuses = false;
  now().readAgain?.("41");
  await draws(0);
  stood.push(now());

  const right = { day: "1", now: expect.any(String) as unknown, readAgain: again.readAgain };
  expect(calls.looksAgain).toHaveBeenCalledExactlyOnceWith("41");
  expect(stood).toEqual([
    right,
    { ...right, inForce: { kind: "out-of-reach", read: START, tryAgain: again.now } },
    right,
  ]);
});
